// SPDX-License-Identifier: AGPL-3.0-or-later

use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use audit_presentation::action_recorded_event;
use kernel::Actor;

use super::SystemClock;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;
use agent_application::common::interfaces::Clock;

/// The most characters of a refusal that the record keeps.
const MAX_REASON_CHARS: usize = 200;

/// Writes a refused temp create of the person into the action record
/// (0020/FR-001, FR-003). No agent exists for the create, so the entry
/// belongs to the office and shows in the office's record with the person as
/// the actor. A failed write is the bridge's to report: the create is refused
/// either way.
#[derive(Clone)]
pub struct PersonRefusalJournal {
    record: RecordActionHandler,
    hub: EventHub,
    alerts: StorageAlerts,
}

impl PersonRefusalJournal {
    #[must_use]
    pub fn new(record: RecordActionHandler, hub: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            record,
            hub,
            alerts,
        }
    }

    /// Records that the person's create of a temp was refused for `reason`.
    pub fn temp_create_refused(&self, reason: &str) {
        let stored = self.record.handle(&ActionRecord {
            actor: Actor::User,
            target_agent_id: None,
            action: ActionKind::Refused,
            result: ActionResult::Failed(plain_and_short(reason)),
            detail: None,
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

/// The reason can carry words of the client (a name), so a control character
/// becomes a space and the text is cut at the bound.
fn plain_and_short(reason: &str) -> String {
    reason
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .take(MAX_REASON_CHARS)
        .collect()
}
