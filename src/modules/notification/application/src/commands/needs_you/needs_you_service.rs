// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::Arc;

use kernel::{AgentId, Timestamp};
use notification_domain::{
    AfterSubmit, AttentionEvent, AttentionKind, ItemReport, NeedsYouItem, NotificationId, order,
    record_event, record_report,
};

use super::NeedsYouClearReason;
use crate::common::errors::NotificationApplicationError;
use crate::common::interfaces::{AgentNameLookup, NeedsYouStore};

/// What became of an answer, as the item shows it (0055 D9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerOutcome {
    Submitted,
    Unsubmitted { reason: String },
    Withdrawn { reason: String, text: String },
    CutOff { text: String },
    Lost,
}

/// Keeps one needs-you item per agent (0008 D1, D2).
///
/// The clearing methods return true when an item went away, so the caller
/// knows whether to publish the changed list.
#[derive(Clone)]
pub struct NeedsYouService {
    store: Arc<dyn NeedsYouStore>,
    names: Arc<dyn AgentNameLookup>,
}

impl NeedsYouService {
    #[must_use]
    pub fn new(store: Arc<dyn NeedsYouStore>, names: Arc<dyn AgentNameLookup>) -> Self {
        Self { store, names }
    }

    /// Records an attention event: a new item, or a new latest event on the
    /// agent's item. `session` is the agent's current session key.
    ///
    /// # Errors
    /// `Storage`.
    pub fn record(
        &self,
        agent_id: AgentId,
        event: AttentionEvent,
        origin: Option<NotificationId>,
        session: Option<String>,
    ) -> Result<NeedsYouItem, NotificationApplicationError> {
        let existing = self.store.find(agent_id)?;
        let item = record_event(existing, agent_id, event, origin).in_session(session);
        self.store.save(&item)?;
        Ok(item)
    }

    /// Records `event` on the agent's item when its latest event is a
    /// permission ask. False when it is not, or when the agent has no item.
    ///
    /// # Errors
    /// `Storage`.
    pub fn replace_permission_ask(
        &self,
        agent_id: AgentId,
        event: AttentionEvent,
        session: Option<String>,
    ) -> Result<bool, NotificationApplicationError> {
        let Some(item) = self.store.find(agent_id)? else {
            return Ok(false);
        };
        if item.latest.kind != AttentionKind::PermissionAsked {
            return Ok(false);
        }
        self.record(agent_id, event, None, session)?;
        Ok(true)
    }

    /// Records a report for the person: the item's latest event, kept on the
    /// item through later events (0015/FR-007, FR-008).
    ///
    /// # Errors
    /// `Storage`.
    pub fn record_report(
        &self,
        agent_id: AgentId,
        report: ItemReport,
        origin: Option<NotificationId>,
        session: Option<String>,
    ) -> Result<NeedsYouItem, NotificationApplicationError> {
        let existing = self.store.find(agent_id)?;
        let item = record_report(existing, agent_id, report, origin).in_session(session);
        self.store.save(&item)?;
        Ok(item)
    }

    /// The agent's item, if it has one.
    ///
    /// # Errors
    /// `Storage`.
    pub fn item_of(
        &self,
        agent_id: AgentId,
    ) -> Result<Option<NeedsYouItem>, NotificationApplicationError> {
        self.store.find(agent_id)
    }

    /// Stores `item` with its answer set to waiting for `entry`; `quoted` is
    /// the kind and accept time of the report that the answer replies to.
    ///
    /// # Errors
    /// `Storage`.
    pub fn keep_waiting_answer(
        &self,
        mut item: NeedsYouItem,
        entry: String,
        quoted: Option<(String, Timestamp)>,
    ) -> Result<(), NotificationApplicationError> {
        let report_id = item.report.as_ref().map(|report| report.id.clone());
        let (quoted_kind, quoted_at) = quoted.unzip();
        item.answer_accepted(entry, report_id, quoted_kind, quoted_at);
        self.store.save(&item)
    }

