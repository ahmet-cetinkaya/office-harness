// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::{Agent, Session};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ExitResult, SessionId};
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::continuation::{
    adapter_of, continuation_of, replaced_session_note, unchecked_session_note,
};
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, CliAdapters, Presence, SessionStore};
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;
use crate::common::session_launcher::{LaunchKind, PreparedStart, SessionLauncher, StartOutcome};

const NO_EARLIER_SESSION: &str = "the agent has no earlier session";
const NEW_SESSION_PREFIX: &str = "new session: ";
const MILLIS_PER_SECOND: i64 = 1000;

/// What `agent.resume` started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumeOutcome {
    pub start: StartOutcome,
    /// True when the last session was continued, false for a new session.
    pub continued: bool,
    /// Why a new session started instead of a continue.
    pub reason: Option<String>,
}

/// Why a continue gives way to a new session: `reason` is why, and `note`
/// goes to the new session that takes its place.
struct Replacement {
    reason: String,
    note: Option<String>,
}

/// What a continue of the last session came to.
enum Continued {
    Started(Box<StartOutcome>),
    Replaced(Replacement),
}

/// What the checks before a continue decided.
enum Gated {
    Go(PreparedStart),
    Replaced(Replacement),
}

/// Which request a continue or new session answers. It only picks the action
/// of the record: a resume records `continue` or `start`, a wake records `wake`.
#[derive(Clone, Copy)]
enum Flow {
    Resume,
    Wake,
}

impl Flow {
    fn action_of(self, continued: bool) -> AgentAction {
        match (self, continued) {
            (Self::Wake, _) => AgentAction::Wake,
            (Self::Resume, true) => AgentAction::Continue,
            (Self::Resume, false) => AgentAction::Start,
        }
    }
}

/// Resumes an interrupted agent (`agent.resume`, spec 0013): it continues the
/// last session when the CLI can, and otherwise starts a new one. The check
/// and the start are one step, so the host runs it under the status order and
/// no start can come between them.
#[derive(Clone)]
pub struct ResumeAgentHandler {
    agents: Arc<dyn AgentStore>,
    sessions: Arc<dyn SessionStore>,
    adapters: Arc<dyn CliAdapters>,
    launcher: SessionLauncher,
    journal: ActionJournal,
}

