// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kernel::AgentId;

/// The agents of an archive that has not ended (0044 D5). The agent
/// connection and the paths that start, wake, continue, or direct an agent
/// read it, so no agent-made action reaches the set between the confirm and
/// the write. Clones share one list.
#[derive(Clone, Default)]
pub struct ArchivingList {
    agents: Arc<Mutex<HashSet<AgentId>>>,
}

impl ArchivingList {
    fn locked(&self) -> MutexGuard<'_, HashSet<AgentId>> {
        self.agents.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// True while an archive that names the agent runs.
    #[must_use]
    pub fn contains(&self, agent_id: AgentId) -> bool {
        self.locked().contains(&agent_id)
    }

    /// Puts the agents on the list until the guard drops, which every path
    /// out of the archive does, so no agent stays on it.
    pub fn begin(&self, agent_ids: &[AgentId]) -> ArchivingGuard {
        self.locked().extend(agent_ids.iter().copied());
        ArchivingGuard {
            list: self.clone(),
            agent_ids: agent_ids.to_vec(),
        }
    }
}

/// Takes its agents off the list when it drops.
#[must_use]
pub struct ArchivingGuard {
    list: ArchivingList,
    agent_ids: Vec<AgentId>,
}

impl Drop for ArchivingGuard {
    fn drop(&mut self) {
        let mut agents = self.list.locked();
        for agent_id in &self.agent_ids {
            agents.remove(agent_id);
        }
    }
}
