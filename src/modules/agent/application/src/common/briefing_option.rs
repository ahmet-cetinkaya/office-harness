// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

#[derive(Default)]
struct BriefingOptionState {
    /// The latest session of each agent that got its briefing as the start
    /// instructions of `codex`.
    given: HashMap<AgentId, SessionId>,
    refused: HashSet<AgentId>,
}

/// Which agents run a CLI that refused the briefing on its command line
/// (0068, Deviation 6). Their starts type the briefing until the server
/// restarts, so a CLI that takes the option again is noticed then. Clones
/// share one record.
#[derive(Clone, Default)]
pub struct BriefingOption {
    state: Arc<Mutex<BriefingOptionState>>,
}

impl BriefingOption {
    pub(crate) fn record_given(&self, agent_id: AgentId, session: SessionId) {
        self.state().given.insert(agent_id, session);
    }

    #[must_use]
    pub fn was_given(&self, agent_id: AgentId, session: SessionId) -> bool {
        self.state().given.get(&agent_id) == Some(&session)
    }

    pub fn mark_refused(&self, agent_id: AgentId) {
        self.state().refused.insert(agent_id);
    }

    #[must_use]
    pub fn is_refused(&self, agent_id: AgentId) -> bool {
        self.state().refused.contains(&agent_id)
    }

    /// Drops the records of the agents that `exists` no longer knows.
    pub fn forget_deleted_agents(&self, exists: impl Fn(AgentId) -> bool) {
        let mut state = self.state();
        state.given.retain(|agent_id, _| exists(*agent_id));
        state.refused.retain(|agent_id| exists(*agent_id));
    }

    fn state(&self) -> MutexGuard<'_, BriefingOptionState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "briefing_option.tests.rs"]
mod tests;
