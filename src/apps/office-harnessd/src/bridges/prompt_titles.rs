// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_domain::value_objects::SessionId;
use kernel::{Actor, AgentId};

/// How often the office answers a prompt report with one name before it keeps
/// the name in the office only (0102 D5b).
const MAX_ANSWERS: u8 = 2;

/// A name that the CLI gets with the answer to its next prompt report. It holds
/// the run and never the name, so a changed or cleared name counts at once.
struct WaitingTitle {
    run_id: SessionId,
    actor: Actor,
    answers: u8,
}

/// One answer that carried a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleAnswer {
    /// Who renamed the session.
    pub actor: Actor,
    pub is_last: bool,
}

/// The renamed sessions whose CLI gets the name with an answer, one for each
/// agent. Clones share one record.
#[derive(Clone, Default)]
pub struct PromptTitles {
    waiting: Arc<Mutex<HashMap<AgentId, WaitingTitle>>>,
}

impl PromptTitles {
    pub fn wait(&self, agent_id: AgentId, run_id: SessionId, actor: Actor) {
        let waiting = WaitingTitle {
            run_id,
            actor,
            answers: 0,
        };
        self.waiting().insert(agent_id, waiting);
    }

    pub fn forget(&self, agent_id: AgentId) {
        self.waiting().remove(&agent_id);
    }

    /// The CLI shows the name of `run_id`, so it waits no more.
    pub fn shown(&self, agent_id: AgentId, run_id: SessionId) {
        let mut titles = self.waiting();
        if titles
            .get(&agent_id)
            .is_some_and(|waiting| waiting.run_id == run_id)
        {
            titles.remove(&agent_id);
        }
    }

    /// The run whose name the report of `session` may carry back.
    #[must_use]
    pub fn run_of(&self, agent_id: AgentId, session: &str) -> Option<SessionId> {
        self.waiting()
            .get(&agent_id)
            .map(|waiting| waiting.run_id)
            .filter(|run_id| run_id.to_string() == session)
    }

    /// Counts one answer for `run_id`; the last one ends the wait.
    #[must_use]
    pub fn answered(&self, agent_id: AgentId, run_id: SessionId) -> Option<TitleAnswer> {
        let mut titles = self.waiting();
        let waiting = titles
            .get_mut(&agent_id)
            .filter(|waiting| waiting.run_id == run_id)?;
        waiting.answers += 1;
        let answer = TitleAnswer {
            actor: waiting.actor,
            is_last: waiting.answers >= MAX_ANSWERS,
        };
        if answer.is_last {
            titles.remove(&agent_id);
        }
        Some(answer)
    }

    fn waiting(&self) -> MutexGuard<'_, HashMap<AgentId, WaitingTitle>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "prompt_titles.tests.rs"]
mod tests;
