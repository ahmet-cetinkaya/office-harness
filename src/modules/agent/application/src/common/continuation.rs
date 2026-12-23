// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Arc;

use agent_domain::entities::{Agent, Session};
use agent_domain::services::command_program_stem;
use agent_domain::value_objects::AgentCommand;

use crate::common::command_line::split_command;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{CliAdapter, CliAdapters, ProjectStore};
use crate::common::lookup::start_folder;
use crate::common::models::SessionView;

const NO_CONTINUE_SUPPORT_REASON: &str =
    "the agent's command does not support continuing a session";
const STILL_RUNNING_REASON: &str = "the session is still running";
const OTHER_ORIGIN_REASON: &str = "Started with another command or folder; it cannot be continued.";

/// The program and the effective folder that an agent starts a session under
/// (0037/FR-007). A missing part matches anything: a session from before the
/// origin was kept has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionOrigin {
    pub program: Option<String>,
    pub folder: Option<PathBuf>,
}

impl SessionOrigin {
    /// The origin of a start in `folder`, for the agent's current command.
    #[must_use]
    pub fn of_start(agent: &Agent, folder: PathBuf) -> Self {
        Self {
            program: command_program_stem(&agent.command),
            folder: Some(folder),
        }
    }

    /// The origin that the agent's definition gives now, with the project's
    /// folder read from the store when the agent has no folder of its own.
    ///
    /// # Errors
    /// As `start_folder`.
    pub fn current(projects: &dyn ProjectStore, agent: &Agent) -> Result<Self, ApplicationError> {
        let (_, folder) = start_folder(projects, agent)?;
        Ok(Self::of_start(agent, folder))
    }

    /// Whether `session` started under this program and folder.
    #[must_use]
    pub fn allows(&self, session: &Session) -> bool {
        agrees(session.program.as_ref(), self.program.as_ref())
            && agrees(session.folder.as_ref(), self.folder.as_ref())
    }
}

/// Whether `last` is a moved session (0097 Terms): `agent` starts in the
/// folder of its project, and the session started in another folder than the
/// one that `origin` gives now. Its place is taken by a new session, whoever
/// wakes the agent.
#[must_use]
pub fn is_moved_session(agent: &Agent, last: &Session, origin: &SessionOrigin) -> bool {
    agent.starts_in_project_folder()
        && last.has_started()
        && !agrees(last.folder.as_ref(), origin.folder.as_ref())
}

fn agrees<T: PartialEq>(stored: Option<&T>, current: Option<&T>) -> bool {
    match (stored, current) {
        (Some(stored), Some(current)) => stored == current,
        _ => true,
    }
}

/// The adapter of the CLI that an agent's command starts.
///
/// # Errors
/// `Invalid` when the command cannot be split.
pub fn adapter_of(
    adapters: &dyn CliAdapters,
    command: &AgentCommand,
) -> Result<Arc<dyn CliAdapter>, ApplicationError> {
    let (program, _) = split_command(command)?;
    Ok(adapters.for_program(&program))
}

/// The CLI's own session id when the user may continue `session`, or the
/// reason why not (FR-025). The reason is never empty. `origin` is what the
/// agent starts under now.
///
/// # Errors
/// The reason, as text to show.
pub fn continuation_of<'a>(
    session: &'a Session,
    adapter: &dyn CliAdapter,
    origin: &SessionOrigin,
) -> Result<&'a str, String> {
    if !adapter.supports_continue() {
        return Err(NO_CONTINUE_SUPPORT_REASON.to_owned());
    }
    if session.is_running() {
        return Err(STILL_RUNNING_REASON.to_owned());
    }
    continuation_after_end(session, origin)
}

/// Like [`continuation_of`] for an agent that is going to sleep (0059/FR-001):
/// its session is still running while the sleep ends it, so that clause is
/// skipped and the others stay.
///
/// # Errors
/// The reason, as text to show.
pub fn continuation_of_going_to_sleep<'a>(
    session: &'a Session,
    adapter: &dyn CliAdapter,
    origin: &SessionOrigin,
) -> Result<&'a str, String> {
    if !adapter.supports_continue() {
        return Err(NO_CONTINUE_SUPPORT_REASON.to_owned());
    }
    continuation_after_end(session, origin)
}

/// The clauses of a continuation that hold whether or not the session still runs.
fn continuation_after_end<'a>(
    session: &'a Session,
    origin: &SessionOrigin,
) -> Result<&'a str, String> {
    if !session.has_started() {
        return Err("the session never started".to_owned());
    }
    if !origin.allows(session) {
        return Err(OTHER_ORIGIN_REASON.to_owned());
    }
    session.cli_session_id.as_deref().ok_or_else(|| {
        "office-harness could not tell which of the CLI's sessions belongs to this one, \
         so it does not guess"
            .to_owned()
    })
}

/// The name of the CLI that a command starts, for the notes of 0053 D12.
fn cli_name(command: &AgentCommand) -> String {
    command_program_stem(command).unwrap_or_else(|| "the CLI".to_owned())
}

/// The note of a continue that went on though the office could not check
/// that the CLI still stores the session (0053 D12 N5).
#[must_use]
pub fn unchecked_session_note(command: &AgentCommand, reason: &str) -> String {
    format!(
        "the office could not check that {} still stores this session: {reason}",
        cli_name(command)
    )
}

/// The note of a new session that took the place of a continue, because the
/// CLI no longer stores the earlier session (0053 D12 N4).
#[must_use]
pub fn replaced_session_note(command: &AgentCommand) -> String {
    format!(
        "{} no longer stores the earlier session, so a new session started",
        cli_name(command)
    )
}

/// The view of a session that a start just made: it runs, or it never
/// started, so it cannot be continued yet.
#[must_use]
pub fn fresh_session_view(session: Session) -> SessionView {
    let reason = if session.is_running() {
        STILL_RUNNING_REASON
    } else {
        "the session never started"
    };
    SessionView {
        cannot_continue_reason: Some(reason.to_owned()),
        session,
    }
}
