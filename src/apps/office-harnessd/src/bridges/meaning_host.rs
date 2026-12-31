// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use agent_application::common::briefing_text_gate::BriefingTextGate;
use memory_application::common::errors::MemoryApplicationError;
use memory_application::common::interfaces::ModelChoice;
use memory_application::common::models::{MeaningFault, MeaningOverview};
use memory_application::services::MeaningEntries;
use memory_domain::{MeaningVector, ModelAddress, Offer, OfferedModel, Reach, Scope};
use memory_infrastructure::model_program::{ModelProgramClient, ProgramFault, VectorRequest};
use memory_presentation::{meaning_changed_event, meaning_json};
use serde_json::Value;
use tokio::sync::{Notify, watch};
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use super::MemoryReach;
use crate::bootstrap::ServerLog;
use crate::server::EventHub;

const OFFER_LIMIT: Duration = Duration::from_secs(5);
/// While the entries are prepared, the windows hear of it no more often.
const PROGRESS_EVERY: Duration = Duration::from_secs(1);

/// What tests change of the search by meaning.
#[derive(Debug, Clone, Copy)]
pub struct MeaningOptions {
    /// The addresses that model programs have on this computer when nobody
    /// changes them.
    pub usual_addresses: [&'static str; 2],
    /// How long the office trusts that the program offers the model.
    pub sight_lifetime: Duration,
    /// The first wait before another try after the program failed.
    pub first_retry: Duration,
    /// How often the office asks a locked store of the secrets by itself: a
    /// keyring can show the person a question each time.
    pub ask_secrets_every: Duration,
}

impl MeaningOptions {
    pub const USUAL: Self = Self {
        usual_addresses: ["http://127.0.0.1:11434", "http://127.0.0.1:1234"],
        sight_lifetime: Duration::from_mins(1),
        first_retry: Duration::from_secs(5),
        ask_secrets_every: Duration::from_mins(10),
    };
}

/// The model that the search uses, as long as the generation is the current.
#[derive(Debug, Clone)]
pub struct ModelInUse {
    pub generation: i64,
    pub choice: ModelChoice,
    pub is_prepared: bool,
}

/// Why the model gave nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeaningStop {
    Fault(MeaningFault),
    /// The program has other content under the name of the model, so every
    /// entry is prepared again.
    Restarted,
    /// The office could not read or write its own store; the log says why.
    Storage,
}

impl From<ProgramFault> for MeaningStop {
    fn from(fault: ProgramFault) -> Self {
        Self::Fault(meaning_fault(fault))
    }
}

/// What holds only while the server runs.
#[derive(Default)]
struct Live {
    fault: Option<MeaningFault>,
    /// When and under which generation the program last offered the model.
    sight: Option<(i64, Instant)>,
    told: Option<(Instant, Value)>,
    /// When the office last asked for the values of the secrets.
    secrets_asked_at: Option<Instant>,
}

/// The search by meaning in this server (0120): what the model program last
/// answered, and what the windows hear of it.
pub struct MeaningHost {
    entries: Arc<MeaningEntries>,
    client: ModelProgramClient,
    reach: Arc<MemoryReach>,
    texts: BriefingTextGate,
    options: OnceLock<&'static MeaningOptions>,
    live: Mutex<Live>,
    /// Ends every running request to a model when the setting changes.
    generation: watch::Sender<i64>,
    work: Notify,
    /// Held by the change that runs, so that two windows change one at a time.
    pub turn: tokio::sync::Mutex<()>,
    /// Tells the switch on that runs that the person cancelled it.
    cancels: watch::Sender<()>,
    events: EventHub,
    log: ServerLog,
}

impl MeaningHost {
    #[must_use]
    pub fn new(
        entries: Arc<MeaningEntries>,
        client: ModelProgramClient,
        (reach, texts): (Arc<MemoryReach>, BriefingTextGate),
        (events, log): (EventHub, ServerLog),
    ) -> Self {
        let generation = entries.setting().map_or(0, |setting| setting.generation);
        Self {
            entries,
            client,
            reach,
            texts,
            options: OnceLock::new(),
            live: Mutex::default(),
            generation: watch::Sender::new(generation),
            work: Notify::new(),
            turn: tokio::sync::Mutex::default(),
            cancels: watch::Sender::default(),
            events,
            log,
        }
    }

    pub fn connect_options(&self, options: &'static MeaningOptions) {
        // The server connects once; a second call has nothing to change.
        let _ = self.options.set(options);
    }

