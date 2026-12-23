// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kernel::AgentId;
use secret_domain::{
    Custody, MAX_SECRETS, RecordBinding, SecretId, SecretName, SecretValue, SecretVersion, StoreKey,
};

use crate::errors::SecretServiceError;
use crate::models::{
    AvailableSecret, Changed, GrantSummary, ReadAnswer, ResetOutcome, SecretSummary, StoreState,
};
use crate::ports::{RecordSealer, StoreKeyVault, VaultError};
use crate::provision::{load_store_key, provision_store_key};
use crate::redactor::SecretRedactor;
use crate::store_ports::{
    AgentDirectory, SecretClock, SecretStore, SecretTexts, StoreError, StoreKeyGenerator,
    StoredGrant, StoredSecret,
};

/// A secret with its value, opened.
type OpenedSecret = (SecretName, SecretValue);

type Result<T> = std::result::Result<T, SecretServiceError>;

/// Everything the service needs from the outside.
pub struct SecretPorts {
    pub store: Arc<dyn SecretStore>,
    pub keyring: Arc<dyn StoreKeyVault>,
    pub key_file: Arc<dyn StoreKeyVault>,
    pub generator: Arc<dyn StoreKeyGenerator>,
    pub sealer: Arc<dyn RecordSealer>,
    pub agents: Arc<dyn AgentDirectory>,
    pub clock: Arc<dyn SecretClock>,
    /// The texts that a change of a secret rewrites first (0096).
    pub texts: Arc<dyn SecretTexts>,
    /// What the office replaces in its texts and output (FR-012). The service
    /// keeps it current at each change.
    pub redactor: Arc<SecretRedactor>,
}

/// The secret requests: the person's save, delete, grant, revoke, list, and
/// reset, and an agent's list and read. Writes run one at a time, so two saves
/// of one name end as two versions and never lose a value.
pub struct SecretService {
    ports: SecretPorts,
    write_lock: Mutex<()>,
}

impl SecretService {
    #[must_use]
    pub fn new(ports: SecretPorts) -> Self {
        Self {
            ports,
            write_lock: Mutex::new(()),
        }
    }

    /// # Errors
    /// `Storage` when the custody mark cannot be read.
    pub fn state(&self) -> Result<StoreState> {
        let Some(custody) = self.ports.store.custody()? else {
            return Ok(StoreState::Empty);
        };
        Ok(match self.open_key(custody) {
            Ok(_) => StoreState::Ready(custody),
            Err(SecretServiceError::Locked(reason)) => StoreState::Locked(custody, reason),
            Err(other) => return Err(other),
        })
    }

    /// The store state and every secret, ordered by name. A secret is marked
    /// unreadable when the store is ready and its record does not open.
    ///
    /// # Errors
    /// `Storage`.
    pub fn list(&self) -> Result<(StoreState, Vec<SecretSummary>)> {
        let state = self.state()?;
        let key = match state {
            StoreState::Ready(custody) => Some(self.open_key(custody)?),
            _ => None,
        };
        let summaries = self
            .ports
            .store
            .list()?
            .iter()
            .map(|stored| {
                let unreadable = key.as_ref().is_some_and(|key| !self.opens(key, stored));
                summarize(stored, unreadable)
            })
            .collect();
        Ok((state, summaries))
    }

