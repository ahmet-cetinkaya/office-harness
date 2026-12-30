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
use crate::redactor::{KnownBefore, SecretRedactor};
use crate::store_ports::{
    AgentDirectory, HeldSecretTexts, SecretClock, SecretStore, SecretTexts, StoreError,
    StoreKeyGenerator, StoredGrant, StoredSecret,
};

/// A secret with its value, opened.
type OpenedSecret = (SecretName, SecretValue);

/// Every stored secret: the ones that open, and the names of the others.
#[derive(Default)]
struct StoredSecrets {
    opened: Vec<OpenedSecret>,
    unreadable: Vec<SecretName>,
}

/// The first step of a change of a secret, done.
struct ChangedTexts {
    count: usize,
    known_before: KnownBefore,
}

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
    /// changes, and only after everything that can fail early (0096 D3). The
    /// store key is opened before the texts are held, because an OS keyring
    /// can wait for the person.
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
        let texts = self.ports.texts.hold();
        let secrets = self.secrets_with(&key)?;
        let changed = self.replace_in_texts(&*texts, &secrets, Some((&stored.name, value)))?;
        let changed_texts = changed.count;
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
        write.map_err(|error| self.after_texts(changed, error))?;
        self.know_after(secrets, &stored.name, Some(value));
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
        let key = match self.ports.store.custody()? {
            Some(custody) => Some(self.open_key(custody)?),
            None => None,
        };
        let texts = self.ports.texts.hold();
        let secrets = match key {
            Some(key) => self.secrets_with(&key)?,
            None => StoredSecrets::default(),
        };
        let changed = self.replace_in_texts(&*texts, &secrets, None)?;
        let changed_texts = changed.count;
        self.ports
            .store
            .delete(&stored.id)
            .map_err(|error| self.after_texts(changed, error))?;
        self.know_after(secrets, name, None);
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
        let secrets = self.stored_secrets().ok().flatten().unwrap_or_default();
        let texts = self.ports.texts.hold();
        let changed = self.replace_in_texts(&*texts, &secrets, None)?;
        let changed_texts = changed.count;
        let removed = self
            .ports
            .store
            .reset()
            .map_err(|error| self.after_texts(changed, error))?;
        self.ports.redactor.replace_all(&[]);
        // The removal of the key can wait for the person too.
        drop(texts);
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
        // No secret changes from the read of the values to the end, so an
        // older set never replaces a newer one (0096 D8).
        let _write = self.write_guard();
        if let Some(secrets) = self.stored_secrets()? {
            let _texts = self.ports.texts.hold();
            self.know(&secrets);
        }
        Ok(())
    }

    /// The stored secrets whose value the office does not know now, by name.
    /// It opens nothing.
    ///
    /// # Errors
    /// `Storage`.
    pub fn unknown_names(&self) -> Result<Vec<SecretName>> {
        let stored = self.ports.store.list()?.into_iter();
        Ok(stored
            .map(|secret| secret.name)
            .filter(|name| !self.ports.redactor.knows(name))
            .collect())
    }

    /// Every secret that opens, with its value; none for an empty store, and
    /// `None` for a locked one.
    ///
    /// # Errors
    /// `Storage`.
    pub fn open_all(&self) -> Result<Option<Vec<OpenedSecret>>> {
        Ok(self.stored_secrets()?.map(|secrets| secrets.opened))
    }

    /// As `open_all`, with the names of the secrets that do not open.
    fn stored_secrets(&self) -> Result<Option<StoredSecrets>> {
        let Some(custody) = self.ports.store.custody()? else {
            return Ok(Some(StoredSecrets::default()));
        };
        match self.open_key(custody) {
            Ok(key) => self.secrets_with(&key).map(Some),
            Err(SecretServiceError::Locked(_)) => Ok(None),
            Err(other) => Err(other),
        }
    }

    /// The first step of a change of a secret: every value that the office
    /// knows, the opened ones, and `new_value` leave the stored texts. The
    /// redactor knows them all before the first text changes, so no text that
    /// arrives meanwhile brings one back.
    fn replace_in_texts(
        &self,
        texts: &dyn HeldSecretTexts,
        secrets: &StoredSecrets,
        new_value: Option<(&SecretName, &SecretValue)>,
    ) -> Result<ChangedTexts> {
        let values = secrets
            .opened
            .iter()
            .map(|(name, value)| (name, value))
            .chain(new_value);
        let redactor = &self.ports.redactor;
        let known_before = redactor.also_know(values);
        match texts.replace_values(&**redactor) {
            Ok(count) => Ok(ChangedTexts {
                count,
                known_before,
            }),
            Err(message) => {
                redactor.go_back_to(known_before);
                Err(SecretServiceError::TextsNotChanged { message })
            }
        }
    }

    /// The failure of a change whose first step is done: it says so when a
    /// text changed. The secret did not change, so the redactor knows what it
    /// knew before.
    fn after_texts(&self, changed: ChangedTexts, error: StoreError) -> SecretServiceError {
        self.ports.redactor.go_back_to(changed.known_before);
        let cause = SecretServiceError::from(error);
        if changed.count == 0 {
            return cause;
        }
        SecretServiceError::OnlyTextsChanged {
            changed_texts: changed.count,
            cause: Box::new(cause),
        }
    }

    /// Gives the redactor the values of `secrets` after the change of one of
    /// them: `new_value`, or none after a delete.
    fn know_after(
        &self,
        mut secrets: StoredSecrets,
        changed: &SecretName,
        new_value: Option<&SecretValue>,
    ) {
        secrets.opened.retain(|(name, _)| name != changed);
        secrets.unreadable.retain(|name| name != changed);
        let values = secrets
            .opened
            .iter()
            .map(|(name, value)| (name, value))
            .chain(new_value.map(|value| (changed, value)));
        self.ports.redactor.know(values, &secrets.unreadable);
    }

    fn know(&self, secrets: &StoredSecrets) {
        let values = secrets.opened.iter().map(|(name, value)| (name, value));
        self.ports.redactor.know(values, &secrets.unreadable);
    }

    fn secrets_with(&self, key: &StoreKey) -> Result<StoredSecrets> {
        let mut secrets = StoredSecrets::default();
        for stored in self.ports.store.list()? {
            match self
                .ports
                .sealer
                .open(key, &binding_of(&stored), &stored.sealed)
            {
                Ok(value) => secrets.opened.push((stored.name, value)),
                Err(_) => secrets.unreadable.push(stored.name),
            }
        }
        Ok(secrets)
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
