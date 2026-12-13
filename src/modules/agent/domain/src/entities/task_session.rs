// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};

use crate::value_objects::TaskSessionId;

/// The CLI session that the office opened for one task on one agent
/// (0052/FR-004). An agent has at most one that can be reopened for each
/// task; earlier ones stay listed as "cannot be reopened".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSession {
    pub id: TaskSessionId,
    pub agent_id: AgentId,
    /// The task's id as the store keeps it, never the sender's spelling.
    pub task_id: String,
    pub session_name: String,
    /// True while the CLI's own session list shows the session name.
    pub name_in_cli: bool,
    /// `None` for a CLI that gives no id the office can reopen it by.
    pub cli_session_id: Option<String>,
    pub can_reopen: bool,
    pub started_at: Timestamp,
    pub last_used_at: Timestamp,
    /// The text of the last task directive submitted into the session.
    pub last_text: Option<String>,
    /// When the task text was first submitted; `None` until then.
    pub submitted_at: Option<Timestamp>,
}