    /// Saves a new secret, or replaces the value of an existing one (FR-001,
    /// FR-008). The first save creates the store key and chooses its custody.
    /// The old and the new value leave the stored texts before the secret
    /// changes, and only after everything that can fail early (0096 D3).
    ///
    /// # Errors
    /// `TooManySecrets`, `Locked`, `TextsNotChanged`, `OnlyTextsChanged`, or
    /// `Storage`.
    pub fn save(&self, name: SecretName, value: &SecretValue) -> Result<Changed<SecretSummary>> {
        let _write = self.write_guard();
        let key = self.key_for_save()?;
        let existing = self.ports.store.find(&name)?;
        let is_new = existing.is_none();
        let stored = match existing {
            None => self.sealed_new(&key, name, value)?,
            Some(existing) => self.sealed_again(&key, existing, value)?,
        };
        let opened = self.opened_with(&key)?;
        let changed_texts = self.replace_in_texts(&opened, Some((&stored.name, value)))?;
        let write = if is_new {
            self.ports.store.insert(&stored)
        } else {
            self.ports.store.replace(
                &stored.id,
                stored.version,
                &stored.sealed,
                stored.updated_at,
            )
        };
        write.map_err(|error| after_texts(changed_texts, error))?;
        self.ports
            .redactor
            .know_only(all_but(&opened, &stored.name).chain([(&stored.name, value)]));
        Ok(Changed {
            outcome: summarize(&stored, false),
            changed_texts,
        })
    }

    /// Deletes a secret after its value left the stored texts (0096 D3). A
    /// locked store refuses it, because the office could not find the value.
    ///
    /// # Errors
    /// `NoSuchSecret`, `Locked`, `TextsNotChanged`, `OnlyTextsChanged`, or
    /// `Storage`.
    pub fn delete(&self, name: &SecretName) -> Result<Changed<()>> {
        let _write = self.write_guard();
        let stored = self.find_for_person(name)?;
        let opened = match self.ports.store.custody()? {
            Some(custody) => self.opened_with(&self.open_key(custody)?)?,
            None => Vec::new(),
        };
        let changed_texts = self.replace_in_texts(&opened, None)?;
        self.ports
            .store
            .delete(&stored.id)
            .map_err(|error| after_texts(changed_texts, error))?;
        self.ports.redactor.know_only(all_but(&opened, name));
        Ok(Changed {
            outcome: (),
            changed_texts,
        })
    }

    /// # Errors
    /// `NoSuchSecret`, `NoSuchAgent`, `AlreadyGranted`, or `Storage`.
    pub fn grant(&self, name: &SecretName, agent: &AgentId) -> Result<SecretSummary> {
        let _write = self.write_guard();
        let stored = self.find_for_person(name)?;
        if !self.ports.agents.exists(agent)? {
            return Err(SecretServiceError::NoSuchAgent {
                agent_id: agent.to_string(),
            });
        }
        if !self.ports.store.add_grant(&stored.id, agent)? {
            return Err(SecretServiceError::AlreadyGranted);
        }
        self.summary_of(name)
    }

    /// # Errors
    /// `NoSuchSecret`, `NotGranted`, or `Storage`.
    pub fn revoke(&self, name: &SecretName, agent: &AgentId) -> Result<SecretSummary> {
        let _write = self.write_guard();
        let stored = self.find_for_person(name)?;
        if !self.ports.store.remove_grant(&stored.id, agent)? {
            return Err(SecretServiceError::NotGranted);
        }
        self.summary_of(name)
    }

    /// The secrets the agent may read, ordered by name; no value (FR-006).
    ///
    /// # Errors
    /// `Storage`.
    pub fn available(&self, agent: &AgentId) -> Result<Vec<AvailableSecret>> {
        Ok(self
            .ports
            .store
            .list()?
            .into_iter()
            .filter(|stored| holds_grant(stored, agent))
            .map(|stored| AvailableSecret {
                name: stored.name,
                version: stored.version,
            })
            .collect())
    }