    pub fn options(&self) -> &'static MeaningOptions {
        self.options
            .get()
            .copied()
            .unwrap_or(&MeaningOptions::USUAL)
    }

    pub fn generations(&self) -> watch::Receiver<i64> {
        self.generation.subscribe()
    }

    /// Hears every cancel from now on.
    pub fn cancels(&self) -> watch::Receiver<()> {
        self.cancels.subscribe()
    }

    pub fn cancel(&self) {
        self.cancels.send_replace(());
    }

    /// Waits until there may be something to prepare.
    pub async fn work_asked(&self) {
        self.work.notified().await;
    }

    pub fn ask_for_work(&self) {
        self.work.notify_one();
    }

    /// Runs a use case off the async threads.
    ///
    /// # Errors
    /// `Storage`, with its reason in the log.
    pub async fn stored<T: Send + 'static>(
        self: &Arc<Self>,
        run: impl FnOnce(&MeaningEntries) -> Result<T, MemoryApplicationError> + Send + 'static,
    ) -> Result<T, MeaningStop> {
        let entries = Arc::clone(&self.entries);
        let done = spawn_blocking(move || run(&entries).map_err(|error| error.to_string()))
            .await
            .unwrap_or_else(|error| Err(error.to_string()));
        done.map_err(|error| self.storage_stop(&error))
    }

    fn storage_stop(&self, error: &str) -> MeaningStop {
        self.log
            .error(&format!("the search by meaning cannot be stored: {error}"));
        MeaningStop::Storage
    }

    #[must_use]
    pub fn entries(&self) -> &MeaningEntries {
        &self.entries
    }

    /// `None` while the search by meaning is off. It reads the store.
    ///
    /// # Errors
    /// `Storage`.
    pub fn in_use(&self) -> Result<Option<ModelInUse>, MemoryApplicationError> {
        let setting = self.entries.setting()?;
        Ok(setting
            .choice
            .filter(|_| setting.is_enabled)
            .map(|choice| ModelInUse {
                generation: setting.generation,
                choice,
                is_prepared: setting.is_prepared,
            }))
    }

    /// Every project and every team that is not archived.
    ///
    /// # Errors
    /// `Storage` when the office cannot be read.
    pub fn open_scopes(&self) -> Result<Vec<Scope>, MemoryApplicationError> {
        let office = self
            .reach
            .office()
            .map_err(|message| MemoryApplicationError::Storage {
                message,
                is_disk_failure: false,
            })?;
        Ok(office
            .into_iter()
            .filter(|place| !place.is_archived)
            .map(|place| place.scope)
            .collect())
    }

    /// It reads the store.
    ///
    /// # Errors
    /// `Storage`.
    pub fn overview(&self) -> Result<MeaningOverview, MemoryApplicationError> {
        let progress = self.entries.progress(&self.open_scopes()?)?;
        let setting = self.entries.setting()?;
        let fault = self.live().fault;
        let is_locked = setting.is_enabled && fault == Some(MeaningFault::SecretsLocked);
        let unknown_secrets = is_locked.then(|| self.texts.unknown_names()).flatten();
        Ok(MeaningOverview {
            setting,
            fault,
            progress,
            unknown_secrets: unknown_secrets.unwrap_or_default(),
        })
    }

    /// Tells the windows how the search by meaning stands. A change of the
    /// numbers alone waits until the last event is a second old.
    pub fn tell(&self, is_progress: bool) {
        let overview = match self.overview() {
            Ok(overview) => meaning_json(&overview),
            Err(error) => {
                self.storage_stop(&error.to_string());
                return;
            }
        };
        let mut live = self.live();
        let has_news = live.told.as_ref().is_none_or(|(at, told)| {
            *told != overview && (!is_progress || at.elapsed() >= PROGRESS_EVERY)
        });
        if has_news {
            self.events.publish(&meaning_changed_event(&overview));
            live.told = Some((Instant::now(), overview));
        }
    }

    pub fn has_fault(&self) -> bool {
        self.live().fault.is_some()
    }

    /// Keeps what the last request to the model came to, and says whether that
    /// is new.
    pub fn note(&self, fault: Option<MeaningFault>) -> bool {
        let mut live = self.live();
        if fault.is_some() {
            live.sight = None;
        }
        std::mem::replace(&mut live.fault, fault) != fault
    }

    /// Starts again under the stored setting: running requests end, and the
    /// entries are prepared. `is_seen` when the program just offered the model.
    ///
    /// # Errors
    /// `Storage`.
    pub async fn restart(self: &Arc<Self>, is_seen: bool) -> Result<(), MeaningStop> {
        let generation = self.stored(MeaningEntries::setting).await?.generation;
        {
            let mut live = self.live();
            live.fault = None;
            live.secrets_asked_at = None;
            live.sight = is_seen.then(|| (generation, Instant::now()));
        }
        self.generation.send_replace(generation);
        self.ask_for_work();
        let host = Arc::clone(self);
        spawn_blocking(move || host.tell(false))
            .await
            .map_err(|error| self.storage_stop(&error.to_string()))
    }

    /// The program at an address and its models. No text goes out.
    ///
    /// # Errors
    /// Why the address or the program cannot be used.
    pub async fn offer(
        &self,
        address: &ModelAddress,
        confirmed: Option<Reach>,
    ) -> Result<Offer, MeaningFault> {
        timeout(OFFER_LIMIT, self.client.offer(address, confirmed))
            .await
            .map_err(|_| MeaningFault::ProgramUnreachable)?
            .map_err(meaning_fault)
    }

    /// Lets no text out while a stored secret value could stand in it: after a
    /// start with a locked store the office cannot replace the values.
    ///
    /// # Errors
    /// `SecretsLocked`.
    pub async fn check_secrets(self: &Arc<Self>) -> Result<(), MeaningStop> {
        let host = Arc::clone(self);
        let are_known = spawn_blocking(move || {
            if !host.texts.knows_values() && host.may_ask_for_secrets() {
                drop(host.texts.hold());
            }
            host.texts.knows_values()
        });
        match are_known.await {
            Ok(true) => Ok(()),
            _ => Err(MeaningStop::Fault(MeaningFault::SecretsLocked)),
        }
    }

    fn may_ask_for_secrets(&self) -> bool {
        let mut live = self.live();
        let pause = self.options().ask_secrets_every;
        let is_due = live
            .secrets_asked_at
            .is_none_or(|asked| asked.elapsed() >= pause);
        if is_due {
            live.secrets_asked_at = Some(Instant::now());
        }
        is_due
    }

    /// The vectors of the texts, after a look whether the program still offers
    /// the model when the last one is old.
    ///
    /// # Errors
    /// Why there are none.
    pub async fn vectors(
        self: &Arc<Self>,
        in_use: &ModelInUse,
        texts: &[String],
    ) -> Result<Vec<Option<MeaningVector>>, MeaningStop> {
        self.look_for_model(in_use).await?;
        let kept_length = self.stored(MeaningEntries::vector_length).await?;
        self.check_secrets().await?;
        // The caller can have read them before the values were known.
        let redactor = self.texts.redactor();
        let texts: Vec<String> = texts
            .iter()
            .map(|text| redactor.redact_text(text))
            .collect();
        self.ask_model(&in_use.choice, &texts, kept_length).await
    }

    /// # Errors
    /// Why there are no vectors.
    pub async fn ask_model(
        &self,
        choice: &ModelChoice,
        texts: &[String],
        kept_length: Option<usize>,
    ) -> Result<Vec<Option<MeaningVector>>, MeaningStop> {
        let request = VectorRequest {
            address: &choice.address,
            confirmed: choice.reach,
            model: &choice.model,
            texts,
            kept_length,
        };
        Ok(self.client.vectors(&request).await?)
    }

    async fn look_for_model(self: &Arc<Self>, in_use: &ModelInUse) -> Result<(), MeaningStop> {
        let lifetime = self.options().sight_lifetime;
        let is_seen = self.live().sight.is_some_and(|(generation, at)| {
            generation == in_use.generation && at.elapsed() < lifetime
        });
        if is_seen {
            return Ok(());
        }
        let choice = &in_use.choice;
        let offer = self
            .offer(&choice.address, Some(choice.reach))
            .await
            .map_err(MeaningStop::Fault)?;
        let model =
            offered(&offer, choice).ok_or(MeaningStop::Fault(MeaningFault::ModelUnknown))?;
        if model.digest != choice.digest {
            let (generation, digest) = (in_use.generation, model.digest.clone());
            self.stored(move |entries| entries.replace_digest(generation, digest.as_deref()))
                .await?;
            self.restart(true).await?;
            return Err(MeaningStop::Restarted);
        }
        self.live().sight = Some((in_use.generation, Instant::now()));
        Ok(())
    }

    fn live(&self) -> MutexGuard<'_, Live> {
        // Each change of it is whole, so a poisoned lock is safe to reuse.
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn offered<'offer>(offer: &'offer Offer, choice: &ModelChoice) -> Option<&'offer OfferedModel> {
    offer
        .models
        .iter()
        .find(|model| offer.program == choice.program && model.name == choice.model)
}

fn meaning_fault(fault: ProgramFault) -> MeaningFault {
    match fault {
        ProgramFault::Unresolved => MeaningFault::AddressUnresolved,
        ProgramFault::Public => MeaningFault::AddressPublic,
        ProgramFault::ConfirmNeeded => MeaningFault::ConfirmNeeded,
        ProgramFault::Unreachable => MeaningFault::ProgramUnreachable,
        ProgramFault::Unusable => MeaningFault::AnswerUnusable,
    }
}
