// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Arc;

use agent_domain::entities::{Agent, Session, TaskSession};
use agent_domain::value_objects::{SessionName, TaskDeliveryId, TaskSessionId};
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::command_line::split_command;
use crate::common::continuation::{adapter_of, continuation_of};
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{
    AgentStore, CliAdapter, CliAdapters, Clock, PresenceQuery, ProjectStore, SessionStore,
    TaskStore, TitleQuery,
};
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::{AgentAction, SessionNaming};
use crate::common::session_ender::SessionEnder;
use crate::common::session_launcher::{LaunchKind, PreparedStart, SessionLauncher, StartOutcome};
use crate::common::start_checks_scope::StartChecksScope;

/// The open entry of the second task run says that no command was typed
/// into an earlier session (0052 D9, FR-006).
const NO_COMMAND_TYPED: &str = "the command reached the earlier session as input: no";
const IN_NEW_RUN: &str = "new run";
const IN_RUNS_OWN_SESSION: &str = "the run's own session";
const NAMED_AT_START: &str = "named at the start";
const NAME_KEPT_PREFIX: &str = "name kept in the office: ";
const NO_NAME_OPTION: &str = "name kept in the office: the CLI took no name at the start (an older version, or a name its start script cannot pass)";
const NO_SESSION_NAMES: &str = "name kept in the office: the CLI has no session names";

/// One task directive whose task session the office opens (0052 D8 step 1).
#[derive(Debug, Clone, Copy)]
pub struct TaskSessionRequest<'a> {
    pub target: AgentId,
    pub sender: AgentId,
    pub task_id: &'a str,
    pub task_name: &'a str,
    pub delivery_id: TaskDeliveryId,
    /// No person key reached the target's run and the office submitted
    /// nothing in it since it started (D5).
    pub run_had_no_input: bool,
    /// Why the first task run did not start, for the one more run of FR-006.
    pub retry_after: Option<&'a str>,
}

/// Where the task session is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenedIn {
    /// The target's current run already holds it.
    CurrentRun,
    /// A continue of its latest run (FR-005).
    Reopened,
    /// The run that had no input holds it; its startup prompt waits in the
    /// input line (D5).
    RunsOwnSession,
    /// A new task run, with nothing typed yet (D7).
    NewRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedTaskSession {
    pub task_session: TaskSession,
    /// The run that holds the task session.
    pub run: Session,
    pub opened_in: OpenedIn,
    /// What the office does about the name after the submit.
    pub name_step: NameStep,
    /// The new run started with the office's hook arguments, so its first
    /// prompt report says whether the CLI shows the name (D11).
    pub has_hook_arguments: bool,
}

/// What the office does about the name of a task run after the submit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameStep {
    /// Nothing: the name was settled at the start, or stays in the office.
    None,
    /// A CLI that is named after the submit sets the title where it runs
    /// (`opencode`, amendment A2).
    Title(TitlePlace),
    /// A CLI whose name counts as shown only when the office finds the
    /// stored session where it runs (`pi`, 0053 D10). Only a start that
    /// passed a name has this step.
    StoredSession(TitlePlace),
}

/// The launch of a task run, kept for its name step (0052 D11, A2; 0053
/// D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitlePlace {
    pub program: String,
    pub fixed_arguments: Vec<String>,
    /// The flags of the office additions.
    pub flags: Vec<String>,
    pub working_folder: PathBuf,
    pub environment: Vec<(String, String)>,
}

impl TitlePlace {
    /// The question that asks the CLI whether it stores `cli_session_id`.
    #[must_use]
    pub fn presence_query<'a>(&'a self, cli_session_id: &'a str) -> PresenceQuery<'a> {
        PresenceQuery {
            program: &self.program,
            fixed_arguments: &self.fixed_arguments,
            flags: &self.flags,
            cli_session_id,
            working_folder: &self.working_folder,
            environment: &self.environment,
        }
    }

