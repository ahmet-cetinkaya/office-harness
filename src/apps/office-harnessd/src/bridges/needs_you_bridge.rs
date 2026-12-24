// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};

use agent_application::common::interfaces::AgentStore;
use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use kernel::{AgentId, TextRedactor, Timestamp};
use notification_application::commands::confirmations::ConfirmationService;
use notification_application::commands::documents::{KeptDocuments, SeenCopy};
use notification_application::commands::needs_you::{
    AnswerOutcome, NeedsYouClearReason, NeedsYouService,
};
use notification_application::common::errors::NotificationApplicationError;
use notification_application::common::interfaces::AgentNameLookup;
use notification_domain::{
    AnswerState, AttentionEvent, ItemDocument, ItemReport, NeedsYouItem, NotificationId,
};
use notification_presentation::NeedsYouUseCases;
use serde_json::Value;

use super::answer_wake::WakeStages;
use super::needs_you_answers::with_answers;
use super::{CurrentSessions, WaitingListListener};
use crate::bootstrap::{ServerLog, StorageAlerts};
use crate::server::EventHub;

/// Answers the queue order's name tie-break from the agent module's store. A
/// failed or empty lookup gives an empty name: the order then falls back to
/// the wait time alone.
pub struct AgentNames {
    agents: Arc<dyn AgentStore>,
}

impl AgentNames {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>) -> Self {
        Self { agents }
    }
}

impl AgentNameLookup for AgentNames {
    fn name_of(&self, agent_id: AgentId) -> String {
        match self.agents.find(agent_id) {
            Ok(Some(agent)) => agent.name.as_str().to_owned(),
            _ => String::new(),
        }
    }
}

/// The one place that changes the Needs you queue and tells the clients: each
/// change that took effect is followed by `needs_you.changed` with the whole
/// ordered list (0008 contract). A failed write is reported like the
/// notification bridge reports one, and the queue stays as it was.
///
/// One turn lock covers each write, the list read after it, and the publish,
/// so a clear cannot slip between a find and a save, and two changes cannot
/// publish their lists in reverse order.
#[derive(Clone)]
pub struct NeedsYouBridge {
    service: NeedsYouService,
    pub(super) agents: Arc<dyn AgentStore>,
    hub: EventHub,
    alerts: StorageAlerts,
    log: ServerLog,
    sessions: Arc<CurrentSessions>,
    /// The agents' queues, joined after the bridge exists because the queue
    /// is built over the bridge's outcomes. Weak, so the join is no cycle.
    pub(super) queue: Arc<OnceLock<Weak<SendDirectiveHandler>>>,
    /// The confirmation items of agents' requests, joined like the queue
    /// (0074 D7, `needs_you_confirmations`).
    pub(super) confirmations: Arc<OnceLock<ConfirmationService>>,
    /// The wake stage that each waiting answer shows (0055 D7).
    wake_stages: WakeStages,
    turn: Arc<Mutex<()>>,
    /// The kept documents of the items (0107).
    documents: KeptDocuments,
}

impl NeedsYouBridge {
    #[must_use]
    pub fn new(
        service: NeedsYouService,
        agents: Arc<dyn AgentStore>,
        hub: EventHub,
        alerts: StorageAlerts,
        log: ServerLog,
        sessions: Arc<CurrentSessions>,
        documents: KeptDocuments,
    ) -> Self {
        Self {
            service,
            agents,
            hub,
            alerts,
            log,
            sessions,
            queue: Arc::new(OnceLock::new()),
            confirmations: Arc::new(OnceLock::new()),
            wake_stages: WakeStages::default(),
            turn: Arc::new(Mutex::new(())),
            documents,
        }
    }

    /// Joins the queue whose waiting list gives each answer its place and
    /// reason. The first call counts.
    pub fn connect_queue(&self, queue: &Arc<SendDirectiveHandler>) {
        let _ = self.queue.set(Arc::downgrade(queue));
    }

    /// The items in their wire form, each with its `answer` object (0055 D9).
    #[must_use]
    pub fn with_answers(&self, items: &[NeedsYouItem]) -> Vec<Value> {
        let queue = self.queue.get().and_then(Weak::upgrade);
        with_answers(items, &self.sessions, queue.as_deref(), &self.wake_stages)
    }

