// SPDX-License-Identifier: AGPL-3.0-or-later

use compaction_domain::{RunActor, RunResult, ShareLevel, Trigger};
use kernel::{AgentId, Timestamp};

/// A run as kept. It is open while it has no result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub id: i64,
    pub agent_id: AgentId,
    pub trigger: Trigger,
    pub actor: RunActor,
    pub level: Option<ShareLevel>,
    pub session_run: Option<String>,
    pub share_before: Option<u8>,
    pub asked_at: Timestamp,
    pub submitted_at: Option<Timestamp>,
    /// Whether the session sent compaction reports at the submit.
    pub session_reports: Option<bool>,
    pub result: Option<RunResult>,
    pub reason: Option<String>,
    pub share_after: Option<u8>,
    pub ended_at: Option<Timestamp>,
}

impl Run {
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.result.is_none()
    }
}