    #[must_use]
    pub fn query<'a>(&'a self, cli_session_id: &'a str, title: &'a str) -> TitleQuery<'a> {
        TitleQuery {
            program: &self.program,
            fixed_arguments: &self.fixed_arguments,
            flags: &self.flags,
            cli_session_id,
            title,
            working_folder: &self.working_folder,
            environment: &self.environment,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskSessionOpening {
    Opened(Box<OpenedTaskSession>),
    /// The task run did not start; the text says why (FR-006).
    StartFailed(String),
}

/// What became of an earlier task session of the task.
enum Earlier {
    Opened(Box<OpenedTaskSession>),
    /// Nothing was ever submitted in it, so a new run takes its row: the CLI
    /// has no history of it (`gemini` keeps none, D10).
    NeverSubmitted(TaskSession),
    /// The CLI no longer has it: a new task session opens.
    CannotReopen,
    /// The continue did not start; the task session keeps its place, and
    /// the office tries one more run (FR-006).
    StartFailed(String),
}

/// The stores and services that `StartTaskSessionHandler` uses.
pub struct TaskSessionServices {
    pub agents: Arc<dyn AgentStore>,
    pub sessions: Arc<dyn SessionStore>,
    pub tasks: Arc<dyn TaskStore>,
    pub projects: Arc<dyn ProjectStore>,
    pub adapters: Arc<dyn CliAdapters>,
    pub launcher: SessionLauncher,
    pub ender: SessionEnder,
    pub journal: ActionJournal,
    pub clock: Arc<dyn Clock>,
}

/// Opens the task session of a task directive in the target's CLI: it
/// reopens the task's session (FR-005, D10), uses the target's run (D5), or
/// starts a task run (D7). Each new or reopened task session goes into the
/// sender's and the target's action records under the caller's actor scope
/// (D12).
#[derive(Clone)]
pub struct StartTaskSessionHandler {
    services: Arc<TaskSessionServices>,
}

impl StartTaskSessionHandler {
    #[must_use]
    pub fn new(services: TaskSessionServices) -> Self {
        Self {
            services: Arc::new(services),
        }
    }

    /// The launcher of the task runs, which holds their tracking until the
    /// submit (amendment A7).
    #[must_use]
    pub fn launcher(&self) -> &SessionLauncher {
        &self.services.launcher
    }

    /// # Errors
    /// `Archived` for an archived target, which neither reopens nor starts a
    /// task session (0044 D15); a store failure, or a start that the launcher
    /// refuses (for example a CLI that is not signed in while a session runs).
    pub fn handle(
        &self,
        request: &TaskSessionRequest<'_>,
    ) -> Result<TaskSessionOpening, ApplicationError> {
        let opening = self.open(request)?;
        if let TaskSessionOpening::StartFailed(reason) = &opening {
            self.record_failed_start(request, reason)?;
        }
        Ok(opening)
    }

    /// Runs the checks of a start for `target` before the request takes its
    /// turn in the status order, with the presence check of the run that a
    /// reopen of the task's session would continue (0053 D5): a slow check
    /// of the CLI's session folder holds no other agent's status.
    #[must_use]
    pub fn check_starts_ahead(&self, target: AgentId, task_id: &str) -> Option<StartChecksScope> {
        let launcher = &self.services.launcher;
        let reopened_run = self.run_a_reopen_would_continue(target, task_id);
        match reopened_run {
            Some(run) => launcher.check_starts_ahead_of_run(&run),
            None => launcher.check_starts_ahead(target),
        }
    }

    /// The latest run of the task's reopenable session, unless the agent
    /// still runs it (the text then goes into that run, with no reopen).
    fn run_a_reopen_would_continue(&self, target: AgentId, task_id: &str) -> Option<Session> {
        let agent = require_agent(&*self.services.agents, target).ok()?;
        if agent.status.is_running() {
            return None;
        }
        let task_session = self
            .services
            .tasks
            .reopenable_task_session(target, task_id)
            .ok()??;
        task_session.submitted_at?;
        self.latest_run_of(target, task_session.id).ok()?
    }

    fn open(
        &self,
        request: &TaskSessionRequest<'_>,
    ) -> Result<TaskSessionOpening, ApplicationError> {
        let mut agent = require_agent(&*self.services.agents, request.target)?;
        refuse_archived(&agent)?;
        let adapter = adapter_of(&*self.services.adapters, &agent.command)?;
        if let Some(opened) = self.current_task_run(&agent, request)? {
            return Ok(TaskSessionOpening::Opened(opened));
        }
        let earlier = self
            .services
            .tasks
            .reopenable_task_session(agent.id, request.task_id)?;
        let reusable = match earlier {
            None => None,
            Some(task_session) => {
                match self.reopen(&mut agent, &*adapter, task_session, request)? {
                    Earlier::Opened(opened) => return Ok(TaskSessionOpening::Opened(opened)),
                    Earlier::NeverSubmitted(task_session) => Some(task_session),
                    Earlier::CannotReopen => None,
                    Earlier::StartFailed(failure) => {
                        return Ok(TaskSessionOpening::StartFailed(failure));
                    }
                }
            }
        };
        self.open_new(&mut agent, &*adapter, request, reusable)
    }

    /// The agent's current run when it holds a submitted task session of
    /// the task: the text goes into it as it is (FR-005), whether or not the
    /// CLI could reopen that session later, so a follow-up never restarts
    /// the live conversation.
    fn current_task_run(
        &self,
        agent: &Agent,
        request: &TaskSessionRequest<'_>,
    ) -> Result<Option<Box<OpenedTaskSession>>, ApplicationError> {
        let Some(run) = self.services.sessions.latest_for_agent(agent.id)? else {
            return Ok(None);
        };
        let Some(task_session_id) = run.task_session_id else {
            return Ok(None);
        };
        if !agent.status.is_running() || run.ended_at.is_some() {
            return Ok(None);
        }
        let Some(task_session) = self.services.tasks.find_task_session(task_session_id)? else {
            return Ok(None);
        };
        let is_this_task = task_session.task_id.eq_ignore_ascii_case(request.task_id);
        if !is_this_task || task_session.submitted_at.is_none() {
            return Ok(None);
        }
        let opened = self.opened(request, task_session, run, OpenedIn::CurrentRun)?;
        Ok(Some(opened))
    }

    fn reopen(
        &self,
        agent: &mut Agent,
        adapter: &dyn CliAdapter,
        mut task_session: TaskSession,
        request: &TaskSessionRequest<'_>,
    ) -> Result<Earlier, ApplicationError> {
        let Some(latest) = self.latest_run_of(agent.id, task_session.id)? else {
            return Ok(Earlier::NeverSubmitted(task_session));
        };
        // A task session that never had a submit is opened anew, even when
        // its run still holds the CLI: that run never got its startup
        // prompt, and its name check and tracking ended at the abandon.
        if task_session.submitted_at.is_none() {
            return Ok(Earlier::NeverSubmitted(task_session));
        }
        let origin = self.services.launcher.origin_of(agent)?;
        let cli_session_id = match continuation_of(&latest, adapter, &origin) {
            Ok(cli_session_id) => cli_session_id.to_owned(),
            Err(reason) => return self.cannot_reopen(&mut task_session, request, &reason),
        };
        let kind = LaunchKind::Continue {
            from: &latest,
            cli_session_id: &cli_session_id,
        };
        let prepared = self.services.launcher.prepare_replacing(agent, &kind)?;
        if let Some(reason) = prepared.cannot_continue_reason() {
            return self.cannot_reopen(&mut task_session, request, reason);
        }
        if let Some(reason) = self
            .services
            .launcher
            .presence_of(agent, &prepared, &cli_session_id)?
            .reason_to_refuse()
        {
            return self.cannot_reopen(&mut task_session, request, reason);
        }
        let outcome = self.replace_run(agent, &kind, prepared)?;
        if let Some(failure) = outcome.failure {
            return Ok(Earlier::StartFailed(failure));
        }
        let now = self.services.clock.now();
        let task_session = self
            .services
            .tasks
            .change_task_session(task_session.id, &mut |row| row.last_used_at = now)?;
        let detail = with_retry(
            format!(
                "task {}: session \"{}\" reopened",
                task_session.task_id, task_session.session_name
            ),
            request,
        );
        self.record_both(request, AgentAction::TaskSessionReopened, None, &detail)?;
        let opened = self.opened(request, task_session, outcome.session, OpenedIn::Reopened)?;
        Ok(Earlier::Opened(opened))
    }

    fn open_new(
        &self,
        agent: &mut Agent,
        adapter: &dyn CliAdapter,
        request: &TaskSessionRequest<'_>,
        reusable: Option<TaskSession>,
    ) -> Result<TaskSessionOpening, ApplicationError> {
        let naming = adapter.session_naming();
        let session_name = SessionName::form(
            self.project_name(agent)?.as_deref(),
            request.task_name,
            request.task_id,
            naming.max_chars(),
        );
        let task_session = self.task_session_named(
            agent.id,
            request,
            &session_name,
            reusable,
            adapter.supports_continue(),
        )?;
        let run_without_input = match self.services.sessions.latest_for_agent(agent.id)? {
            Some(run)
                if request.run_had_no_input
                    && is_usable_without_input(&run)
                    && is_current_run(agent, &run) =>
            {
                run
            }
            _ => {
                let run = TaskRun {
                    session_name: &session_name,
                    naming,
                    cli_session_id: None,
                };
                return self.start_task_run(agent, request, task_session.id, &run);
            }
        };
        self.services
            .sessions
            .set_task_session_id(run_without_input.id, task_session.id)?;
        if !matches!(naming, SessionNaming::OfficeOnly) {
            // The name goes in at a start, or by a title command that needs
            // the launch of the run, so the run starts again (D5, D11):
            // `claude` with its own id, `opencode` with a new one, as it
            // cannot start with a given id (spec Deviation 8).
            let run = TaskRun {
                session_name: &session_name,
                naming,
                cli_session_id: run_without_input.cli_session_id.as_deref(),
            };
            return self.start_task_run(agent, request, task_session.id, &run);
        }
        self.use_run_without_input(request, task_session.id, run_without_input)
    }

    /// The run that had no input holds the task session, and the submit
    /// types the task after its waiting startup prompt (D5).
    fn use_run_without_input(
        &self,
        request: &TaskSessionRequest<'_>,
        task_session_id: TaskSessionId,
        run: Session,
    ) -> Result<TaskSessionOpening, ApplicationError> {
        let task_session =
            self.services
                .tasks
                .change_task_session(task_session_id, &mut |row| {
                    row.cli_session_id.clone_from(&run.cli_session_id);
                })?;
        self.record_opened(request, &task_session, IN_RUNS_OWN_SESSION)?;
        self.record_naming(
            request,
            &task_session,
            AgentAction::TaskNameInOffice,
            NO_SESSION_NAMES,
        )?;
        let opened = self.opened(request, task_session, run, OpenedIn::RunsOwnSession)?;
        Ok(TaskSessionOpening::Opened(opened))
    }

    /// The task session row under `session_name`: the reusable one renamed,
    /// or a new one, which a CLI that cannot continue a session can never
    /// reopen.
    fn task_session_named(
        &self,
        agent_id: AgentId,
        request: &TaskSessionRequest<'_>,
        session_name: &SessionName,
        reusable: Option<TaskSession>,
        can_reopen: bool,
    ) -> Result<TaskSession, ApplicationError> {
        if let Some(reusable) = reusable {
            return Ok(self.services.tasks.change_task_session(
                reusable.id,
                &mut |task_session| {
                    session_name
                        .as_str()
                        .clone_into(&mut task_session.session_name);
                },
            )?);
        }
        let now = self.services.clock.now();
        let task_session = TaskSession {
            id: TaskSessionId::generate(),
            agent_id,
            task_id: request.task_id.to_owned(),
            session_name: session_name.as_str().to_owned(),
            name_in_cli: false,
            cli_session_id: None,
            can_reopen,
            started_at: now,
            last_used_at: now,
            last_text: None,
            submitted_at: None,
        };
        self.services.tasks.insert_task_session(&task_session)?;
        Ok(task_session)
    }

    fn start_task_run(
        &self,
        agent: &mut Agent,
        request: &TaskSessionRequest<'_>,
        task_session_id: TaskSessionId,
        run: &TaskRun<'_>,
    ) -> Result<TaskSessionOpening, ApplicationError> {
        let kind = LaunchKind::TaskSession {
            task_session_id,
            session_name: run.session_name,
            cli_session_id: run.cli_session_id,
        };
        let prepared = self.services.launcher.prepare_replacing(agent, &kind)?;
        // A CLI that fell back to the general adapter keeps no id and shows
        // no name, whatever its own adapter would do (0053 D3).
        let naming = if prepared.runs_as_general() {
            SessionNaming::OfficeOnly
        } else {
            run.naming
        };
        let place = match naming {
            SessionNaming::ServerTitle | SessionNaming::StartOptionChecked { .. } => {
                title_place_of(agent, &prepared)?
            }
            SessionNaming::StartOption { .. } | SessionNaming::OfficeOnly => None,
        };
        let has_hook_arguments = prepared.has_hook_arguments();
        let name_kept_reason = prepared.name_kept_reason().map(str::to_owned);
        let can_reopen = !prepared.runs_as_general();
        let outcome = self.replace_run(agent, &kind, prepared)?;
        if let Some(failure) = outcome.failure {
            return Ok(TaskSessionOpening::StartFailed(failure));
        }
        let now = self.services.clock.now();
        let task_session =
            self.services
                .tasks
                .change_task_session(task_session_id, &mut |row| {
                    row.cli_session_id
                        .clone_from(&outcome.session.cli_session_id);
                    row.name_in_cli = outcome.named_at_start && !naming.is_checked_after_submit();
                    row.can_reopen &= can_reopen;
                    row.last_used_at = now;
                })?;
        self.record_opened(request, &task_session, IN_NEW_RUN)?;
        if let Some((action, outcome_text)) =
            naming_at_start(naming, outcome.named_at_start, name_kept_reason.as_deref())
        {
            self.record_naming(request, &task_session, action, &outcome_text)?;
        }
        let mut opened = self.opened(request, task_session, outcome.session, OpenedIn::NewRun)?;
        opened.name_step = match place {
            Some(place) if naming.is_checked_after_submit() && outcome.named_at_start => {
                NameStep::StoredSession(place)
            }
            Some(place) if matches!(naming, SessionNaming::ServerTitle) => NameStep::Title(place),
            _ => NameStep::None,
        };
        opened.has_hook_arguments = has_hook_arguments;
        Ok(TaskSessionOpening::Opened(opened))
    }

    /// Ends the running session, when one runs, and starts what `prepared`
    /// built. The start is prepared first, so a refusal loses nothing.
    fn replace_run(
        &self,
        agent: &mut Agent,
        kind: &LaunchKind<'_>,
        prepared: PreparedStart,
    ) -> Result<StartOutcome, ApplicationError> {
        if agent.status.is_running() {
            self.services.ender.stop_for_restart(agent)?;
        }
        self.services.launcher.start(agent, kind, prepared)
    }

    /// Links the delivery to its open task session.
    fn opened(
        &self,
        request: &TaskSessionRequest<'_>,
        task_session: TaskSession,
        run: Session,
        opened_in: OpenedIn,
    ) -> Result<Box<OpenedTaskSession>, ApplicationError> {
        self.services
            .tasks
            .set_delivery_session(request.delivery_id, task_session.id)?;
        Ok(Box::new(OpenedTaskSession {
            task_session,
            run,
            opened_in,
            name_step: NameStep::None,
            has_hook_arguments: false,
        }))
    }

    /// The CLI no longer has the task session: it is listed as "cannot be
    /// reopened", and both records say why (FR-005, D10).
    fn cannot_reopen(
        &self,
        task_session: &mut TaskSession,
        request: &TaskSessionRequest<'_>,
        reason: &str,
    ) -> Result<Earlier, ApplicationError> {
        *task_session = self
            .services
            .tasks
            .change_task_session(task_session.id, &mut |row| row.can_reopen = false)?;
        let detail = format!(
            "task {}: session \"{}\" cannot be reopened",
            task_session.task_id, task_session.session_name
        );
        self.record_both(
            request,
            AgentAction::TaskSessionReopened,
            Some(reason),
            &detail,
        )?;
        Ok(Earlier::CannotReopen)
    }

    fn record_opened(
        &self,
        request: &TaskSessionRequest<'_>,
        task_session: &TaskSession,
        opened_in: &str,
    ) -> Result<(), ApplicationError> {
        let detail = with_retry(
            format!(
                "task {}: session \"{}\", {opened_in}",
                task_session.task_id, task_session.session_name
            ),
            request,
        );
        self.record_both(request, AgentAction::TaskSessionOpened, None, &detail)
    }

    /// A run of the task that did not start goes into both records with its
    /// reason, so the sender learns of each failed start, not only of the
    /// withdrawal after the second one (FR-006, US4 scenario 3).
    fn record_failed_start(
        &self,
        request: &TaskSessionRequest<'_>,
        reason: &str,
    ) -> Result<(), ApplicationError> {
        let detail = with_retry(
            format!(
                "task {}: the run for the task did not start; {NO_COMMAND_TYPED}",
                request.task_id
            ),
            request,
        );
        self.record_both(
            request,
            AgentAction::TaskSessionOpened,
            Some(reason),
            &detail,
        )
    }

    /// What became of the session name in the CLI goes into the target's
    /// record, with the sender as actor (FR-010, D12).
    fn record_naming(
        &self,
        request: &TaskSessionRequest<'_>,
        task_session: &TaskSession,
        action: AgentAction,
        outcome_text: &str,
    ) -> Result<(), ApplicationError> {
        let detail = format!(
            "task {}: session \"{}\", {outcome_text}",
            task_session.task_id, task_session.session_name
        );
        self.services
            .journal
            .record_detailed(request.target, action, None, Some(&detail))
    }

    fn record_both(
        &self,
        request: &TaskSessionRequest<'_>,
        action: AgentAction,
        failure: Option<&str>,
        detail: &str,
    ) -> Result<(), ApplicationError> {
        for agent_id in [request.sender, request.target] {
            self.services
                .journal
                .record_detailed(agent_id, action, failure, Some(detail))?;
        }
        Ok(())
    }

    /// The latest run of the task session that started; a run whose start
    /// failed holds nothing of it (FR-006). The store lists runs newest
    /// first.
    fn latest_run_of(
        &self,
        agent_id: AgentId,
        task_session_id: TaskSessionId,
    ) -> Result<Option<Session>, ApplicationError> {
        Ok(self
            .services
            .sessions
            .list_for_agent(agent_id)?
            .into_iter()
            .find(|run| run.task_session_id == Some(task_session_id) && run.has_started()))
    }

    fn project_name(&self, agent: &Agent) -> Result<Option<String>, ApplicationError> {
        let Some(project_id) = agent.project_id else {
            return Ok(None);
        };
        Ok(self
            .services
            .projects
            .find(project_id)?
            .map(|project| project.name.as_str().to_owned()))
    }
}

/// Whether a run with no input can hold a new task session (D5): it
/// continues no earlier session, so it holds none of the target's earlier
/// conversation (FR-002); it holds no task session, so it got its startup
/// prompt; and its CLI session id is known, so the task session can be
/// reopened. A `codex` run has no id before its first submit (amendment
/// A1), so a task run with its own tracking starts instead.
fn is_usable_without_input(run: &Session) -> bool {
    run.continued_from.is_none() && run.task_session_id.is_none() && run.cli_session_id.is_some()
}

/// Whether `run`, the agent's latest, still holds the agent's CLI.
fn is_current_run(agent: &Agent, run: &Session) -> bool {
    agent.status.is_running() && run.ended_at.is_none()
}

/// The detail with the reason of the failed start before this one, when
/// this open is the one more try of FR-006.
fn with_retry(detail: String, request: &TaskSessionRequest<'_>) -> String {
    match request.retry_after {
        Some(reason) => {
            format!("{detail}; retry after a failed start: {reason}; {NO_COMMAND_TYPED}")
        }
        None => detail,
    }
}

/// A task run to start: its name, how its CLI shows names, and the CLI
/// session id to start again with (D5).
struct TaskRun<'a> {
    session_name: &'a SessionName,
    naming: SessionNaming,
    cli_session_id: Option<&'a str>,
}