    /// Applies what became of the answer `entry` to the agent's item. The
    /// item changes only when its last answer is `entry`; a submitted answer
    /// removes the item unless a newer report came. True when the item
    /// changed or went away.
    ///
    /// # Errors
    /// `Storage`.
    pub fn settle_answer(
        &self,
        agent_id: AgentId,
        entry: &str,
        outcome: AnswerOutcome,
    ) -> Result<bool, NotificationApplicationError> {
        let Some(mut item) = self.store.find(agent_id)? else {
            return Ok(false);
        };
        let is_changed = match outcome {
            AnswerOutcome::Submitted => match item.answer_submitted(entry) {
                AfterSubmit::Unchanged => false,
                AfterSubmit::Removed => return self.store.remove(agent_id),
                AfterSubmit::Kept => true,
            },
            AnswerOutcome::Unsubmitted { reason } => item.answer_unsubmitted(entry, reason),
            AnswerOutcome::Withdrawn { reason, text } => item.answer_withdrawn(entry, reason, text),
            AnswerOutcome::CutOff { text } => item.answer_cut_off(entry, text),
            AnswerOutcome::Lost => item.answer_lost(entry),
        };
        if is_changed {
            self.store.save(&item)?;
        }
        Ok(is_changed)
    }

    /// Clears the agent's item when the reason applies to it.
    ///
    /// # Errors
    /// `Storage`.
    pub fn clear(
        &self,
        agent_id: AgentId,
        reason: NeedsYouClearReason,
    ) -> Result<bool, NotificationApplicationError> {
        match self.store.find(agent_id)? {
            Some(item) if reason.clears(&item) => self.store.remove(agent_id),
            _ => Ok(false),
        }
    }

    /// Clears the item that the notification created, as its read does. An
    /// item that holds a question stays, as at an open (0008/FR-004).
    ///
    /// # Errors
    /// `Storage`.
    pub fn clear_on_read(
        &self,
        notification_id: NotificationId,
    ) -> Result<bool, NotificationApplicationError> {
        let holds_question = self
            .store
            .list()?
            .iter()
            .any(|item| item.origin == Some(notification_id) && item.holds_question());
        if holds_question {
            return Ok(false);
        }
        self.store.remove_by_origin(notification_id)
    }

    /// Removes the agent's item on the user's request and returns the list
    /// that is left. Nothing is marked read. `shown_event_id` is the latest
    /// event that the person saw, when the window names it (0107).
    ///
    /// # Errors
    /// `NotFound` when the agent has no item, `ItemChanged` when the item has
    /// a later event than the shown one, `Storage`.
    pub fn dismiss(
        &self,
        agent_id: AgentId,
        shown_event_id: Option<&str>,
    ) -> Result<Vec<NeedsYouItem>, NotificationApplicationError> {
        let Some(item) = self.store.find(agent_id)? else {
            return Err(NotificationApplicationError::NotFound(format!(
                "agent {agent_id} has no needs-you item"
            )));
        };
        if shown_event_id.is_some_and(|shown| shown != item.latest_id) {
            return Err(NotificationApplicationError::ItemChanged);
        }
        self.store.remove(agent_id)?;
        self.list()
    }

    /// Every item in the queue order.
    ///
    /// # Errors
    /// `Storage`.
    pub fn list(&self) -> Result<Vec<NeedsYouItem>, NotificationApplicationError> {
        let items = self.store.list()?;
        Ok(order(items, |agent_id| self.names.name_of(agent_id)))
    }

    /// Drops the items of agents that no longer exist, for the ones deleted
    /// while the server was down. True when an item went away.
    ///
    /// # Errors
    /// `Storage`.
    pub fn forget_missing(
        &self,
        existing_agents: &[AgentId],
    ) -> Result<bool, NotificationApplicationError> {
        let existing: HashSet<AgentId> = existing_agents.iter().copied().collect();
        let mut removed_any = false;
        for item in self.store.list()? {
            if !existing.contains(&item.agent_id) {
                removed_any |= self.store.remove(item.agent_id)?;
            }
        }
        Ok(removed_any)
    }
}
