// SPDX-License-Identifier: AGPL-3.0-or-later

use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use audit_presentation::action_recorded_event;
use kernel::{Actor, AgentId};
use memory_presentation::{PersonAction, WriteAction};

use super::SystemClock;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;
use agent_application::common::interfaces::Clock;

/// A change of the person at the search by meaning (0120/FR-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeaningChange {
    SwitchedOn,
    SwitchedOff,
    /// Another address or model, or a reach that was confirmed again.
    Changed,
}

/// Writes the deletes of board cards by agents (0030/FR-006), and the kept
/// structure changes, the confirmation requests of agents with their
/// decisions (0074/FR-005, FR-007), and the writes of agents and the changes
/// of the person in the memory (0100/FR-005, 0101/FR-002), into the action record, and
/// tells the clients with `action.recorded`. The agent is the actor and the
/// target, so the entry shows in the agent's details; the detail holds the
/// card's title or the names of the change. A failed write is the bridge's
/// to report: the change already happened.
#[derive(Clone)]
pub struct BoardJournal {
    record: RecordActionHandler,
    hub: EventHub,
    alerts: StorageAlerts,
}

impl BoardJournal {
    #[must_use]
    pub fn new(record: RecordActionHandler, hub: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            record,
            hub,
            alerts,
        }
    }

    /// Records that `agent` deleted the card titled `title`.
    pub fn card_deleted(&self, agent: AgentId, title: &str) {
        self.record(agent, ActionKind::BoardCardDelete, title);
    }

    /// Records a kept change of the office structure by `agent` (0074/FR-007),
    /// with a detail built from names only.
    pub fn structure_changed(&self, agent: AgentId, detail: &str) {
        self.record(agent, ActionKind::StructureChange, detail);
    }

    /// Records a write of `agent` that the memory kept (0100/FR-005), with
    /// the scope and the title and never the text.
    pub fn memory_written(&self, agent: AgentId, action: WriteAction, detail: &str) {
        let kind = match action {
            WriteAction::Added => ActionKind::MemoryEntryAdd,
            WriteAction::Replaced => ActionKind::MemoryEntryReplace,
            WriteAction::EntryProposed => ActionKind::MemoryEntryPropose,
            WriteAction::ChangeProposed => ActionKind::MemoryChangePropose,
            WriteAction::RemovalProposed => ActionKind::MemoryRemovalPropose,
        };
        self.record(agent, kind, detail);
    }

    /// Records a change of the person that the memory kept (0101/FR-002), with
    /// the scope and the title and never the text.
    pub fn memory_changed_by_person(&self, action: PersonAction, detail: &str) {
        let kind = match action {
            PersonAction::Added => ActionKind::MemoryEntryAdd,
            PersonAction::Replaced => ActionKind::MemoryEntryReplace,
            PersonAction::Pinned => ActionKind::MemoryEntryPin,
            PersonAction::Unpinned => ActionKind::MemoryEntryUnpin,
            PersonAction::Confirmed => ActionKind::MemoryEntryConfirm,
            PersonAction::Archived => ActionKind::MemoryEntryArchive,
            PersonAction::Restored => ActionKind::MemoryEntryRestore,
            PersonAction::Deleted => ActionKind::MemoryEntryDelete,
            PersonAction::Approved => ActionKind::MemoryProposalApprove,
            PersonAction::ApprovedEdited => ActionKind::MemoryProposalApproveEdited,
            PersonAction::Rejected => ActionKind::MemoryProposalReject,
            PersonAction::Undone => ActionKind::MemoryUndo,
        };
        self.append(Actor::User, None, kind, detail);
    }

    /// Records a change of the search by meaning (0120/FR-004), with the model
    /// and the address.
    pub fn meaning_changed_by_person(&self, change: MeaningChange, detail: &str) {
        let kind = match change {
            MeaningChange::SwitchedOn => ActionKind::MemoryMeaningOn,
            MeaningChange::SwitchedOff => ActionKind::MemoryMeaningOff,
            MeaningChange::Changed => ActionKind::MemoryMeaningChange,
        };
        self.append(Actor::User, None, kind, detail);
    }

    /// Records that `agent` asked the person to confirm an action (0074/FR-005).
    pub fn confirmation_requested(&self, agent: AgentId, detail: &str) {
        self.record(agent, ActionKind::ConfirmationRequested, detail);
    }

    /// Records the person's decision on an item of `asker`, or the office's
    /// finding that it went stale (0074/FR-005). The person is the actor and
    /// the asker the target, so the entry shows in the asker's details.
    pub fn confirmation_decided(&self, asker: AgentId, detail: &str) {
        self.append(
            Actor::User,
            Some(asker),
            ActionKind::ConfirmationDecided,
            detail,
        );
    }

    fn record(&self, agent: AgentId, action: ActionKind, detail: &str) {
        self.append(Actor::Agent(agent), Some(agent), action, detail);
    }

    fn append(&self, actor: Actor, target: Option<AgentId>, action: ActionKind, detail: &str) {
        let stored = self.record.handle(&ActionRecord {
            actor,
            target_agent_id: target,
            action,
            result: ActionResult::Ok,
            detail: Some(detail.to_owned()),
            at: Clock::now(&SystemClock),
            actor_label: None,
        });
        match stored {
            Ok(entry) => self.hub.publish(&action_recorded_event(&entry)),
            Err(error) => self
                .alerts
                .report_disk_failure(&format!("the action record failed: {error}")),
        }
    }
}
