// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak, mpsc};
use std::thread;
use std::time::Duration;

use agent_application::common::briefing_text_gate::{
    BriefingTextGate, HeldBriefingTexts, SecretValuesSource,
};
use agent_application::common::interfaces::AgentStore;
use agent_application::common::models::ChangedBriefingTexts;
use agent_infrastructure::persistence::{
    BriefingTextRepository, MaintenanceRepository, SharedConnection, WriteLogCheckpoint,
};
use agent_presentation::{
    AgentHandlers, definition_changed_event, session_names_changed_event,
    system_prompt_changed_event,
};
use audit_infrastructure::persistence::ActionRepository;
use kernel::{AgentId, TextRedactor};
use memory_application::services::ReplaceValues;
use secret_application::{HeldSecretTexts, SecretRedactor, SecretService, SecretTexts};

use super::{InstructionsFiles, MemoryNews, NeedsYouBridge};
use crate::bootstrap::{ServerLog, StorageAlerts};
use crate::server::EventHub;

/// How long a save of a text waits for the store to open (0026/SC-007). An
/// OS keyring can ask the person to unlock it, and no save waits for that.
const OPEN_LIMIT: Duration = Duration::from_secs(1);

/// Rewrites the briefing texts, the action record, the documents of Needs you
/// (0107/FR-004), and the memory (0100/FR-004) for a change of a secret
/// (0096 D3), and tells
/// every client which agents changed (D7). No event holds a text of its own
/// making: it carries the agent as the store has it after the change.
pub struct StoredTextsBridge {
    gate: BriefingTextGate,
    /// The files that hold a briefing while a session runs.
    instructions: InstructionsFiles,
    texts: BriefingTextRepository,
    record: ActionRepository,
    upkeep: MaintenanceRepository,
    agents: Arc<dyn AgentStore>,
    handlers: Arc<AgentHandlers>,
    needs_you: NeedsYouBridge,
    memory: Arc<ReplaceValues>,
    memory_news: MemoryNews,
    events: EventHub,
    alerts: StorageAlerts,
    log: ServerLog,
}

impl StoredTextsBridge {
    #[must_use]
    pub fn new(
        (gate, instructions): (BriefingTextGate, InstructionsFiles),
        connection: &SharedConnection,
        agents: Arc<dyn AgentStore>,
        handlers: Arc<AgentHandlers>,
        (needs_you, memory, memory_news): (NeedsYouBridge, Arc<ReplaceValues>, MemoryNews),
        events: EventHub,
        (alerts, log): (StorageAlerts, ServerLog),
    ) -> Self {
        Self {
            gate,
            instructions,
            texts: BriefingTextRepository::new(connection.clone()),
            record: ActionRepository::new(connection.handle()),
            upkeep: MaintenanceRepository::new(connection.clone()),
            agents,
            handlers,
            needs_you,
            memory,
            memory_news,
            events,
            alerts,
            log,
        }
    }

    /// How many texts changed. The documents come first, because these files
    /// can fail one by one; the memory, the action record, and the briefing
    /// texts each change in one transaction.
    fn replace_everywhere(&self, redactor: &dyn TextRedactor) -> Result<usize, String> {
        let changed_documents = self.needs_you.replace_values(redactor)?;
        let changed_entries = self
            .memory
            .run(redactor)
            .map_err(|error| error.to_string())?;
        if changed_entries > 0 {
            self.memory_news.all_changed();
        }
        let changed_lines = self
            .record
            .replace_words(&|text| redactor.redact_text(text))
            .map_err(|error| error.to_string())?;
        let changed = self
            .texts
            .replace_all(&|text| redactor.redact_text(text))
            .map_err(|error| error.to_string())?;
        self.publish(&changed);
        Ok(changed.count() + changed_documents + changed_entries + changed_lines)
    }

    /// Drops the old texts from the write log. The texts are replaced
    /// already, so a failure is reported and stops nothing; the next start
    /// truncates the log again.
    fn drop_old_texts(&self) {
        match self.upkeep.truncate_write_log() {
            Ok(WriteLogCheckpoint::Truncated) => {}
            // The disk is fine, so the person gets no alert.
            Ok(WriteLogCheckpoint::Busy) => self
                .log
                .error("a reader kept old texts in the write log until the next start"),
            Err(error) => self.alerts.report_disk_failure(&error.to_string()),
        }
    }

