// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::AgentId;

use super::place_change_ports::TempAgents;
use super::subtree_ports::SubtreeActionError;

/// What the archive needs from the agent module (0044 D5): the name of an
/// agent that may have no place in the tree, and the stop of one agent.
pub trait ArchiveAgents: Send + Sync {
    /// The agent's name, or `None` when the agent is gone.
    ///
    /// # Errors
    /// The agent module's failure when the agent cannot be read.
    fn name_of(&self, agent_id: AgentId) -> Result<Option<String>, String>;

    /// Stops the agent when it runs or sleeps, with the grace of a normal
    /// stop, and wakes none. An agent that does not run changes nothing. A
    /// temp stopped here ends as the stop of an ancestor ends it (0020/FR-005).
    ///
    /// # Errors
    /// The agent module's failure when the agent cannot be stopped.
    fn stop_if_active(&self, agent_id: AgentId) -> Result<(), SubtreeActionError>;
}

/// Keeps each archive and restore in the action record of the agent, with the
/// person as actor (0044 D12). The host owns a failed record write: the change
/// itself is already stored.
pub trait ArchiveJournal: Send + Sync {
    /// One agent of an archive set; `detail` names the set, the team, and the
    /// hold the agent kept.
    fn archived(&self, agent_id: AgentId, detail: &str);

    /// One agent that a restore made active; `detail` names its place.
    fn restored(&self, agent_id: AgentId, detail: &str);
}

/// The ports the archive and the restore read and write besides the stores.
pub struct ArchivePorts {
    pub agents: Arc<dyn ArchiveAgents>,
    pub temps: Arc<dyn TempAgents>,
    pub journal: Arc<dyn ArchiveJournal>,
}
