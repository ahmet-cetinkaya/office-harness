// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::Session;
use agent_domain::value_objects::{ExitResult, SessionId, TaskSessionId};
use kernel::{AgentId, Timestamp};

use crate::common::errors::PortError;

/// The stored sessions. Deleting an agent deletes its sessions.
pub trait SessionStore: Send + Sync {
    /// # Errors
    /// `Storage`.
    fn insert(&self, session: &Session) -> Result<(), PortError>;

    /// # Errors
    /// `Storage`.
    fn find(&self, id: SessionId) -> Result<Option<Session>, PortError>;

    /// The agent's sessions, newest first.
    ///
    /// # Errors
    /// `Storage`.
    fn list_for_agent(&self, agent_id: AgentId) -> Result<Vec<Session>, PortError>;

    /// # Errors
    /// `Storage`.
    fn latest_for_agent(&self, agent_id: AgentId) -> Result<Option<Session>, PortError>;

    /// The sessions that have not ended.
    ///
    /// # Errors
    /// `Storage`.
    fn running(&self) -> Result<Vec<Session>, PortError>;

    /// The first stored session of the chain of continues that ends at `id`
    /// (0055 D2). A chain whose earlier row is gone starts at the earliest
    /// row that is still stored.
    ///
    /// # Errors
    /// `NotFound` when `id` does not exist, `Storage`.
    fn root_of(&self, id: SessionId) -> Result<SessionId, PortError> {
        let mut session = self.find(id)?.ok_or_else(|| PortError::NotFound {
            what: format!("session {id}"),
        })?;
        while let Some(earlier_id) = session.continued_from {
            let Some(earlier) = self.find(earlier_id)? else {
                break;
            };
            session = earlier;
        }
        Ok(session.id)
    }

    /// # Errors
    /// `NotFound` when the session does not exist.
    fn set_cli_session_id(&self, id: SessionId, cli_session_id: &str) -> Result<(), PortError>;

    /// Whether any stored session of any agent has this CLI session id.
    ///
    /// # Errors
    /// `Storage`.
    fn cli_session_id_exists(&self, cli_session_id: &str) -> Result<bool, PortError>;

    /// Makes a run that had no input the run of a task session (0052 D5).
    ///
    /// # Errors
    /// `NotFound` when the session does not exist.
    fn set_task_session_id(
        &self,
        id: SessionId,
        task_session_id: TaskSessionId,
    ) -> Result<(), PortError>;

    /// Ends the agent's running session. Returns false when it has none, so
    /// a second call for the same end changes nothing.
    ///
    /// # Errors
    /// `Storage`.
    fn end_running(
        &self,
        agent_id: AgentId,
        result: &ExitResult,
        at: Timestamp,
    ) -> Result<bool, PortError>;
}
