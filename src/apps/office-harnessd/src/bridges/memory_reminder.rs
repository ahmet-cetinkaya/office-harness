// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use audit_application::common::errors::AuditError;
use audit_domain::ActionKind;
use audit_infrastructure::persistence::ActionRepository;
use hierarchy_domain::{ReportKind, recorded_report_kind};
use kernel::AgentId;

use super::MemoryReach;

/// What an agent writes into the memory, proposals included.
const MEMORY_WRITES: [ActionKind; 5] = [
    ActionKind::MemoryEntryAdd,
    ActionKind::MemoryEntryReplace,
    ActionKind::MemoryEntryPropose,
    ActionKind::MemoryChangePropose,
    ActionKind::MemoryRemovalPropose,
];
/// What begins another session. A continued session is the same one.
const SESSION_BEGINNINGS: [ActionKind; 3] = [
    ActionKind::Start,
    ActionKind::NewTask,
    ActionKind::TaskSessionOpened,
];

/// Says whether the answer to a `done` report reminds its sender of the
/// memory (0119/FR-005). It reads the action record, so an answer stays right
/// after a sleep and a start of the server.
pub struct MemoryReminder {
    actions: ActionRepository,
    reach: Arc<MemoryReach>,
}

impl MemoryReminder {
    #[must_use]
    pub fn new(actions: ActionRepository, reach: Arc<MemoryReach>) -> Self {
        Self { actions, reach }
    }

    /// Whether the agent kept nothing in the memory since its last accepted
    /// `done` report or, without one, since its session began. The caller asks
    /// before the office records the report that it answers.
    ///
    /// # Errors
    /// The text of a failure to read the office.
    pub fn is_due(&self, sender: AgentId) -> Result<bool, String> {
        if !self.reach.has_lasting_memory(sender)? {
            return Ok(false);
        }
        self.has_kept_nothing(sender)
            .map_err(|error| error.to_string())
    }

    fn has_kept_nothing(&self, sender: AgentId) -> Result<bool, AuditError> {
        let Some(last_write) = self.actions.newest_of(sender, &MEMORY_WRITES)? else {
            return Ok(true);
        };
        if self.has_done_report_after(sender, last_write)? {
            return Ok(true);
        }
        let is_in_another_session = self
            .actions
            .newest_of(sender, &SESSION_BEGINNINGS)?
            .is_some_and(|began| began > last_write);
        // An earlier report comes before the session as a beginning.
        Ok(is_in_another_session && !self.has_done_report_after(sender, 0)?)
    }

    fn has_done_report_after(&self, sender: AgentId, after: i64) -> Result<bool, AuditError> {
        let details = self
            .actions
            .details_by_after(sender, ActionKind::Report, after)?;
        Ok(details
            .iter()
            .any(|detail| recorded_report_kind(detail) == Some(ReportKind::Done)))
    }
}