    /// The wake stages that the items show; clones share them.
    #[must_use]
    pub fn wake_stages(&self) -> WakeStages {
        self.wake_stages.clone()
    }

    /// Applies what became of the answer `entry` to the agent's item and
    /// tells the clients when the item changed or went away. It takes the
    /// turn lock and the database; the republish then also reads the waiting
    /// list (queue lock) and the leaf locks (sessions, wait cause). Never
    /// `StatusOrder` or `TaskOrder`, and no caller holds the queue lock
    /// (0055 D10).
    pub fn settle_answer(&self, agent_id: AgentId, entry: &str, outcome: AnswerOutcome) {
        let _turn = self.take_turn();
        let settled = self.service.settle_answer(agent_id, entry, outcome);
        self.publish_if_changed("settled", agent_id, settled);
    }

    /// Tells the clients again when the agent has an item: its offer follows
    /// the agent's current session (0055 D9).
    pub fn republish_for(&self, agent_id: AgentId) {
        let _turn = self.take_turn();
        match self.service.item_of(agent_id) {
            Ok(item) => self.publish_when(item.is_some()),
            Err(error) => self.report("the item of an agent could not be read", &error),
        }
    }

    /// Records one attention event; `origin` is the notification it created,
    /// none for a coalesced bell. `announce_origin` runs once the item is
    /// stored and before the list goes out: a client that reads the origin on
    /// arrival then finds the item to clear (0008 D3).
    pub fn record(
        &self,
        agent_id: AgentId,
        event: AttentionEvent,
        origin: Option<NotificationId>,
        announce_origin: impl FnOnce(),
    ) {
        let _turn = self.take_turn();
        let session = self.sessions.key_of(agent_id);
        let outcome = self
            .service
            .record(agent_id, event, origin, session)
            .map(|_| true);
        announce_origin();
        self.publish_if_changed("recorded", agent_id, outcome);
    }

    /// Gives the agent's item `event` in place of a permission ask, and tells
    /// the clients. An item with another latest event stays, and an agent
    /// without an item gets none.
    pub fn replace_permission_ask(&self, agent_id: AgentId, event: AttentionEvent) {
        let _turn = self.take_turn();
        let session = self.sessions.key_of(agent_id);
        let outcome = self
            .service
            .replace_permission_ask(agent_id, event, session);
        self.publish_if_changed("replaced", agent_id, outcome);
    }

    /// Records a report for the person on the agent's item, with the same
    /// order of origin, store, and publish as `record` (0015/FR-007). True
    /// when the item is stored.
    pub fn record_report(
        &self,
        agent_id: AgentId,
        report: ItemReport,
        origin: Option<NotificationId>,
        announce_origin: impl FnOnce(),
    ) -> bool {
        let _turn = self.take_turn();
        let session = self.sessions.key_of(agent_id);
        let outcome = self
            .service
            .record_report(agent_id, report, origin, session)
            .map(|_| true);
        let is_stored = outcome.is_ok();
        announce_origin();
        self.publish_if_changed("recorded", agent_id, outcome);
        is_stored
    }

    /// The id of the document that the agent's report holds now.
    #[must_use]
    pub fn document_of(&self, agent_id: AgentId) -> Option<String> {
        let item = self.service.item_of(agent_id).ok().flatten()?;
        Some(item.report?.document?.id)
    }

    /// What the person's window got of the document, for the record of an
    /// answer or a decision (0107/FR-012).
    #[must_use]
    pub fn seen_copy(&self, document: &ItemDocument) -> SeenCopy {
        self.documents.seen(&document.id)
    }

    /// Replaces the secret values in the kept documents, their names, and the
    /// choices, and tells the clients when one changed (0107/FR-004). How
    /// many texts changed. The caller holds the gate of the stored texts, so
    /// no document is taken meanwhile.
    ///
    /// # Errors
    /// The text of a failed read, write or removal. Some texts can be changed
    /// then.
    pub fn replace_values(&self, redactor: &dyn TextRedactor) -> Result<usize, String> {
        let _turn = self.take_turn();
        let outcome = self
            .documents
            .replace_values(&|text| redactor.redact_text(text), &|cause| {
                self.report("an unreadable document was removed", cause);
            });
        self.publish_when(outcome != Ok(0));
        outcome.map_err(|error| error.to_string())
    }

