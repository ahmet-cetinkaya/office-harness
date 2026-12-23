// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::Arc;

use kernel::{AgentId, ProjectId};

/// The temporary agents of the office (0020). A temp keeps its parent on a
/// change of place, so the place rules must know which rows are temps.
pub trait TempAgents: Send + Sync {
    /// # Errors
    /// The store's own failure when the agents cannot be read.
    fn temp_ids(&self) -> Result<HashSet<AgentId>, String>;
}

/// Whether a project exists, which the agent module knows: a team cannot
/// move to a project that is gone (0040 contract).
pub trait KnownProjects: Send + Sync {
    /// # Errors
    /// The store's own failure when the projects cannot be read.
    fn exists(&self, project_id: ProjectId) -> Result<bool, String>;
}

/// Keeps each change of place in the action record, with the person as
/// actor (0040 D7). The host owns a failed record write: the change itself
/// is already stored.
pub trait PlaceChangeJournal: Send + Sync {
    /// One agent's team, role, or parent changed; `detail` names the old
    /// and the new place and any hold the agent kept.
    fn agent_moved(&self, agent_id: AgentId, detail: &str);

    /// A team moved to another project; the entry goes to `agent_id`: its
    /// lead, or each member of a team without one.
    fn team_moved(
        &self,
        agent_id: AgentId,
        team_name: &str,
        from: Option<ProjectId>,
        to: Option<ProjectId>,
    );
}

/// The ports a change of place reads and writes besides the stores.
pub struct PlaceChangePorts {
    pub temps: Arc<dyn TempAgents>,
    pub projects: Arc<dyn KnownProjects>,
    pub journal: Arc<dyn PlaceChangeJournal>,
}
