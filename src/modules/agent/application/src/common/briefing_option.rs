// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

use crate::common::models::GivenBriefing;

/// A start that passed the briefing as start instructions.
struct PassedSetting {
    session: SessionId,
    /// How the CLI names the settings that it was passed.
    names: &'static [&'static str],
}

/// A briefing that a start passed as start instructions, and that the CLI may
/// still refuse (0106/FR-003): neither the row nor the record says yet that it
/// was given.
#[derive(Debug, Clone)]
pub(crate) struct PendingGift {
    pub given: GivenBriefing,
    pub detail: String,
    pub passed_at: Instant,
}

#[derive(Default)]
struct BriefingOptionState {
    /// The latest start of each agent that passed the briefing as start
    /// instructions.
    passed: HashMap<AgentId, PassedSetting>,
    pending: HashMap<AgentId, PendingGift>,
    refused: HashSet<AgentId>,
}

/// Which agents run a CLI that refused the briefing on its command line
/// (0068, Deviation 6), and the briefings that a CLI may still refuse. The
/// starts of a refusing CLI type the briefing until the server restarts, so a
/// CLI that takes the option again is noticed then. Clones share one record.
#[derive(Clone, Default)]
pub struct BriefingOption {
    state: Arc<Mutex<BriefingOptionState>>,
}

impl BriefingOption {
    pub(crate) fn record_passed(
        &self,
        agent_id: AgentId,
        session: SessionId,
        names: &'static [&'static str],
    ) {
        self.state()
            .passed
            .insert(agent_id, PassedSetting { session, names });
    }

    /// How the CLI names the settings that carried the briefing into
    /// `session`; `None` when that start passed none.
    #[must_use]
    pub fn setting_names_of(
        &self,
        agent_id: AgentId,
        session: SessionId,
    ) -> Option<&'static [&'static str]> {
        self.state()
            .passed
            .get(&agent_id)
            .filter(|passed| passed.session == session)
            .map(|passed| passed.names)
    }

    /// The agent's CLI refused the setting, so its briefing was not given.
    pub fn mark_refused(&self, agent_id: AgentId) {
        let mut state = self.state();
        state.pending.remove(&agent_id);
        state.refused.insert(agent_id);
    }

    #[must_use]
    pub fn is_refused(&self, agent_id: AgentId) -> bool {
        self.state().refused.contains(&agent_id)
    }

    /// The briefing that the agent has unless its CLI still refuses it.
    #[must_use]
    pub fn pending_briefing(&self, agent_id: AgentId) -> Option<GivenBriefing> {
        self.pending(agent_id).map(|gift| gift.given)
    }

    pub(crate) fn hold(&self, gift: PendingGift) {
        self.state().pending.insert(gift.given.agent_id, gift);
    }

    pub(crate) fn pending(&self, agent_id: AgentId) -> Option<PendingGift> {
        self.state().pending.get(&agent_id).cloned()
    }

    /// The briefing of the last start no longer waits: it is written, or its
    /// run is started again and gives it anew.
    pub fn forget_pending(&self, agent_id: AgentId) {
        self.state().pending.remove(&agent_id);
    }

    /// The agents whose briefing was passed at least `age` ago.
    pub(crate) fn pending_since(&self, age: Duration) -> Vec<AgentId> {
        self.state()
            .pending
            .iter()
            .filter(|(_, gift)| gift.passed_at.elapsed() >= age)
            .map(|(agent_id, _)| *agent_id)
            .collect()
    }

    /// Drops the records of the agents that `exists` no longer knows.
    pub fn forget_deleted_agents(&self, exists: impl Fn(AgentId) -> bool) {
        let mut state = self.state();
        state.passed.retain(|agent_id, _| exists(*agent_id));
        state.pending.retain(|agent_id, _| exists(*agent_id));
        state.refused.retain(|agent_id| exists(*agent_id));
    }

    fn state(&self) -> MutexGuard<'_, BriefingOptionState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "briefing_option.tests.rs"]
mod tests;
