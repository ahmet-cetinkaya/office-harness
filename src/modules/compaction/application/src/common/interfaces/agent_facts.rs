// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Instant;

use kernel::AgentId;

use crate::common::models::AgentStatus;

/// What the office knows about an agent and its session.
pub trait AgentFacts: Send + Sync {
    fn is_running(&self, agent: &AgentId) -> bool;

    fn is_asleep(&self, agent: &AgentId) -> bool;

    fn status(&self, agent: &AgentId) -> Option<AgentStatus>;

    /// The text that makes the CLI of the agent compact, or `None` when the
    /// CLI has none.
    fn compaction_command(&self, agent: &AgentId) -> Option<&'static str>;

    /// Whether the session is exact now and its CLI sends compaction reports.
    fn sends_compaction_reports(&self, agent: &AgentId) -> bool;

    fn last_prompted_wait(&self, agent: &AgentId) -> Option<Instant>;

    /// Whether text of the office or the person waits unsent in the terminal.
    fn holds_office_text(&self, agent: &AgentId) -> bool;

    /// The run id of the current session of the agent.
    fn session_run(&self, agent: &AgentId) -> Option<String>;

    fn name(&self, agent: &AgentId) -> Option<String>;
}