    /// The current value of a granted secret (FR-006, FR-007, FR-019).
    ///
    /// # Errors
    /// `NotAvailable` for a missing, deleted, or ungranted secret, `Locked`,
    /// `CannotRead`, or `Storage`.
    pub fn read(&self, agent: &AgentId, name: &SecretName) -> Result<ReadAnswer> {
        let not_available = || SecretServiceError::NotAvailable {
            name: name.to_string(),
        };
        let stored = self
            .ports
            .store
            .find(name)?
            .filter(|stored| holds_grant(stored, agent))
            .ok_or_else(not_available)?;
        let custody = self.ports.store.custody()?.ok_or_else(not_available)?;
        let key = self.open_key(custody)?;
        let value = self
            .ports
            .sealer
            .open(&key, &binding_of(&stored), &stored.sealed)
            .map_err(|_| SecretServiceError::CannotRead {
                name: name.to_string(),
            })?;
        self.ports
            .store
            .record_read(&stored.id, agent, stored.version, self.ports.clock.now())?;
        Ok(ReadAnswer {
            name: stored.name,
            value,
            version: stored.version,
        })
    }

    /// Removes every secret, grant, and the store key (FR-015). The caller
    /// passes the number of secrets the person saw in the confirmation.
    ///
    /// The secrets and grants are gone once the store is reset; a store key
    /// that cannot be removed is told in the outcome, not hidden. The custody
    /// mark stays until the key is gone, so a later reset, even of an empty
    /// store, removes the key again, and the next first save does not find
    /// the old key in the keyring and put the new one in the key file
    /// (FR-003).
    ///
    /// The values leave the stored texts first, as far as the office knows
    /// them: a reset works while the store does not open (0096/FR-002).
    ///
    /// # Errors
    /// `ConfirmCountDiffers`, `TextsNotChanged`, `OnlyTextsChanged`, or
    /// `Storage`.
    pub fn reset(&self, confirmed_count: usize) -> Result<Changed<ResetOutcome>> {
        let _write = self.write_guard();
        let current = self.ports.store.list()?.len();
        if current != confirmed_count {
            return Err(SecretServiceError::ConfirmCountDiffers { current });
        }
        let custody = self.ports.store.custody()?;
        // A key that cannot be read stops no reset: it is the only way out of
        // such a store (0026/FR-015).
        let opened = self.open_all().ok().flatten().unwrap_or_default();
        let changed_texts = self.replace_in_texts(&opened, None)?;
        let removed = self
            .ports
            .store
            .reset()
            .map_err(|error| after_texts(changed_texts, error))?;
        self.ports.redactor.replace_all(&[]);
        Ok(Changed {
            outcome: self.remove_key(custody, removed),
            changed_texts,
        })
    }

    /// Removes the store key after a reset, and tells what stayed.
    fn remove_key(&self, custody: Option<Custody>, removed: usize) -> ResetOutcome {
        let Some(custody) = custody else {
            return ResetOutcome {
                removed,
                key_left: None,
                note: None,
            };
        };
        if let Err(error) = self.vault_for(custody).remove() {
            return ResetOutcome {
                removed,
                key_left: Some(key_left_reason(&error)),
                note: None,
            };
        }
        // The key is gone, so the reset happened: a custody mark that cannot
        // be cleared is told in the outcome, and the record keeps the reset.
        // A reset repeated later finishes the clearing. The storage failure
        // goes into the outcome, so the answer and the record name it.
        let note = self
            .ports
            .store
            .clear_custody()
            .err()
            .map(|error| custody_not_cleared(&error));
        ResetOutcome {
            removed,
            key_left: None,
            note,
        }
    }

    /// Gives the redactor every value that opens now (FR-012). A locked store
    /// takes no value from it (0096 D8).
    ///
    /// # Errors
    /// `Storage`.
    pub fn learn_values(&self) -> Result<()> {
        if let Some(values) = self.open_all()? {
            self.ports.redactor.replace_all(&values);
        }
        Ok(())
    }

    /// Every secret that opens, with its value; none for an empty store, and
    /// `None` for a locked one.
    ///
    /// # Errors
    /// `Storage`.
    pub fn open_all(&self) -> Result<Option<Vec<OpenedSecret>>> {
        let Some(custody) = self.ports.store.custody()? else {
            return Ok(Some(Vec::new()));
        };
        match self.open_key(custody) {
            Ok(key) => self.opened_with(&key).map(Some),
            Err(SecretServiceError::Locked(_)) => Ok(None),
            Err(other) => Err(other),
        }
    }

