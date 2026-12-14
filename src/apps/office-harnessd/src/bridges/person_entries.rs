// SPDX-License-Identifier: AGPL-3.0-or-later

//! The entries of the action record that the person's own changes write: one
//! per agent, with the person as actor, announced to the clients with
//! `action.recorded` (0040 D7, 0044 D12).

use agent_application::common::interfaces::Clock;
use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use audit_presentation::action_recorded_event;
use kernel::{Actor, AgentId};

use super::SystemClock;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;

/// Writes one entry of one kind for one agent. A failed record write is
/// reported through the alerts: the change itself is already stored.
pub struct PersonEntries {
    record: RecordActionHandler,
    hub: EventHub,
    alerts: StorageAlerts,
}

impl PersonEntries {
    #[must_use]
    pub fn new(record: RecordActionHandler, hub: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            record,
            hub,
            alerts,
        }
    }

    pub fn write(&self, kind: ActionKind, agent_id: AgentId, detail: String) {
        let stored = self.record.handle(&ActionRecord {
            actor: Actor::User,
            target_agent_id: Some(agent_id),
            action: kind,
            result: ActionResult::Ok,
            detail: Some(detail),
            actor_label: None,
            at: SystemClock.now(),
        });
        match stored {
            Ok(entry) => self.hub.publish(&action_recorded_event(&entry)),
            Err(error) => self
                .alerts
                .report_disk_failure(&format!("the action record failed: {error}")),
        }
    }
}