/// The record of the name at the start of a task run, if the start decides
/// it: a CLI named after the submit gets its record then (A2, 0053 D10).
fn naming_at_start(
    naming: SessionNaming,
    named_at_start: bool,
    kept_reason: Option<&str>,
) -> Option<(AgentAction, String)> {
    let kept = |text: &str| {
        let text = kept_reason.map_or_else(
            || text.to_owned(),
            |reason| format!("{NAME_KEPT_PREFIX}{reason}"),
        );
        Some((AgentAction::TaskNameInOffice, text))
    };
    match (naming, named_at_start) {
        (SessionNaming::StartOption { .. }, true) => {
            Some((AgentAction::TaskSessionNamed, NAMED_AT_START.to_owned()))
        }
        (SessionNaming::StartOption { .. } | SessionNaming::StartOptionChecked { .. }, false) => {
            kept(NO_NAME_OPTION)
        }
        (SessionNaming::OfficeOnly, _) => kept(NO_SESSION_NAMES),
        // The check after the submit decides and records a name that a
        // start option carried (0053 D10); a title command records its own.
        (SessionNaming::StartOptionChecked { .. } | SessionNaming::ServerTitle, _) => None,
    }
}

/// Where the prepared task run will run, for its title command; `None` for
/// a start that cannot run.
fn title_place_of(
    agent: &Agent,
    prepared: &PreparedStart,
) -> Result<Option<TitlePlace>, ApplicationError> {
    let Some(place) = prepared.launch_place() else {
        return Ok(None);
    };
    let (_, fixed_arguments) = split_command(&agent.command)?;
    Ok(Some(TitlePlace {
        program: place.program.to_owned(),
        fixed_arguments,
        flags: place.flags.to_vec(),
        working_folder: place.working_folder.to_path_buf(),
        environment: place.environment.to_vec(),
    }))
}

#[cfg(test)]
#[path = "start_task_session_handler.tests.rs"]
mod tests;
