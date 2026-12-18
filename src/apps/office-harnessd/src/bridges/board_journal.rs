// SPDX-License-Identifier: AGPL-3.0-or-later

use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use audit_presentation::action_recorded_event;
use kernel::{Actor, AgentId};

use super::SystemClock;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;
use agent_application::common::interfaces::Clock;

/// Writes the deletes of board cards by agents (0030/FR-006) and the kept
/// structure changes of agents (0074/FR-007) into the action record, and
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

    fn record(&self, agent: AgentId, action: ActionKind, detail: &str) {
        let stored = self.record.handle(&ActionRecord {
            actor: Actor::Agent(agent),
            target_agent_id: Some(agent),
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