    /// The first step of a change of a secret: every value that the office
    /// knows, the opened ones, and `new_value` leave the stored texts.
    fn replace_in_texts(
        &self,
        opened: &[OpenedSecret],
        new_value: Option<(&SecretName, &SecretValue)>,
    ) -> Result<usize> {
        let values = opened
            .iter()
            .map(|(name, value)| (name, value))
            .chain(new_value);
        let redactor = self.ports.redactor.also_knowing(values);
        self.ports
            .texts
            .replace_values(&redactor)
            .map_err(|message| SecretServiceError::TextsNotChanged { message })
    }

    /// Every secret that opens with `key`. A record that does not open gives
    /// none.
    fn opened_with(&self, key: &StoreKey) -> Result<Vec<OpenedSecret>> {
        let mut values = Vec::new();
        for stored in self.ports.store.list()? {
            if let Ok(value) = self
                .ports
                .sealer
                .open(key, &binding_of(&stored), &stored.sealed)
            {
                values.push((stored.name, value));
            }
        }
        Ok(values)
    }

    /// Removes the grants of every agent that no longer exists (FR-009). A
    /// delete of one agent, a delete of a subtree, and a start after the
    /// agents were deleted while the server was down all take this path.
    ///
    /// Returns whether a grant was removed.
    ///
    /// # Errors
    /// `Storage`.
    pub fn forget_deleted_agents(&self) -> Result<bool> {
        let _write = self.write_guard();
        let mut removed_any = false;
        let mut checked = Vec::new();
        for stored in self.ports.store.list()? {
            for grant in stored.grants {
                if checked.contains(&grant.agent_id) {
                    continue;
                }
                checked.push(grant.agent_id);
                if !self.ports.agents.exists(&grant.agent_id)? {
                    self.ports.store.remove_grants_of_agent(&grant.agent_id)?;
                    removed_any = true;
                }
            }
        }
        Ok(removed_any)
    }

    fn write_guard(&self) -> MutexGuard<'_, ()> {
        self.write_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn vault_for(&self, custody: Custody) -> &dyn StoreKeyVault {
        match custody {
            Custody::OsKeyring => &*self.ports.keyring,
            Custody::KeyFile => &*self.ports.key_file,
        }
    }

    fn open_key(&self, custody: Custody) -> Result<StoreKey> {
        load_store_key(self.vault_for(custody)).map_err(|error| match error {
            VaultError::Locked(reason) => SecretServiceError::Locked(reason),
            VaultError::Failed(message) => SecretServiceError::Storage {
                message,
                is_disk_failure: false,
            },
        })
    }

    /// The store key for a save; the first save makes it and keeps the custody.
    fn key_for_save(&self) -> Result<StoreKey> {
        if let Some(custody) = self.ports.store.custody()? {
            return self.open_key(custody);
        }
        let key =
            self.ports
                .generator
                .generate()
                .map_err(|message| SecretServiceError::Storage {
                    message,
                    is_disk_failure: false,
                })?;
        let custody = provision_store_key(&*self.ports.keyring, &*self.ports.key_file, &key)
            .map_err(|error| SecretServiceError::Storage {
                message: error.to_string(),
                is_disk_failure: false,
            })?;
        self.ports.store.set_custody(custody)?;
        Ok(key)
    }

    /// A new secret, sealed and not yet written.
    fn sealed_new(
        &self,
        key: &StoreKey,
        name: SecretName,
        value: &SecretValue,
    ) -> Result<StoredSecret> {
        if self.ports.store.list()?.len() >= MAX_SECRETS {
            return Err(SecretServiceError::TooManySecrets { max: MAX_SECRETS });
        }
        let now = self.ports.clock.now();
        let id = SecretId::generate();
        let version = SecretVersion::first();
        let binding = RecordBinding {
            id: id.clone(),
            name: name.clone(),
            version,
        };
        Ok(StoredSecret {
            id,
            name,
            version,
            sealed: self.seal(key, &binding, value)?,
            created_at: now,
            updated_at: now,
            grants: Vec::new(),
        })
    }

