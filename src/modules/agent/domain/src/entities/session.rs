// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use kernel::{AgentId, Timestamp};

use crate::value_objects::{ExitResult, OfficeAdditions, SessionId, TaskSessionId};

/// One run of an agent's CLI, from start to end (FR-024).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: SessionId,
    pub agent_id: AgentId,
    /// The CLI's own session id. Empty for a generic command, and for a CLI
    /// whose id could not be matched to this session without a guess.
    pub cli_session_id: Option<String>,
    /// Set only when the user explicitly continued a session (FR-025).
    pub continued_from: Option<SessionId>,
    /// The office additions used at start (FR-023, SC-009).
    pub additions_snapshot: OfficeAdditions,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub exit_result: Option<ExitResult>,
    /// The program (lower-cased file stem of the command's first word) that
    /// the session started under. `None` for a session from before 0037.
    pub program: Option<String>,
    /// The effective folder that the session started in. `None` as `program`.
    pub folder: Option<PathBuf>,
    /// The task session this run holds (0052/FR-004); `None` for a run that
    /// holds none. Every run of a task session points to it, so the agent's
    /// current task session is the one of its latest run.
    pub task_session_id: Option<TaskSessionId>,
}

impl Session {
    /// A session that just started.
    #[must_use]
    pub fn begin(
        id: SessionId,
        agent_id: AgentId,
        cli_session_id: Option<String>,
        continued_from: Option<SessionId>,
        additions_snapshot: OfficeAdditions,
        started_at: Timestamp,
    ) -> Self {
        Self {
            id,
            agent_id,
            cli_session_id,
            continued_from,
            additions_snapshot,
            started_at,
            ended_at: None,
            exit_result: None,
            program: None,
            folder: None,
            task_session_id: None,
        }
    }

    /// The same session, marked with the program and folder it started under.
    #[must_use]
    pub fn with_origin(mut self, program: Option<String>, folder: Option<PathBuf>) -> Self {
        self.program = program;
        self.folder = folder;
        self
    }

    /// The same session, holding the task session.
    #[must_use]
    pub fn holding_task_session(mut self, task_session_id: TaskSessionId) -> Self {
        self.task_session_id = Some(task_session_id);
        self
    }

    pub fn end(&mut self, result: ExitResult, at: Timestamp) {
        self.exit_result = Some(result);
        self.ended_at = Some(at);
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        self.ended_at.is_none()
    }

    /// False for a run whose CLI never started: it holds no conversation,
    /// so it can be neither continued nor shown as a task session's run.
    #[must_use]
    pub fn has_started(&self) -> bool {
        !matches!(self.exit_result, Some(ExitResult::SpawnError(_)))
    }
}

/// The stored office additions of one agent, and when they last changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdditionsRecord {
    pub additions: OfficeAdditions,
    pub updated_at: Timestamp,
}

#[cfg(test)]
#[path = "session.tests.rs"]
mod tests;
