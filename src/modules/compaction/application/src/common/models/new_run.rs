// SPDX-License-Identifier: AGPL-3.0-or-later

use compaction_domain::{RunActor, ShareLevel, Trigger};
use kernel::{AgentId, Timestamp};

/// A run that is asked for, before it has an id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRun {
    pub agent_id: AgentId,
    pub trigger: Trigger,
    pub actor: RunActor,
    /// The share level of the rule when a share level run was asked.
    pub level: Option<ShareLevel>,
    pub session_run: Option<String>,
    /// Rounded down to a whole percent.
    pub share_before: Option<u8>,
    pub asked_at: Timestamp,
}
