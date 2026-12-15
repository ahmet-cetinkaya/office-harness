// SPDX-License-Identifier: AGPL-3.0-or-later

//! The conversation each agent is in (0055 D2), learned from its starts. An
//! answer belongs to one conversation, so a change of it withdraws the answer.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{SessionKeys, SessionStore};
use agent_application::common::session_key::session_key_of;
use hierarchy_application::common::ports::AnswerSessions;
use kernel::AgentId;

/// The agent's conversation `from` ended: `to` replaced it, or nothing did yet
/// because a new session is starting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionChanged {
    pub agent_id: AgentId,
    pub from: String,
    pub to: Option<String>,
}

pub type SessionChangeListener = Arc<dyn Fn(&SessionChanged) + Send + Sync>;

/// Each agent's current conversation key. The map lock is a leaf: it is held
/// only for one read or write, and listeners run after it is released, so a
/// listener may take any other lock (0055 D10).
#[derive(Default)]
pub struct CurrentSessions {
    keys: Mutex<HashMap<AgentId, String>>,
    listeners: Mutex<Vec<SessionChangeListener>>,
}

impl CurrentSessions {
    /// The key of each agent's latest session, read when the server starts,
    /// so the keys are known before the kept entries come back (0055 D8).
    ///
    /// # Errors
    /// The errors of the store.
    pub fn read_from(
        agent_ids: impl IntoIterator<Item = AgentId>,
        sessions: &dyn SessionStore,
    ) -> Result<Self, PortError> {
        let mut keys = HashMap::new();
        for agent_id in agent_ids {
            if let Some(latest) = sessions.latest_for_agent(agent_id)? {
                keys.insert(agent_id, session_key_of(&latest, sessions)?);
            }
        }
        Ok(Self {
            keys: Mutex::new(keys),
            listeners: Mutex::default(),
        })
    }

    #[must_use]
    pub fn key_of(&self, agent_id: AgentId) -> Option<String> {
        self.keys().get(&agent_id).cloned()
    }

    pub fn on_change(&self, listener: SessionChangeListener) {
        locked(&self.listeners).push(listener);
    }

    /// Only an end of a known conversation is a change: the first key of an
    /// agent, or a key stored after a clear, starts one and tells nobody.
    fn replace(&self, agent_id: AgentId, key: Option<String>) {
        let earlier = {
            let mut keys = self.keys();
            match &key {
                Some(key) => keys.insert(agent_id, key.clone()),
                None => keys.remove(&agent_id),
            }
        };
        let Some(from) = earlier else {
            return;
        };
        if key.as_ref() == Some(&from) {
            return;
        }
        let change = SessionChanged {
            agent_id,
            from,
            to: key,
        };
        let listeners = locked(&self.listeners).clone();
        for listener in listeners {
            listener(&change);
        }
    }

    fn keys(&self) -> MutexGuard<'_, HashMap<AgentId, String>> {
        locked(&self.keys)
    }
}

impl SessionKeys for CurrentSessions {
    fn starting(&self, agent_id: AgentId, continues: bool) {
        if !continues {
            self.replace(agent_id, None);
        }
    }

    fn stored(&self, agent_id: AgentId, key: String) {
        self.replace(agent_id, Some(key));
    }
}

impl AnswerSessions for CurrentSessions {
    fn current_key(&self, agent_id: AgentId) -> Option<String> {
        self.key_of(agent_id)
    }
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[path = "current_sessions.tests.rs"]
mod tests;