    /// The next version of a secret, sealed and not yet written.
    fn sealed_again(
        &self,
        key: &StoreKey,
        mut stored: StoredSecret,
        value: &SecretValue,
    ) -> Result<StoredSecret> {
        stored.version = stored.version.next();
        stored.updated_at = self.ports.clock.now();
        stored.sealed = self.seal(key, &binding_of(&stored), value)?;
        Ok(stored)
    }

    fn seal(
        &self,
        key: &StoreKey,
        binding: &RecordBinding,
        value: &SecretValue,
    ) -> Result<secret_domain::SealedRecord> {
        self.ports
            .sealer
            .seal(key, binding, value)
            .map_err(|error| SecretServiceError::Storage {
                message: error.to_string(),
                is_disk_failure: false,
            })
    }

    fn opens(&self, key: &StoreKey, stored: &StoredSecret) -> bool {
        self.ports
            .sealer
            .open(key, &binding_of(stored), &stored.sealed)
            .is_ok()
    }

    fn find_for_person(&self, name: &SecretName) -> Result<StoredSecret> {
        self.ports
            .store
            .find(name)?
            .ok_or_else(|| SecretServiceError::NoSuchSecret {
                name: name.to_string(),
            })
    }

    fn summary_of(&self, name: &SecretName) -> Result<SecretSummary> {
        Ok(summarize(&self.find_for_person(name)?, false))
    }
}

/// The opened secrets without the one that a change is about.
fn all_but<'opened>(
    opened: &'opened [OpenedSecret],
    changed: &SecretName,
) -> impl Iterator<Item = (&'opened SecretName, &'opened SecretValue)> {
    opened
        .iter()
        .filter(move |(name, _)| name != changed)
        .map(|(name, value)| (name, value))
}

/// The failure of a change whose first step is done: it says so when a text
/// changed.
fn after_texts(changed_texts: usize, error: StoreError) -> SecretServiceError {
    let cause = SecretServiceError::from(error);
    if changed_texts == 0 {
        return cause;
    }
    SecretServiceError::OnlyTextsChanged {
        changed_texts,
        cause: Box::new(cause),
    }
}

/// Told when the key is gone but the store could not note it.
fn custody_not_cleared(error: &StoreError) -> String {
    format!(
        "the key is gone, but the store could not note it ({}); reset again to finish",
        error.message
    )
}

/// The reason in plain words: a locked vault names what is locked, not "the
/// secret store is locked" right after a reset emptied the store.
fn key_left_reason(error: &VaultError) -> String {
    match error {
        VaultError::Locked(reason) => reason.to_string(),
        VaultError::Failed(_) => error.to_string(),
    }
}

fn binding_of(stored: &StoredSecret) -> RecordBinding {
    RecordBinding {
        id: stored.id.clone(),
        name: stored.name.clone(),
        version: stored.version,
    }
}

fn holds_grant(stored: &StoredSecret, agent: &AgentId) -> bool {
    stored.grants.iter().any(|grant| grant.agent_id == *agent)
}

fn summarize(stored: &StoredSecret, unreadable: bool) -> SecretSummary {
    SecretSummary {
        name: stored.name.clone(),
        version: stored.version,
        created_at: stored.created_at,
        updated_at: stored.updated_at,
        unreadable,
        grants: stored.grants.iter().map(grant_summary).collect(),
    }
}

fn grant_summary(grant: &StoredGrant) -> GrantSummary {
    GrantSummary {
        agent_id: grant.agent_id,
        last_read_version: grant.last_read_version,
        last_read_at: grant.last_read_at,
    }
}