    /// Removes the documents that the change of the queue left without an
    /// item (0107/FR-003). The next change or start removes one that stays.
    fn clear_documents(&self) {
        if let Err(error) = self.documents.clear_unnamed() {
            self.report("a document without an item was not removed", &error);
        }
    }

    /// Takes the turn lock for the check and the set of an accepted answer:
    /// no item change and no second Send comes between them (0055/D10). The
    /// caller holds `StatusOrder` already, and the lock is released when the
    /// returned turn is dropped.
    #[must_use]
    pub fn begin_answer(&self) -> AnswerTurn<'_> {
        AnswerTurn {
            bridge: self,
            _turn: self.take_turn(),
        }
    }

    pub fn clear(&self, agent_id: AgentId, reason: NeedsYouClearReason) {
        let _turn = self.take_turn();
        let outcome = self.service.clear(agent_id, reason);
        self.publish_if_changed("cleared", agent_id, outcome);
    }

    /// A read of the notification that created an item clears the item.
    pub fn clear_on_read(&self, notification_id: NotificationId) {
        let _turn = self.take_turn();
        let outcome = self.service.clear_on_read(notification_id);
        self.publish_if_changed("cleared by a read", notification_id, outcome);
    }

    /// Drops the items of agents that no longer exist or are archived: after
    /// a delete, and at start for agents deleted or archived while the server
    /// was down (a crash between an archive and its cleanup, 0044/FR-002).
    pub fn forget_deleted_agents(&self) {
        let _turn = self.take_turn();
        let outcome = self.active_agents().and_then(|existing| {
            self.service
                .forget_missing(&existing)
                .map_err(|error| error.to_string())
        });
        match outcome {
            Ok(removed) => self.publish_when(removed),
            Err(error) => self.report_cleanup_failure(&error),
        }
    }

    /// Drops the items of agents that an archive took out of the active
    /// office (0044/FR-002), and tells the clients once.
    pub fn forget_archived_agents(&self, agent_ids: &[AgentId]) {
        let _turn = self.take_turn();
        let mut changed = false;
        for agent_id in agent_ids {
            match self.service.clear(*agent_id, NeedsYouClearReason::Stopped) {
                Ok(cleared) => changed |= cleared,
                Err(error) => self.report(
                    &format!("the item of the archived agent {agent_id} was not removed"),
                    &error,
                ),
            }
        }
        self.publish_when(changed);
    }

    /// A failed cleanup leaves items of agents that are gone, so it raises
    /// the storage alert like the hold cleanup does.
    fn report_cleanup_failure(&self, error: &str) {
        self.alerts
            .report_disk_failure(&format!("the items of deleted agents were kept: {error}"));
    }

    pub(super) fn take_turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn active_agents(&self) -> Result<Vec<AgentId>, String> {
        let listed = self.agents.list().map_err(|error| error.to_string())?;
        Ok(listed
            .iter()
            .filter(|agent| !agent.is_archived())
            .map(|agent| agent.id)
            .collect())
    }

    fn publish_if_changed(
        &self,
        action: &str,
        subject: impl std::fmt::Display,
        outcome: Result<bool, NotificationApplicationError>,
    ) {
        match outcome {
            Ok(changed) => self.publish_when(changed),
            Err(error) => self.report(&format!("the item of {subject} was not {action}"), &error),
        }
    }

    pub(super) fn publish_when(&self, changed: bool) {
        if !changed {
            return;
        }
        self.clear_documents();
        match self.service.list() {
            Ok(items) => self
                .hub
                .publish(&notification_presentation::needs_you_changed_event(
                    self.entries_json(&items),
                )),
            Err(error) => self.report("the needs-you list could not be read", &error),
        }
    }

    pub(crate) fn report(&self, what: &str, error: &NotificationApplicationError) {
        let message = format!("{what}: {error}");
        if error.is_disk_failure() {
            self.alerts.report_disk_failure(&message);
        } else {
            self.log.error(&message);
        }
    }
}

/// The turn lock of the bridge, held while an answer is checked and set.
pub struct AnswerTurn<'bridge> {
    bridge: &'bridge NeedsYouBridge,
    _turn: MutexGuard<'bridge, ()>,
}