impl ResumeAgentHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        sessions: Arc<dyn SessionStore>,
        adapters: Arc<dyn CliAdapters>,
        launcher: SessionLauncher,
        journal: ActionJournal,
    ) -> Self {
        Self {
            agents,
            sessions,
            adapters,
            launcher,
            journal,
        }
    }

    /// # Errors
    /// `NotFound` for an unknown agent, `Archived` for an archived one, `Conflict` when the agent is no longer
    /// interrupted, and the errors of a start.
    pub fn resume(&self, agent_id: AgentId) -> Result<ResumeOutcome, ApplicationError> {
        let agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        if agent.status != AgentStatus::Interrupted {
            return Err(ApplicationError::Conflict(
                "the agent is no longer interrupted".to_owned(),
            ));
        }
        self.continue_or_start_new(&agent, Flow::Resume)
    }

    /// Wakes an asleep agent (`agent.wake`, spec 0018): the same continue or
    /// new session as `resume`, recorded as a wake.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Archived` for an archived one, `Conflict` when the agent is no longer
    /// asleep, and the errors of a start.
    pub fn wake(&self, agent_id: AgentId) -> Result<ResumeOutcome, ApplicationError> {
        let agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        if agent.status != AgentStatus::Asleep {
            return Err(ApplicationError::Conflict(
                "the agent is no longer asleep".to_owned(),
            ));
        }
        self.continue_or_start_new(&agent, Flow::Wake)
    }

    fn continue_or_start_new(
        &self,
        agent: &Agent,
        flow: Flow,
    ) -> Result<ResumeOutcome, ApplicationError> {
        let last = self.sessions.latest_for_agent(agent.id)?;
        let adapter = adapter_of(&*self.adapters, &agent.command)?;
        let origin = self.launcher.origin_of(agent)?;
        let continuation = match &last {
            Some(session) => continuation_of(session, &*adapter, &origin).map(|id| (session, id)),
            None => Err(NO_EARLIER_SESSION.to_owned()),
        };
        match continuation {
            Ok((from, cli_session_id)) => {
                let kind = LaunchKind::Continue {
                    from,
                    cli_session_id,
                };
                match self.continue_and_record(agent.id, &kind, flow.action_of(true))? {
                    Continued::Started(start) => Ok(ResumeOutcome {
                        start: *start,
                        continued: true,
                        reason: None,
                    }),
                    Continued::Replaced(Replacement { reason, note }) => {
                        self.start_new_session(agent.id, reason, flow, note)
                    }
                }
            }
            Err(reason) => self.start_new_session(agent.id, reason, flow, None),
        }
    }

    /// Starts a new session after a continue that the CLI refused: the
    /// refused session must still be the agent's last, and the agent must have
    /// ended on its own. The caller sets the actor of the record.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Archived` for an archived one, `Conflict` when the agent changed
    /// after the refused session, and the errors of a start.
    pub fn fall_back(
        &self,
        agent_id: AgentId,
        after_session: SessionId,
    ) -> Result<ResumeOutcome, ApplicationError> {
        let agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        let ended_on_its_own = matches!(agent.status, AgentStatus::Exited | AgentStatus::Failed);
        let refused = self
            .sessions
            .latest_for_agent(agent_id)?
            .filter(|session| session.id == after_session);
        let reason = refused.as_ref().and_then(refusal_reason);
        let (true, Some(reason)) = (ended_on_its_own, reason) else {
            return Err(ApplicationError::Conflict(
                "the agent changed after the refused session".to_owned(),
            ));
        };
        self.start_new_session(agent_id, reason, Flow::Resume, None)
    }

    /// A new session in place of a continue, with the reason in the record
    /// and, when the CLI lost the earlier session, the note in its details.
    fn start_new_session(
        &self,
        agent_id: AgentId,
        reason: String,
        flow: Flow,
        note: Option<String>,
    ) -> Result<ResumeOutcome, ApplicationError> {
        let detail = format!("{NEW_SESSION_PREFIX}{reason}");
        let start = self.launch_and_record(
            agent_id,
            &LaunchKind::NewTask,
            flow.action_of(false),
            Some(&detail),
            note,
        )?;
        Ok(ResumeOutcome {
            start,
            continued: false,
            reason: Some(reason),
        })
    }

    /// Continues and writes the action record as `launch_and_record` does,
    /// unless a check sent the start to a new session: the version check
    /// (the general adapter cannot continue) or the CLI's own check that it
    /// no longer stores the session. Nothing starts and nothing is recorded
    /// then, and the reason goes to the new session that the caller starts
    /// (0053 D3, D5).
    fn continue_and_record(
        &self,
        agent_id: AgentId,
        kind: &LaunchKind<'_>,
        action: AgentAction,
    ) -> Result<Continued, ApplicationError> {
        let mut agent = require_agent(&*self.agents, agent_id)?;
        let gated = self
            .launcher
            .prepare(&agent, kind)
            .and_then(|prepared| self.gate_on_presence(&agent, kind, prepared));
        let prepared = match gated {
            Ok(Gated::Go(prepared)) => Ok(prepared),
            Ok(Gated::Replaced(replacement)) => return Ok(Continued::Replaced(replacement)),
            Err(error) => Err(error),
        };
        let outcome = prepared.and_then(|prepared| self.launcher.start(&mut agent, kind, prepared));
        self.journal
            .record_start(agent_id, action, &outcome, None)?;
        outcome.map(|started| Continued::Started(Box::new(started)))
    }

    /// The checks between `prepare` and the start of a continue: a start
    /// that cannot continue, and a CLI that checks its stored sessions (a
    /// missing one gives a new session, one that could not be judged goes
    /// on with a note).
    fn gate_on_presence(
        &self,
        agent: &Agent,
        kind: &LaunchKind<'_>,
        prepared: PreparedStart,
    ) -> Result<Gated, ApplicationError> {
        if let Some(reason) = prepared.cannot_continue_reason() {
            return Ok(Gated::Replaced(Replacement {
                reason: reason.to_owned(),
                note: None,
            }));
        }
        let LaunchKind::Continue { cli_session_id, .. } = kind else {
            return Ok(Gated::Go(prepared));
        };
        let adapter = adapter_of(&*self.adapters, &agent.command)?;
        if !adapter.checks_presence_before_continue() {
            return Ok(Gated::Go(prepared));
        }
        match self
            .launcher
            .presence_of(agent, &prepared, cli_session_id)?
        {
            Presence::Present => Ok(Gated::Go(prepared)),
            Presence::Missing(reason) => Ok(Gated::Replaced(Replacement {
                reason,
                note: Some(replaced_session_note(&agent.command)),
            })),
            Presence::Unchecked(reason) => Ok(Gated::Go(
                prepared.with_note(unchecked_session_note(&agent.command, &reason)),
            )),
        }
    }

    /// Launches and writes the action record with the failure of the start,
    /// as `agent.start` does.
    fn launch_and_record(
        &self,
        agent_id: AgentId,
        kind: &LaunchKind<'_>,
        action: AgentAction,
        detail: Option<&str>,
        note: Option<String>,
    ) -> Result<StartOutcome, ApplicationError> {
        let mut agent = require_agent(&*self.agents, agent_id)?;
        let outcome = self
            .launcher
            .prepare(&agent, kind)
            .map(|prepared| match note {
                Some(note) => prepared.with_note(note),
                None => prepared,
            })
            .and_then(|prepared| self.launcher.start(&mut agent, kind, prepared));
        self.journal
            .record_start(agent_id, action, &outcome, detail)?;
        outcome
    }
}

/// Why a new session replaces a refused continue, built from the refused
/// session only. `None` when the session has not ended.
fn refusal_reason(session: &Session) -> Option<String> {
    let ended_at = session.ended_at?;
    let result = session.exit_result.as_ref()?;
    if let ExitResult::SpawnError(text) = result {
        return Some(format!("the continue did not start: {text}"));
    }
    let seconds =
        (ended_at.as_unix_millis() - session.started_at.as_unix_millis()) / MILLIS_PER_SECOND;
    let outcome = match result {
        ExitResult::Code(code) => format!("exit code {code}"),
        other => format!("result {other}"),
    };
    Some(format!(
        "the CLI ended {seconds} s after the continue, with {outcome}"
    ))
}

#[cfg(test)]
#[path = "resume_agent_handler.tests.rs"]
mod tests;
