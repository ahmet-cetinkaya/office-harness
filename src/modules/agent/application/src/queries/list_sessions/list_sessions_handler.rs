// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use agent_domain::entities::{Agent, Session};
use kernel::AgentId;

use crate::common::continuation::{SessionOrigin, adapter_of, continuation_of};
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{
    AgentStore, CliAdapter, CliAdapters, ProjectStore, SessionNameStore, SessionStore, TaskStore,
};
use crate::common::lookup::{require_agent, running_session_folder};
use crate::common::models::{SessionLine, SessionView};
use crate::queries::list_sessions::task_session_line;

/// The lines of an agent's session list, newest first, each with
/// `can_continue` and the reason when it is false (`session.list`, FR-025).
/// A task session is one line, built from its latest run (0052 D14).
#[derive(Clone)]
pub struct ListSessionsHandler {
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    sessions: Arc<dyn SessionStore>,
    adapters: Arc<dyn CliAdapters>,
    tasks: Arc<dyn TaskStore>,
    names: Arc<dyn SessionNameStore>,
}

impl ListSessionsHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
        sessions: Arc<dyn SessionStore>,
        adapters: Arc<dyn CliAdapters>,
        tasks: Arc<dyn TaskStore>,
        names: Arc<dyn SessionNameStore>,
    ) -> Self {
        Self {
            agents,
            projects,
            sessions,
            adapters,
            tasks,
            names,
        }
    }

    /// # Errors
    /// `NotFound` for an unknown agent or a run that points to a missing task
    /// session, or `Storage`.
    pub fn handle(&self, agent_id: AgentId) -> Result<Vec<SessionLine>, ApplicationError> {
        let agent = require_agent(&*self.agents, agent_id)?;
        let adapter = adapter_of(&*self.adapters, &agent.command)?;
        let origin = SessionOrigin::current(&*self.projects, &agent)?;
        let mut names = self.names.names_of_agent(agent_id)?;
        let mut listed_task_sessions = HashSet::new();
        let mut lines = Vec::new();
        for session in self.sessions.list_for_agent(agent_id)? {
            // The runs come newest first, so the first run of a task session
            // is its latest; the older runs of it add no line. A run that
            // never started holds nothing of its task session (FR-006), so it
            // is a line of its own and the task session's line comes from
            // the run that started, as the reopen picks it.
            let task = match session.task_session_id {
                Some(_) if !session.has_started() => None,
                Some(id) if !listed_task_sessions.insert(id) => continue,
                Some(id) => Some(task_session_line(&*self.tasks, id)?),
                None => None,
            };
            // The name of a task session is on its own line, not on a run of
            // it that never started.
            let holds_name = task.is_some() || session.task_session_id.is_none();
            let name = names
                .remove(&session.id)
                .filter(|_| holds_name)
                .unwrap_or_default();
            lines.push(SessionLine {
                view: view_of(session, &*adapter, &origin),
                task,
                name,
            });
        }
        Ok(lines)
    }

    /// The folder of the session that `agent` runs now, for an agent that
    /// starts in the folder of its project (0097/FR-002).
    ///
    /// # Errors
    /// `Storage`.
    pub fn running_folder(&self, agent: &Agent) -> Result<Option<PathBuf>, ApplicationError> {
        Ok(running_session_folder(&*self.sessions, agent)?)
    }
}

fn view_of(session: Session, adapter: &dyn CliAdapter, origin: &SessionOrigin) -> SessionView {
    SessionView {
        cannot_continue_reason: continuation_of(&session, adapter, origin).err(),
        session,
    }
}

#[cfg(test)]
#[path = "list_sessions_handler.tests.rs"]
mod tests;