impl AnswerTurn<'_> {
    /// The agent's item as it is while the turn is held.
    ///
    /// # Errors
    /// `Storage` when the item cannot be read.
    pub fn item_of(
        &self,
        agent_id: AgentId,
    ) -> Result<Option<NeedsYouItem>, NotificationApplicationError> {
        self.bridge.service.item_of(agent_id)
    }

    /// Sets `item` to wait for the answer `entry` and tells the clients. The
    /// caller reports a failure, because it decides what the failure means
    /// for the answer.
    ///
    /// # Errors
    /// `Storage` when the item cannot be saved; the item stays as it was.
    pub fn keep_waiting(
        &self,
        item: NeedsYouItem,
        entry: String,
        quoted: Option<(String, Timestamp)>,
    ) -> Result<(), NotificationApplicationError> {
        self.bridge
            .service
            .keep_waiting_answer(item, entry, quoted)?;
        self.bridge.publish_when(true);
        Ok(())
    }
}

/// The protocol handlers read and dismiss through the bridge, so a dismiss
/// is followed by `needs_you.changed` like every other change.
impl NeedsYouUseCases for NeedsYouBridge {
    fn list(&self) -> Result<Vec<NeedsYouItem>, NotificationApplicationError> {
        self.service.list()
    }

    fn dismiss(
        &self,
        agent_id: AgentId,
        shown_event_id: Option<&str>,
    ) -> Result<Vec<NeedsYouItem>, NotificationApplicationError> {
        let _turn = self.take_turn();
        let items = self.service.dismiss(agent_id, shown_event_id)?;
        self.publish_when(true);
        Ok(items)
    }

    fn items_json(&self, items: &[NeedsYouItem]) -> Vec<Value> {
        self.entries_json(items)
    }
}

/// A change of an agent's waiting list shows on its item while an answer
/// waits: the place and the wait reason are part of the item (0055 D9).
impl WaitingListListener for NeedsYouBridge {
    fn changed(&self, agent: AgentId) {
        let _turn = self.take_turn();
        match self.service.item_of(agent) {
            Ok(item) => self.publish_when(item.is_some_and(|item| has_waiting_answer(&item))),
            Err(error) => self.report("the item of an agent could not be read", &error),
        }
    }
}

fn has_waiting_answer(item: &NeedsYouItem) -> bool {
    item.answer
        .as_ref()
        .is_some_and(|answer| answer.state == AnswerState::Waits)
}

/// The bridge tests keep no document.
#[cfg(test)]
struct NoDocuments;

#[cfg(test)]
impl notification_application::common::interfaces::DocumentFiles for NoDocuments {
    fn write(&self, _: &str, _: &[u8]) -> Result<(), NotificationApplicationError> {
        Ok(())
    }

    fn read(&self, _: &str) -> Result<Option<Vec<u8>>, NotificationApplicationError> {
        Ok(None)
    }

    fn remove(&self, _: &str) -> Result<(), NotificationApplicationError> {
        Ok(())
    }

    fn sweep(
        &self,
        _: &std::collections::HashSet<String>,
    ) -> Result<usize, NotificationApplicationError> {
        Ok(0)
    }
}

#[cfg(test)]
impl NeedsYouBridge {
    /// A queue over an in-memory database, for the bridge tests.
    pub(crate) fn in_memory(
        agents: Arc<dyn AgentStore>,
        hub: EventHub,
        alerts: StorageAlerts,
        log: ServerLog,
    ) -> Self {
        let connection = rusqlite::Connection::open_in_memory().expect("open");
        for script in notification_infrastructure::persistence::SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
        let connection = Arc::new(std::sync::Mutex::new(connection));
        let store = Arc::new(
            notification_infrastructure::persistence::NeedsYouRepository::new(Arc::clone(
                &connection,
            )),
        );
        let documents = KeptDocuments::new(
            Arc::new(NoDocuments),
            Arc::clone(&store) as _,
            Arc::new(
                notification_infrastructure::persistence::ConfirmationRepository::new(connection),
            ),
        );
        let service = NeedsYouService::new(store, Arc::new(AgentNames::new(Arc::clone(&agents))));
        Self::new(
            service,
            agents,
            hub,
            alerts,
            log,
            Arc::new(CurrentSessions::default()),
            documents,
        )
    }

    /// The queue as the clients see it.
    pub(crate) fn items(&self) -> Vec<notification_domain::NeedsYouItem> {
        self.service.list().expect("list")
    }
}
