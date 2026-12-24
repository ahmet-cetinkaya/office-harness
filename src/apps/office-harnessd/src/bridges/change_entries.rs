// SPDX-License-Identifier: AGPL-3.0-or-later

//! The entries of the action record that a change of the organization writes:
//! one per agent, announced to the clients with `action.recorded` (0040 D7,
//! 0044 D12).

use agent_application::common::actor_scope::ActorScope;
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
pub struct ChangeEntries {
    record: RecordActionHandler,
    hub: EventHub,
    alerts: StorageAlerts,
}

impl ChangeEntries {
    #[must_use]
    pub fn new(record: RecordActionHandler, hub: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            record,
            hub,
            alerts,
        }
    }

    /// Writes a change that only the person can make.
    pub fn write_of_person(&self, kind: ActionKind, agent_id: AgentId, detail: String) {
        self.write(Actor::User, None, kind, agent_id, detail);
    }

    /// Writes a change of whoever made the request that runs now: the person,
    /// an agent, or a schedule.
    pub fn write_of_requester(&self, kind: ActionKind, agent_id: AgentId, detail: String) {
        let label = ActorScope::label().map(|label| label.to_string());
        self.write(ActorScope::current(), label, kind, agent_id, detail);
    }

    fn write(
        &self,
        actor: Actor,
        actor_label: Option<String>,
        kind: ActionKind,
        agent_id: AgentId,
        detail: String,
    ) {
        let stored = self.record.handle(&ActionRecord {
            actor,
            target_agent_id: Some(agent_id),
            action: kind,
            result: ActionResult::Ok,
            detail: Some(detail),
            actor_label,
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
