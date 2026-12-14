// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::interfaces::Clock;
use agent_application::common::models::entries_lost_detail;
use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use audit_presentation::action_recorded_event;
use kernel::Actor;

use super::SystemClock;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;

/// Writes the entries of the start of the server that belong to no agent
/// (0063/FR-003): the waiting entries whose target cannot be read, or whose
/// whole table cannot be read. They show in the office record, the list of
/// entries with no target agent. `ActionRecorderBridge` always writes a
/// target, so this goes to the record handler as `PersonRefusalJournal` does.
#[derive(Clone)]
pub struct KeptEntryJournal {
    record: RecordActionHandler,
    hub: EventHub,
    alerts: StorageAlerts,
}

impl KeptEntryJournal {
    #[must_use]
    pub fn new(record: RecordActionHandler, hub: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            record,
            hub,
            alerts,
        }
    }

    /// Records that `count` waiting entries of no known target could not be
    /// read at the start; `None` is a count that is unknown, because the
    /// table could not be read at all.
    pub fn lost_in_office(&self, count: Option<usize>) {
        let stored = self.record.handle(&ActionRecord {
            actor: Actor::Office,
            target_agent_id: None,
            action: ActionKind::EntriesLost,
            result: ActionResult::Ok,
            detail: Some(entries_lost_detail(count)),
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
