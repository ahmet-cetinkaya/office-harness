// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Session;
use kernel::AgentId;

use crate::common::errors::ApplicationError;
use crate::common::interfaces::{SessionStore, TaskStore};
use crate::common::models::TaskSessionLine;
use crate::queries::list_sessions::task_session_line;

/// The task session that an agent is in now: the one its latest started run holds,
/// for the `task_id` and `task_name` of the agent wire (0052 D14).
#[derive(Clone)]
pub struct CurrentTaskHandler {
    sessions: Arc<dyn SessionStore>,
    tasks: Arc<dyn TaskStore>,
}

impl CurrentTaskHandler {
    #[must_use]
    pub fn new(sessions: Arc<dyn SessionStore>, tasks: Arc<dyn TaskStore>) -> Self {
        Self { sessions, tasks }
    }

    /// `None` when the agent has no started run, or its latest started run
    /// holds no task session. A run whose CLI never started (a spawn error)
    /// is not the agent's current task.
    ///
    /// # Errors
    /// `NotFound` for a run that points to a missing task session, or
    /// `Storage`.
    pub fn handle(&self, agent_id: AgentId) -> Result<Option<TaskSessionLine>, ApplicationError> {
        let Some(task_session_id) = self
            .sessions
            .list_for_agent(agent_id)?
            .into_iter()
            .find(Session::has_started)
            .and_then(|session| session.task_session_id)
        else {
            return Ok(None);
        };
        task_session_line(&*self.tasks, task_session_id).map(Some)
    }
}

#[cfg(test)]
#[path = "current_task_handler.tests.rs"]
mod tests;
