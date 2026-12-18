// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::{Agent, Session, TaskSession};
use agent_domain::value_objects::{SessionId, TaskSource, TaskText};
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::continuation::{adapter_of, continuation_of, unchecked_session_note};
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{
    AgentStore, CliAdapter, CliAdapters, Presence, SessionStore, TaskStore,
};
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;
use crate::common::session_ender::SessionEnder;
use crate::common::session_launcher::{
    LaunchKind, PreparedStart, SessionLauncher, StartOutcome, cannot_continue,
};

/// Starts the CLI so that it continues a previous session
/// (`session.continue`, FR-025). The new session records which one it
/// continued. A running session of the agent ends first. A run that holds a
/// task session is checked in the CLI first, and after the continue the
/// agent's task text is the task session's last text (0052 D10, US2). A CLI
/// that checks its stored sessions (`pi`) is asked first for any session
/// (0053 D5).
#[derive(Clone)]
pub struct ContinueSessionHandler {
    agents: Arc<dyn AgentStore>,
    sessions: Arc<dyn SessionStore>,
    adapters: Arc<dyn CliAdapters>,
    tasks: Arc<dyn TaskStore>,
    ender: SessionEnder,
    launcher: SessionLauncher,
    journal: ActionJournal,
}

impl ContinueSessionHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        sessions: Arc<dyn SessionStore>,
        adapters: Arc<dyn CliAdapters>,
        tasks: Arc<dyn TaskStore>,
        ender: SessionEnder,
        launcher: SessionLauncher,
        journal: ActionJournal,
    ) -> Self {
        Self {
            agents,
            sessions,
            adapters,
            tasks,
            ender,
            launcher,
            journal,
        }
    }

    /// The agent that owns `session_id`, or `None` for an unknown session.
    ///
    /// # Errors
    /// The storage failure.
    pub fn agent_of(&self, session_id: SessionId) -> Result<Option<AgentId>, ApplicationError> {
        Ok(self
            .sessions
            .find(session_id)?
            .map(|session| session.agent_id))
    }

    /// # Errors
    /// `NotFound` for an unknown session, `Archived` for an archived agent,
    /// `Refused` with the reason when the
    /// session cannot be continued, and the errors of a start.
    pub fn handle(&self, session_id: SessionId) -> Result<StartOutcome, ApplicationError> {
        let session = self.sessions.find(session_id)?.ok_or_else(|| {
            ApplicationError::NotFound(format!("session {session_id} was not found"))
        })?;
        let agent = require_agent(&*self.agents, session.agent_id)?;
        let agent_id = agent.id;
        let outcome = refuse_archived(&agent).and_then(|()| self.begin(agent, &session));
        self.journal
            .record_start(agent_id, AgentAction::Continue, &outcome, None)?;
        outcome
    }

    fn begin(&self, mut agent: Agent, session: &Session) -> Result<StartOutcome, ApplicationError> {
        let adapter = adapter_of(&*self.adapters, &agent.command)?;
        // Checked, like the launch, before the running session ends, so a
        // refusal loses nothing.
        let origin = self.launcher.origin_of(&agent)?;
        let cli_session_id =
            continuation_of(session, &*adapter, &origin).map_err(ApplicationError::Refused)?;
        let kind = LaunchKind::Continue {
            from: session,
            cli_session_id,
        };
        let prepared = self.launcher.prepare_replacing(&agent, &kind)?;
        if let Some(reason) = prepared.cannot_continue_reason() {
            return Err(cannot_continue(reason));
        }
        let mut task_session = self.task_session_of(session)?;
        let prepared = self.gate_on_presence(
            &agent,
            &*adapter,
            prepared,
            cli_session_id,
            task_session.as_mut(),
        )?;
        if agent.status.is_running() {
            self.ender.stop_for_restart(&mut agent)?;
        }
        let mut outcome = self.launcher.start(&mut agent, &kind, prepared)?;
        if let (Some(task_session), None) = (task_session, &outcome.failure) {
            self.adopt_task_text(&mut outcome, &task_session)?;
        }
        Ok(outcome)
    }

    fn task_session_of(&self, session: &Session) -> Result<Option<TaskSession>, ApplicationError> {
        let Some(task_session_id) = session.task_session_id else {
            return Ok(None);
        };
        Ok(self.tasks.find_task_session(task_session_id)?)
    }

    /// The CLI must still have the session when it is a task session (0052
    /// D10) or when the CLI checks its sessions (0053 D5). A missing session
    /// starts no run; a task session is listed as "cannot be reopened", and
    /// the person's record says why. A session that the check could not
    /// judge goes on with a note, unless it is a task session.
    fn gate_on_presence(
        &self,
        agent: &Agent,
        adapter: &dyn CliAdapter,
        prepared: PreparedStart,
        cli_session_id: &str,
        task_session: Option<&mut TaskSession>,
    ) -> Result<PreparedStart, ApplicationError> {
        if task_session.is_none() && !adapter.checks_presence_before_continue() {
            return Ok(prepared);
        }
        let presence = self
            .launcher
            .presence_of(agent, &prepared, cli_session_id)?;
        if let Some(task_session) = task_session {
            self.require_in_cli(agent, &presence, task_session)?;
            return Ok(prepared);
        }
        match presence {
            Presence::Present => Ok(prepared),
            Presence::Missing(reason) => Err(cannot_continue(&reason)),
            Presence::Unchecked(reason) => {
                Ok(prepared.with_note(unchecked_session_note(&agent.command, &reason)))
            }
        }
    }

    fn require_in_cli(
        &self,
        agent: &Agent,
        presence: &Presence,
        task_session: &mut TaskSession,
    ) -> Result<(), ApplicationError> {
        let Some(reason) = presence.reason_to_refuse() else {
            return Ok(());
        };
        *task_session = self
            .tasks
            .change_task_session(task_session.id, &mut |row| row.can_reopen = false)?;
        let detail = format!(
            "task {}: session \"{}\" cannot be reopened",
            task_session.task_id, task_session.session_name
        );
        self.journal.record_detailed(
            agent.id,
            AgentAction::TaskSessionReopened,
            Some(reason),
            Some(&detail),
        )?;
        Err(ApplicationError::Refused(format!(
            "The task session \"{}\" cannot be reopened: {reason}",
            task_session.session_name
        )))
    }

    /// The reopened task session's last text becomes the agent's task text
    /// (0011/PB-2 as modified by 0052).
    fn adopt_task_text(
        &self,
        outcome: &mut StartOutcome,
        task_session: &TaskSession,
    ) -> Result<(), ApplicationError> {
        if let Some(last_text) = &task_session.last_text {
            let task =
                TaskText::from_input(last_text, outcome.session.started_at, TaskSource::Directive)?;
            self.agents.update_task(outcome.agent.id, task.as_ref())?;
            outcome.agent.task = task;
        }
        let detail = format!(
            "task {}: session \"{}\" reopened",
            task_session.task_id, task_session.session_name
        );
        self.journal.record_detailed(
            outcome.agent.id,
            AgentAction::TaskSessionReopened,
            None,
            Some(&detail),
        )
    }
}

#[cfg(test)]
#[path = "continue_session_handler.tests.rs"]
mod tests;
