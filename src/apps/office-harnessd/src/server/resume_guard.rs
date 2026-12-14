// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use kernel::AgentId;

/// The agents that a bulk resume still checks, so their waiting entries stay
/// kept while the CLI may refuse the continue and the office starts a new
/// session (0063/D4). Each agent holds one token per resume that guards it, so
/// a second resume that fails at once never ends the guard of the first.
#[derive(Clone, Default)]
pub struct ResumeGuard {
    tokens: Arc<Mutex<HashMap<AgentId, usize>>>,
}

impl ResumeGuard {
    /// Takes one token for the agent. The agent stays guarded until the
    /// returned value, and every other token of the agent, is dropped.
    #[must_use]
    pub fn add(&self, agent_id: AgentId) -> GuardedResume {
        *self.locked().entry(agent_id).or_insert(0) += 1;
        GuardedResume {
            guard: self.clone(),
            agent_id,
        }
    }

    #[must_use]
    pub fn contains(&self, agent_id: AgentId) -> bool {
        self.locked().contains_key(&agent_id)
    }

    fn give_back(&self, agent_id: AgentId) {
        let mut tokens = self.locked();
        let Some(count) = tokens.get_mut(&agent_id) else {
            return;
        };
        *count -= 1;
        if *count == 0 {
            tokens.remove(&agent_id);
        }
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, usize>> {
        self.tokens.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One token of an agent in the resume guard; it gives the token back when it
/// drops, however the resume ends.
pub struct GuardedResume {
    guard: ResumeGuard,
    agent_id: AgentId,
}

impl Drop for GuardedResume {
    fn drop(&mut self) {
        self.guard.give_back(self.agent_id);
    }
}

#[cfg(test)]
#[path = "resume_guard.tests.rs"]
mod tests;