    fn publish(&self, changed: &ChangedBriefingTexts) {
        for agent_id in &changed.personas {
            self.publish_definition(*agent_id);
        }
        for agent_id in &changed.system_prompts {
            self.events.publish(&system_prompt_changed_event(*agent_id));
        }
        for agent_id in &changed.session_names {
            self.events.publish(&session_names_changed_event(*agent_id));
        }
    }

    fn publish_definition(&self, agent_id: AgentId) {
        match self.agents.find(agent_id) {
            Ok(Some(agent)) => {
                let current_task = &self.handlers.use_cases().current_task;
                let task = current_task.handle(agent_id).ok().flatten();
                self.events
                    .publish(&definition_changed_event(&agent, task.as_ref()));
            }
            Ok(None) => {}
            Err(error) => self.alerts.report_disk_failure(&error.to_string()),
        }
    }
}

impl SecretTexts for StoredTextsBridge {
    fn hold(&self) -> Box<dyn HeldSecretTexts + '_> {
        Box::new(HeldStoredTexts {
            bridge: self,
            _gate: self.gate.hold_for_values(),
        })
    }
}

struct HeldStoredTexts<'bridge> {
    bridge: &'bridge StoredTextsBridge,
    _gate: HeldBriefingTexts<'bridge>,
}

impl HeldSecretTexts for HeldStoredTexts<'_> {
    /// The files of the running sessions change first and go back when the
    /// stored texts cannot change. They are copies, so the count leaves them
    /// out.
    fn replace_values(&self, redactor: &dyn TextRedactor) -> Result<usize, String> {
        let instructions = &self.bridge.instructions;
        let earlier = instructions.replace_values(redactor)?;
        let outcome = self.bridge.replace_everywhere(redactor);
        if outcome.is_err() {
            instructions.restore(earlier);
        }
        // After an error too: some documents can be changed already.
        if outcome != Ok(0) {
            self.bridge.drop_old_texts();
        }
        outcome
    }
}

/// Opens the store for a save of a text when the office knows no value yet,
/// as after a start with a locked store (0096/FR-001). The caller holds the
/// gate, so the values that it learns are not older than a change.
pub struct SecretValuesBridge {
    /// Weak, because the service holds the gate through `StoredTextsBridge`,
    /// and the gate holds this bridge: a strong link would keep the store and
    /// the agent handlers alive after the server ended.
    service: Weak<SecretService>,
    redactor: Arc<SecretRedactor>,
    alerts: StorageAlerts,
    /// Set while a store that did not answer in time is still asked, so a
    /// waiting keyring gets one question and not one for each save.
    is_asking: Arc<AtomicBool>,
}

impl SecretValuesBridge {
    #[must_use]
    pub fn new(
        service: &Arc<SecretService>,
        redactor: Arc<SecretRedactor>,
        alerts: StorageAlerts,
    ) -> Self {
        Self {
            service: Arc::downgrade(service),
            redactor,
            alerts,
            is_asking: Arc::default(),
        }
    }
}

/// The question to the store that is open; its end lets the next save ask
/// again, also when the thread that asks panics.
struct OpenQuestion(Arc<AtomicBool>);

impl Drop for OpenQuestion {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl SecretValuesSource for SecretValuesBridge {
    fn learn_when_unknown(&self) {
        // Without the service the office is ending, so there is nothing to ask.
        let Some(service) = self.service.upgrade() else {
            return;
        };
        if !self.redactor.knows_no_value() || self.is_asking.swap(true, Ordering::SeqCst) {
            return;
        }
        let question = OpenQuestion(Arc::clone(&self.is_asking));
        let (sender, answer) = mpsc::channel();
        thread::spawn(move || {
            let opened = service.open_all();
            drop(question);
            // An answer after the limit has no reader and is dropped: a
            // secret may have changed since. The next save asks again.
            let _ = sender.send(opened);
        });
        match answer.recv_timeout(OPEN_LIMIT) {
            Ok(Ok(Some(values))) => self.redactor.replace_all(&values),
            Ok(Err(error)) => self.alerts.report_disk_failure(&error.to_string()),
            Ok(Ok(None)) | Err(_) => {}
        }
    }

    fn are_values_known(&self) -> bool {
        if !self.redactor.knows_no_value() {
            return true;
        }
        let Some(service) = self.service.upgrade() else {
            return false;
        };
        service.has_secrets().is_ok_and(|has_secrets| !has_secrets)
    }
}
