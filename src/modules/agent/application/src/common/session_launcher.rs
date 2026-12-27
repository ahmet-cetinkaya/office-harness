// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use agent_domain::entities::{Agent, Session};
use agent_domain::enums::StatusEvent;
use agent_domain::services::{
    Briefing, BriefingKind, briefing_kind, passes_option, passes_snapshot_option,
};
use agent_domain::value_objects::{
    AgentWorktree, ExitResult, OfficeAdditions, SessionId, SessionName, TaskSessionId,
};

use crate::common::action_journal::ActionJournal;
use crate::common::briefing_gifts::BriefingGifts;
use crate::common::briefing_option::BriefingOption;
use crate::common::briefing_start::{
    BriefingStart, CLAUDE_SNAPSHOT_VERSION, ContinuedSession, PlannedBriefing, StartFacts,
    plan_briefing,
};
use crate::common::cli_version_gate::{CliVersionGate, VersionDecision};
use crate::common::command_line::split_command;
use crate::common::continuation::{SessionOrigin, adapter_of, continuation_of};
use crate::common::errors::{ApplicationError, PortError, TerminalHostError};
use crate::common::hook_options_gate::{
    HookOptionsDecision, HookOptionsGate, OPTIONS_UNSAFE_REASON, StatusOptionsOffer,
};
use crate::common::interfaces::{
    AdditionsStore, AgentStore, BriefingQueue, Briefings, CliAdapter, CliAdapters, Clock,
    ContinueNames, FailureReporter, InstructionsStart, Presence, PresenceQuery, ProjectStore,
    RunVariables, SessionKeys, SessionPresence, SessionStore, SessionTracking, SettingsStore,
    StatusCommandRunner, TerminalHost,
};
use crate::common::lookup::require_agent;
use crate::common::lookup::start_folder;
use crate::common::models::{
    BriefingSource, ChangeNote, CliVersion, GivenBriefing, PrepareLaunch, PreparedLaunch,
    SessionCommand, SessionPlan, SignIn, StartTerminal, StatusHookStyle, StatusHooksRequest,
    TitlePlace, TrackedSession, TrackingRequest,
};
use crate::common::presence_scope::{PresenceKey, PresenceScope};
use crate::common::session_key::session_key_of;
use crate::common::session_process_recorder::SessionProcessRecorder;
use crate::common::sign_in_checker::{SignInChecker, environment_pairs};
use crate::common::sign_in_scope::SignInDecision;
use crate::common::start_checks_scope::StartChecksScope;
use crate::common::worktree_link::is_linked_worktree;

/// What a start was asked to do.
#[derive(Debug, Clone, Copy)]
pub enum LaunchKind<'a> {
    /// A new CLI session (FR-024).
    NewTask,
    /// Continues `from`, whose CLI session id the caller checked (FR-025).
    Continue {
        from: &'a Session,
        cli_session_id: &'a str,
    },
    /// A new CLI session that holds a task session (0052 D7): started like
    /// `NewTask`, with the session name as a start option where the CLI
    /// takes one, and with nothing typed at the first output, because the
    /// submit step types the startup prompt with the task.
    TaskSession {
        task_session_id: TaskSessionId,
        session_name: &'a SessionName,
        /// The CLI session id to start again with, for a run that had no
        /// input (0052 D5); absent for a new id. Only a CLI that takes its
        /// session id at the start (`claude`, `gemini`) keeps it.
        cli_session_id: Option<&'a str>,
    },
}

/// A continued session draws its old chat, where a CLI keeps lines such as
/// "Please run /login" of a sign-in that has expired since (0019/FR-011). So its
/// screen is not watched when the CLI has a status command, which the office
/// asks before the start.
fn sign_in_to_watch(kind: &LaunchKind<'_>, sign_in: SignIn) -> SignIn {
    match kind {
        LaunchKind::Continue { .. } if sign_in.status.is_some() => SignIn {
            screen_words: &[],
            ..sign_in
        },
        _ => sign_in,
    }
}

/// The agent after a start that was accepted, and its new session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartOutcome {
    /// `starting`, or `failed` when the command could not start.
    pub agent: Agent,
    pub session: Session,
    /// The text to show when the command could not start.
    pub failure: Option<String>,
    /// Why the sign-in check gave no answer, for the action record (0019
    /// FR-004).
    pub sign_in_note: Option<String>,
    /// The start passed the session name as a start option (0052 D11).
    pub named_at_start: bool,
    /// The briefing that the start did not pass as an argument and that the
    /// caller puts at the head of the queue after the spawn (0068 D8).
    pub briefing_to_queue: Option<PlannedBriefing>,
}

/// Starts one session of an agent's CLI: finds the program, builds the
/// command line with the adapter, records the session with the additions it
/// used (FR-023), and starts the terminal. A command that cannot start fails
/// this agent only; it is not an error of the request.
#[derive(Clone)]
pub struct SessionLauncher {
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    additions: Arc<dyn AdditionsStore>,
    sessions: Arc<dyn SessionStore>,
    terminals: Arc<dyn TerminalHost>,
    adapters: Arc<dyn CliAdapters>,
    clock: Arc<dyn Clock>,
    failures: Arc<dyn FailureReporter>,
    processes: SessionProcessRecorder,
    session_keys: Arc<dyn SessionKeys>,
    sign_in: SignInChecker,
    version_gate: CliVersionGate,
    hook_options: HookOptionsGate,
    briefing_option: BriefingOption,
    briefing_gifts: BriefingGifts,
    presence: Arc<dyn SessionPresence>,
    briefings: Arc<dyn Briefings>,
    /// Where a typed briefing goes after the spawn; none in a launcher that
    /// only checks sign-in.
    briefing_queue: Option<Arc<dyn BriefingQueue>>,
    /// The names that a continue passes; none in a launcher that only checks
    /// sign-in.
    continue_names: Option<Arc<dyn ContinueNames>>,
    /// The tracking of each agent's run that waits for a submit.
    held_tracking: Arc<Mutex<HeldTracking>>,
}

type HeldTracking = HashMap<kernel::AgentId, Held>;

/// The tracking of a run whose CLI writes its session only at the first
/// submit (amendment A1).
struct Held {
    session_id: SessionId,
    until: HeldUntil,
    tracking: Box<dyn SessionTracking>,
    /// The start already submitted a prompt (the briefing as the first
    /// prompt), so the CLI wrote its session at the spawn and no session
    /// that exists now belongs to someone else.
    is_submitted_at_start: bool,
}

/// The submit that starts a held tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeldUntil {
    /// The submit of the task that the run was started for.
    TaskSubmit,
    /// The first line that a person or the office sends into a run that was
    /// started without a task.
    FirstLine,
}

/// What a launcher needs besides the stores.
pub struct LauncherServices {
    pub terminals: Arc<dyn TerminalHost>,
    pub adapters: Arc<dyn CliAdapters>,
    pub clock: Arc<dyn Clock>,
    pub failures: Arc<dyn FailureReporter>,
    /// Stores the identity of the CLI process right after the spawn.
    pub processes: SessionProcessRecorder,
    /// Runs the CLI's sign-in status command before a start (0019).
    pub status_commands: Arc<dyn StatusCommandRunner>,
    /// How long a status command may run (0019 A3).
    pub sign_in_timeout: Duration,
    /// Learns each agent's conversation from its starts (0055 D2).
    pub session_keys: Arc<dyn SessionKeys>,
    /// Asks whether a CLI still stores a session, before a continue (0053
    /// D5) and before the reopen of a task session (0052 D10).
    pub presence: Arc<dyn SessionPresence>,
    /// Builds the briefing of a start and keeps the one that was given
    /// (0068 D2, D7).
    pub briefings: Arc<dyn Briefings>,
    /// Records that the office gave a briefing (0068 D13).
    pub journal: ActionJournal,
    /// The hook status setting, read at every start of a CLI that takes the
    /// status options on its command line (0057 D4).
    pub settings: Arc<dyn SettingsStore>,
    /// What the host offers such a start as status options (0057 D5).
    pub status_options: StatusOptionsOffer,
}

/// A start that `prepare` accepted: the new session's id, the additions it
/// will use, and the command to run.
pub struct PreparedStart {
    session_id: SessionId,
    /// The definition version that this start read, for the check before the
    /// `starting` write (0037/FR-005).
    definition_version: u32,
    origin: SessionOrigin,
    additions: OfficeAdditions,
    readiness: Readiness,
    sign_in_note: Option<String>,
}

/// Where and how a prepared start would run the CLI.
#[derive(Debug, Clone, Copy)]
pub struct LaunchPlace<'a> {
    pub program: &'a str,
    pub working_folder: &'a Path,
    pub environment: &'a [(String, String)],
    /// The flags of the additions.
    pub flags: &'a [String],
}

impl<'place> LaunchPlace<'place> {
    /// The question that asks the CLI whether it still stores
    /// `cli_session_id`, for the agent whose command has `fixed_arguments`.
    #[must_use]
    pub fn presence_query<'query>(
        &self,
        fixed_arguments: &'query [String],
        cli_session_id: &'query str,
    ) -> PresenceQuery<'query>
    where
        'place: 'query,
    {
        PresenceQuery {
            program: self.program,
            fixed_arguments,
            flags: self.flags,
            cli_session_id,
            working_folder: self.working_folder,
            environment: self.environment,
        }
    }
}

impl PreparedStart {
    /// Whether the start runs as a general command, because the version
    /// check sent it there (0053 D3).
    #[must_use]
    pub fn runs_as_general(&self) -> bool {
        matches!(&self.readiness, Readiness::Ready(prepared) if prepared.general_reason.is_some())
    }

    /// Adds `note` to the session, unless the adapter already gave one: why
    /// the office continued or started this session as it did (0053 D12).
    #[must_use]
    pub fn with_note(mut self, note: String) -> Self {
        if let Readiness::Ready(prepared) = &mut self.readiness {
            prepared.command.note.get_or_insert(note);
        }
        self
    }

    /// Why a task run that wanted a name starts without one: the reason of
    /// the fallback to the general adapter, else the note that the adapter
    /// gave when it dropped the name (0053 D4).
    #[must_use]
    pub fn name_kept_reason(&self) -> Option<&str> {
        let Readiness::Ready(prepared) = &self.readiness else {
            return None;
        };
        prepared.general_reason.as_deref().or(prepared
            .command
            .note
            .as_deref()
            .filter(|_| !prepared.named_at_start))
    }

    /// The note that the office put on the start, for a retry to carry.
    fn office_note(&self) -> Option<&str> {
        match &self.readiness {
            Readiness::Ready(prepared) => prepared.command.note.as_deref(),
            _ => None,
        }
    }

    /// Where and how the start would run the CLI, when it can run: a reopen
    /// checks the CLI's own data there first (0052 D10).
    #[must_use]
    pub fn launch_place(&self) -> Option<LaunchPlace<'_>> {
        let Readiness::Ready(prepared) = &self.readiness else {
            return None;
        };
        Some(LaunchPlace {
            program: &prepared.launch.program,
            working_folder: &prepared.folder,
            environment: &prepared.launch.environment,
            flags: self.additions.flags(),
        })
    }

    /// Whether the start passes the office's hook arguments, so the CLI
    /// reports its prompts with the title it shows (0052 D11).
    #[must_use]
    pub fn has_hook_arguments(&self) -> bool {
        matches!(&self.readiness, Readiness::Ready(prepared) if !prepared.launch.hook_arguments.is_empty())
    }

    /// Why the start cannot continue the session: the version check sent it
    /// to the general adapter, which cannot continue one (0053 D3), or the
    /// command keeps the CLI from continuing it (0053 D4). Nothing runs for
    /// such a start; the caller refuses it or starts a new session.
    #[must_use]
    pub fn cannot_continue_reason(&self) -> Option<&str> {
        match &self.readiness {
            Readiness::CannotContinue(reason) => Some(reason),
            _ => None,
        }
    }
}

enum Readiness {
    Ready(Box<Prepared>),
    /// The program cannot start: the start stores a session that never ran.
    NotStartable(String),
    /// The CLI is not signed in (0019/FR-002): as `NotStartable`, and a
    /// request that would replace a running session is refused instead.
    NotSignedIn(String),
    /// The session cannot be continued (0053 D3 and D4): the CLI fell back
    /// to the general adapter, or the command keeps the CLI from continuing
    /// it. Nothing starts.
    CannotContinue(String),
}

/// What is known of a start before its command is built.
struct LaunchChecks {
    decision: VersionDecision,
    /// Why the start passes no instructions file, when its writing failed.
    file_refusal: Option<&'static str>,
}

struct Prepared {
    folder: PathBuf,
    decision: VersionDecision,
    launch: PreparedLaunch,
    command: SessionCommand,
    /// What the command adds to the environment of this run alone
    /// (0103/FR-009).
    run_variables: Vec<(String, String)>,
    adapter: Arc<dyn CliAdapter>,
    /// The command line carries the session name (0052 D11).
    named_at_start: bool,
    /// Why the start runs as a general command, which the details show as
    /// the status reason (0053 D3).
    general_reason: Option<String>,
    /// What the start does about the briefing (0068 D2).
    briefing: BriefingStart,
}

impl SessionLauncher {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
        additions: Arc<dyn AdditionsStore>,
        sessions: Arc<dyn SessionStore>,
        services: LauncherServices,
    ) -> Self {
        let briefing_option = BriefingOption::default();
        Self {
            agents,
            projects,
            additions,
            sessions,
            sign_in: SignInChecker::new(
                Arc::clone(&services.adapters),
                Arc::clone(&services.status_commands),
                services.sign_in_timeout,
            ),
            version_gate: CliVersionGate::new(
                Arc::clone(&services.adapters),
                Arc::clone(&services.status_commands),
            ),
            hook_options: HookOptionsGate::new(
                Arc::clone(&services.adapters),
                services.settings,
                Arc::clone(&services.failures),
                services.status_commands,
                services.status_options,
            ),
            briefing_gifts: BriefingGifts::new(
                Arc::clone(&services.briefings),
                services.journal,
                Arc::clone(&services.failures),
                briefing_option.clone(),
            ),
            briefing_option,
            presence: services.presence,
            briefings: services.briefings,
            terminals: services.terminals,
            adapters: services.adapters,
            clock: services.clock,
            failures: services.failures,
            processes: services.processes,
            session_keys: services.session_keys,
            briefing_queue: None,
            continue_names: None,
            held_tracking: Arc::default(),
        }
    }

    /// Puts the briefing of a start that types it into the agent's queue,
    /// before anything that waits there, right after the spawn (0068 D8).
    #[must_use]
    pub fn with_briefing_queue(mut self, queue: Arc<dyn BriefingQueue>) -> Self {
        self.briefing_queue = Some(queue);
        self
    }

    /// Passes the name of a renamed session when a continue starts it and the
    /// CLI does not show the name yet (0102 D5c).
    #[must_use]
    pub fn with_continue_names(mut self, names: Arc<dyn ContinueNames>) -> Self {
        self.continue_names = Some(names);
        self
    }

    /// The gate of the status options, whose one-time marks the host sets
    /// and clears (0057 D11).
    #[must_use]
    pub fn hook_options(&self) -> &HookOptionsGate {
        &self.hook_options
    }

    /// Which agents' CLI refused the briefing on its command line, which the
    /// host decides from an early exit (0068, Deviation 6).
    #[must_use]
    pub fn briefing_option(&self) -> &BriefingOption {
        &self.briefing_option
    }

    /// The briefings that starts passed and that their CLI may still refuse,
    /// which the host settles (0106/FR-003).
    #[must_use]
    pub fn briefing_gifts(&self) -> &BriefingGifts {
        &self.briefing_gifts
    }

    /// What the agent starts a session under now (0037/FR-007).
    ///
    /// # Errors
    /// `Invalid` for an agent with no folder, `NotFound` for its missing
    /// project.
    pub fn origin_of(&self, agent: &Agent) -> Result<SessionOrigin, ApplicationError> {
        SessionOrigin::current(&*self.projects, agent)
    }

    /// Runs the sign-in and version checks of the agent that a start request
    /// names, before the request takes its turn in the status order, so
    /// nothing waits for them (0019/FR-009, D13; 0053 D3). `None` when no
    /// check runs or the agent cannot be read; the start then checks in
    /// place.
    #[must_use]
    pub fn check_starts_ahead(&self, agent_id: kernel::AgentId) -> Option<StartChecksScope> {
        self.check_ahead(agent_id, None)
    }

    /// As [`Self::check_starts_ahead`], for the agent of a session that a
    /// continue names, with the presence check of that session (0053 D5).
    #[must_use]
    pub fn check_starts_ahead_of_session(&self, session_id: SessionId) -> Option<StartChecksScope> {
        let session = self.sessions.find(session_id).ok()??;
        self.check_ahead(session.agent_id, Some(&session))
    }

    /// As [`Self::check_starts_ahead`], for a resume or a wake, which
    /// continue the agent's latest session when its CLI can.
    #[must_use]
    pub fn check_starts_ahead_of_latest_session(
        &self,
        agent_id: kernel::AgentId,
    ) -> Option<StartChecksScope> {
        let latest = self.sessions.latest_for_agent(agent_id).ok()??;
        self.check_ahead(agent_id, Some(&latest))
    }

    /// As [`Self::check_starts_ahead`], for the agent of `run`, which a
    /// reopen of its task session continues.
    #[must_use]
    pub fn check_starts_ahead_of_run(&self, run: &Session) -> Option<StartChecksScope> {
        self.check_ahead(run.agent_id, Some(run))
    }

    /// As [`Self::check_starts_ahead`], for the start that the office makes
    /// again without the status options: no options check runs for it
    /// (0057 D11).
    #[must_use]
    pub fn check_retry_ahead(&self, agent_id: kernel::AgentId) -> Option<StartChecksScope> {
        let (agent, folder, additions) = self.place_to_check_ahead(agent_id)?;
        let sign_in = self.sign_in.check_ahead(&agent, &folder, &additions);
        let version = self.version_gate.check_ahead(&agent, &folder, &additions);
        StartChecksScope::of(sign_in, version, None, None)
    }

    fn check_ahead(
        &self,
        agent_id: kernel::AgentId,
        continuing: Option<&Session>,
    ) -> Option<StartChecksScope> {
        let (agent, folder, additions) = self.place_to_check_ahead(agent_id)?;
        let sign_in = self.sign_in.check_ahead(&agent, &folder, &additions);
        // Before the presence check, which reads the answer that it keeps.
        let version = self.version_gate.check_ahead(&agent, &folder, &additions);
        let presence = continuing.and_then(|from| self.check_presence_ahead(&agent, from, &folder));
        let hook_options = self.hook_options.check_ahead(&agent, &folder, &additions);
        StartChecksScope::of(sign_in, version, hook_options, presence)
    }

    /// The agent, folder, and additions that a check ahead asks about.
    fn place_to_check_ahead(
        &self,
        agent_id: kernel::AgentId,
    ) -> Option<(Agent, PathBuf, OfficeAdditions)> {
        let agent = require_agent(&*self.agents, agent_id).ok()?;
        let folder = self.existing_working_folder(&agent).ok()?;
        let additions = self.used_additions(&agent, &LaunchKind::NewTask).ok()?;
        Some((agent, folder, additions))
    }

    /// The presence check of the continue of `from`, for a CLI that checks
    /// it, when the continue would run on the CLI's own adapter.
    fn check_presence_ahead(
        &self,
        agent: &Agent,
        from: &Session,
        folder: &Path,
    ) -> Option<PresenceScope> {
        let adapter = adapter_of(&*self.adapters, &agent.command).ok()?;
        if !adapter.checks_presence_before_continue() {
            return None;
        }
        let origin = self.origin_of(agent).ok()?;
        let cli_session_id = continuation_of(from, &*adapter, &origin).ok()?;
        let additions = self
            .used_additions(
                agent,
                &LaunchKind::Continue {
                    from,
                    cli_session_id,
                },
            )
            .ok()?;
        let decision = self
            .version_gate
            .decision_for_start(agent, folder, &additions);
        if !matches!(decision, Ok(VersionDecision::Supported(_))) {
            return None;
        }
        let place = self.place_in(agent, folder, &additions).ok()?;
        let query = place.presence_query(cli_session_id);
        let presence = self.presence.check(&query);
        Some(PresenceScope::enter(agent.id, &query, presence))
    }

    /// Where the CLI of `agent` runs, to read or set the name of its session
    /// (0102 D6). It starts nothing.
    ///
    /// # Errors
    /// As `prepare`, for the folder, the command, and the environment.
    pub fn place_of(&self, agent: &Agent) -> Result<TitlePlace, ApplicationError> {
        let folder = self.existing_working_folder(agent)?;
        let additions = self.used_additions(agent, &LaunchKind::NewTask)?;
        self.place_in(agent, &folder, &additions)
    }

    fn place_in(
        &self,
        agent: &Agent,
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> Result<TitlePlace, ApplicationError> {
        let (program, fixed_arguments) = split_command(&agent.command)?;
        let launch = self
            .terminals
            .prepare(&PrepareLaunch {
                program,
                working_folder: folder.to_path_buf(),
                environment_additions: environment_pairs(additions),
                agent_id: agent.id,
                session_id: SessionId::generate(),
                status_hooks: StatusHooksRequest::Unsupported,
                wants_name_option: false,
                setting_version: None,
            })
            .map_err(host_failure)?;
        Ok(TitlePlace {
            program: launch.program,
            fixed_arguments,
            flags: additions.flags().to_vec(),
            working_folder: folder.to_path_buf(),
            environment: launch.environment,
        })
    }

    /// Whether the CLI still stores the session that `prepared` continues:
    /// the answer of the check that ran before the request took its turn,
    /// else a check here (0053 D5). A start that cannot run has nothing to
    /// check.
    ///
    /// # Errors
    /// `Invalid` when the agent's command cannot be split.
    pub fn presence_of(
        &self,
        agent: &Agent,
        prepared: &PreparedStart,
        cli_session_id: &str,
    ) -> Result<Presence, ApplicationError> {
        let Some(place) = prepared.launch_place() else {
            return Ok(Presence::Present);
        };
        let (_, fixed_arguments) = split_command(&agent.command)?;
        let query = place.presence_query(&fixed_arguments, cli_session_id);
        Ok(PresenceScope::kept(agent.id, &query).unwrap_or_else(|| self.presence.check(&query)))
    }

    /// Checks everything that can refuse the start, and builds the command,
    /// without changing anything. A caller that ends a running session first
    /// calls this before it, so a refusal loses nothing.
    ///
    /// The CLI's sign-in check runs here, before the agent-call credential
    /// is issued: a CLI that is not signed in gives a start that never runs
    /// (0019/FR-001, FR-002).
    ///
    /// # Errors
    /// `Invalid` naming the missing folder, the unsafe argument, or the bad
    /// command; `Refused` when the CLI cannot continue a session.
    pub fn prepare(
        &self,
        agent: &Agent,
        kind: &LaunchKind<'_>,
    ) -> Result<PreparedStart, ApplicationError> {
        let folder = self.existing_working_folder(agent)?;
        let additions = self.used_additions(agent, kind)?;
        let session_id = SessionId::generate();
        let decision = self
            .sign_in
            .decision_for_start(agent, &folder, &additions)?;
        let (readiness, sign_in_note) = match decision {
            SignInDecision::Refused(reason) => (Readiness::NotSignedIn(reason), None),
            SignInDecision::GoOn(note) => (
                self.readiness_after_version_check(agent, &folder, &additions, session_id, kind)?,
                note,
            ),
        };
        Ok(PreparedStart {
            session_id,
            definition_version: agent.definition_version,
            origin: SessionOrigin::of_start(agent, folder),
            additions,
            readiness,
            sign_in_note,
        })
    }

    /// As `prepare`, for a request that replaces the agent's running
    /// session: a CLI that is not signed in refuses the request, so the
    /// running session is never ended for a start that cannot run (0019/
    /// FR-002, D15).
    ///
    /// # Errors
    /// As `prepare`, and `Refused` with the not-signed-in reason.
    pub fn prepare_replacing(
        &self,
        agent: &Agent,
        kind: &LaunchKind<'_>,
    ) -> Result<PreparedStart, ApplicationError> {
        let prepared = self.prepare(agent, kind)?;
        if let Readiness::NotSignedIn(reason) = &prepared.readiness
            && agent.status.is_running()
        {
            return Err(ApplicationError::Refused(reason.clone()));
        }
        Ok(prepared)
    }

    /// Prepares and starts in one step, for an agent that does not run.
    ///
    /// # Errors
    /// As `prepare`, and `Conflict` when the agent already runs. A refusal
    /// changes no stored status.
    pub fn launch(
        &self,
        agent: &mut Agent,
        kind: &LaunchKind<'_>,
    ) -> Result<StartOutcome, ApplicationError> {
        let prepared = self.prepare(agent, kind)?;
        self.start(agent, kind, prepared)
    }

    /// Starts what `prepare` built. The agent must not run any more.
    ///
    /// # Errors
    /// `Conflict` when the agent already runs, and the errors of the stores.
    pub fn start(
        &self,
        agent: &mut Agent,
        kind: &LaunchKind<'_>,
        prepared: PreparedStart,
    ) -> Result<StartOutcome, ApplicationError> {
        if let Some(reason) = prepared.cannot_continue_reason() {
            return Err(cannot_continue(reason));
        }
        agent.apply(StatusEvent::Start).map_err(|_| {
            ApplicationError::Conflict(format!("agent {} is already running", agent.name))
        })?;
        let prepared = self.claim_starting(agent, kind, prepared)?;
        self.session_keys
            .starting(agent.id, matches!(kind, LaunchKind::Continue { .. }));
        let PreparedStart {
            session_id,
            origin,
            additions,
            readiness,
            sign_in_note,
            ..
        } = prepared;
        let readiness = match readiness {
            Readiness::Ready(launch) => {
                self.with_written_instructions(agent, &additions, session_id, kind, *launch)?
            }
            other => other,
        };
        let launch = match readiness {
            Readiness::Ready(launch) => *launch,
            Readiness::CannotContinue(reason) => return Err(cannot_continue(&reason)),
            Readiness::NotStartable(text) | Readiness::NotSignedIn(text) => {
                let session = begin_session(agent, session_id, None, kind, additions, self.now())
                    .with_origin(origin.program, origin.folder);
                return self.fail_never_started(agent, session, text);
            }
        };
        let cli_session_id = match kind {
            LaunchKind::NewTask | LaunchKind::TaskSession { .. } => {
                launch.command.cli_session_id.clone()
            }
            LaunchKind::Continue { cli_session_id, .. } => Some((*cli_session_id).to_owned()),
        };
        self.drop_held_without_submit(agent.id);
        // Taken after the running session ended, so its files are not new.
        let tracking = launch.adapter.track_new_session(&TrackingRequest {
            working_folder: &launch.folder,
            environment: &launch.launch.environment,
        });
        let session = begin_session(
            agent,
            session_id,
            cli_session_id,
            kind,
            additions,
            self.now(),
        )
        .with_origin(origin.program, origin.folder);
        let mut outcome = self.begin_terminal(agent, kind, session, &launch, tracking)?;
        outcome.sign_in_note = sign_in_note;
        outcome.named_at_start = outcome.failure.is_none() && launch.named_at_start;
        if let (LaunchKind::Continue { .. }, true, Some(names)) =
            (kind, outcome.named_at_start, &self.continue_names)
        {
            names.given(agent.id, outcome.session.id);
        }
        if outcome.failure.is_none() {
            outcome
                .briefing_to_queue
                .clone_from(&launch.briefing.to_queue);
            self.tell_briefing_queue(agent.id, &launch.briefing);
        }
        Ok(outcome)
    }

    /// Writes `starting` only while the definition is still the one that
    /// `prepare` read, before any session row exists, so a save in between
    /// never leaves a session that ran on the old values. A moved version
    /// reads the agent again and prepares once more; a second move gives up.
    fn claim_starting(
        &self,
        agent: &mut Agent,
        kind: &LaunchKind<'_>,
        prepared: PreparedStart,
    ) -> Result<PreparedStart, ApplicationError> {
        if self.write_starting(agent, prepared.definition_version)? {
            return Ok(prepared);
        }
        let mut fresh = require_agent(&*self.agents, agent.id)?;
        let mut retried = self.prepare(&fresh, kind)?;
        if let Some(reason) = retried.cannot_continue_reason() {
            return Err(cannot_continue(reason));
        }
        if let LaunchKind::Continue {
            from,
            cli_session_id,
        } = kind
        {
            if !retried.origin.allows(from) {
                return Err(definition_moved(&fresh));
            }
            // The presence gate checked the first place, so a continue
            // that now runs elsewhere has not been checked (0053 D5).
            if Self::checked_place_moved(agent, &prepared, &fresh, &retried, cli_session_id) {
                return Err(definition_moved(&fresh));
            }
        }
        if let Some(note) = prepared.office_note() {
            retried = retried.with_note(note.to_owned());
        }
        fresh.apply(StatusEvent::Start).map_err(|_| {
            ApplicationError::Conflict(format!("agent {} is already running", fresh.name))
        })?;
        if !self.write_starting(&fresh, retried.definition_version)? {
            return Err(definition_moved(&fresh));
        }
        *agent = fresh;
        Ok(retried)
    }

    /// Whether a continue whose adapter checks presence would now run in
    /// another place than the one that the gate checked.
    fn checked_place_moved(
        before: &Agent,
        prepared: &PreparedStart,
        after: &Agent,
        retried: &PreparedStart,
        cli_session_id: &str,
    ) -> bool {
        let checks_presence = matches!(
            &prepared.readiness,
            Readiness::Ready(ready) if ready.adapter.checks_presence_before_continue()
        );
        checks_presence
            && presence_key_of(before, prepared, cli_session_id)
                != presence_key_of(after, retried, cli_session_id)
    }

    fn write_starting(&self, agent: &Agent, version: u32) -> Result<bool, ApplicationError> {
        Ok(self
            .agents
            .update_status_at_version(agent.id, agent.status, version)?)
    }

    /// The readiness of a start whose sign-in check let it go on. A CLI
    /// that is too old, gives no version, or does not answer runs with the
    /// general adapter, and cannot continue a session, so a continue gets no
    /// launch and the reason that says so (0053 D3).
    fn readiness_after_version_check(
        &self,
        agent: &Agent,
        folder: &Path,
        additions: &OfficeAdditions,
        session_id: SessionId,
        kind: &LaunchKind<'_>,
    ) -> Result<Readiness, ApplicationError> {
        let decision = self
            .version_gate
            .decision_for_start(agent, folder, additions)?;
        if let (VersionDecision::General(reason), LaunchKind::Continue { .. }) = (&decision, kind) {
            return Ok(Readiness::CannotContinue(reason.clone()));
        }
        let checks = LaunchChecks {
            decision,
            file_refusal: None,
        };
        let built = self.build_launch(agent, folder, additions, session_id, kind, checks);
        readiness_of(built)
    }

    /// Writes the instructions file of a start that passes one. A start whose
    /// file cannot be written is built once more for the next briefing way
    /// (0106/FR-002).
    fn with_written_instructions(
        &self,
        agent: &Agent,
        additions: &OfficeAdditions,
        session_id: SessionId,
        kind: &LaunchKind<'_>,
        launch: Prepared,
    ) -> Result<Readiness, ApplicationError> {
        let Some(text) = &launch.briefing.instructions else {
            return Ok(Readiness::Ready(Box::new(launch)));
        };
        if self
            .terminals
            .write_instructions(agent.id, session_id, text)
            .is_ok()
        {
            return Ok(Readiness::Ready(Box::new(launch)));
        }
        let checks = LaunchChecks {
            decision: launch.decision,
            file_refusal: Some(INSTRUCTIONS_FILE_NOT_WRITTEN),
        };
        let folder = &launch.folder;
        let built = self
            .build_launch(agent, folder, additions, session_id, kind, checks)
            .map(|mut rebuilt| {
                rebuilt.command.note = rebuilt.command.note.or(launch.command.note);
                rebuilt
            });
        readiness_of(built)
    }

    fn build_launch(
        &self,
        agent: &Agent,
        folder: &Path,
        additions: &OfficeAdditions,
        session_id: SessionId,
        kind: &LaunchKind<'_>,
        checks: LaunchChecks,
    ) -> Result<Prepared, PrepareError> {
        let (program, fixed_arguments) =
            split_command(&agent.command).map_err(PrepareError::Refused)?;
        let own_adapter =
            adapter_of(&*self.adapters, &agent.command).map_err(PrepareError::Refused)?;
        let (adapter, version, general_reason) = match checks.decision.clone() {
            VersionDecision::Supported(version) => (Arc::clone(&own_adapter), version, None),
            VersionDecision::General(reason) => (self.adapters.general(), None, Some(reason)),
        };
        let name = self.name_at_start(&*adapter, kind);
        let user_arguments = [fixed_arguments.as_slice(), additions.flags()].concat();
        let are_start_instructions_refused = self.briefing_option.is_refused(agent.id);
        let setting_version = setting_version_of(&program, &user_arguments, &*own_adapter)
            .filter(|_| !are_start_instructions_refused);
        let mut launch = self
            .terminals
            .prepare(&PrepareLaunch {
                program: program.clone(),
                working_folder: folder.to_path_buf(),
                environment_additions: environment_pairs(additions),
                agent_id: agent.id,
                session_id,
                status_hooks: self.status_hooks_for(
                    &*adapter,
                    agent,
                    &program,
                    &fixed_arguments,
                    folder,
                    additions,
                ),
                wants_name_option: name.is_some(),
                setting_version,
            })
            .map_err(|error| match error {
                TerminalHostError::Failed(text) => PrepareError::NotStartable(text),
                other => PrepareError::Refused(host_failure(other)),
            })?;
        let proposed_cli_session_id = self.proposed_cli_session_id(session_id, kind)?;
        let is_task_session = matches!(kind, LaunchKind::TaskSession { .. });
        let briefing = plan_briefing(
            &*self.briefings,
            &StartFacts {
                agent,
                program: &program,
                user_arguments: &user_arguments,
                is_batch_script: launch.is_batch_script,
                are_start_instructions_refused,
                adapter_refusal: checks.file_refusal.or_else(|| {
                    own_adapter.start_instructions_refusal(&InstructionsStart {
                        arguments: &user_arguments,
                        working_folder: folder,
                        environment: &launch.environment,
                        instructions_file: &launch.instructions_file,
                        version: version.or(setting_version.filter(|_| launch.takes_setting)),
                    })
                }),
                takes_snapshot_option: launch.takes_setting,
                continued: self.continued_session(agent, kind),
            },
        );
        let run_variables = run_variables_of(&*adapter, &fixed_arguments, &launch, &briefing)?;
        let mut plan = SessionPlan {
            fixed_arguments: &fixed_arguments,
            flags: additions.flags(),
            // A task run types its startup prompt with the task (0052 D7).
            startup_prompt: additions.startup_prompt().filter(|_| !is_task_session),
            proposed_cli_session_id: &proposed_cli_session_id,
            session_name: name.as_deref().filter(|_| launch.takes_name_option),
            briefing_arguments: &briefing.arguments,
        };
        let unchecked = launch.clone();
        let mut command = session_command(&*adapter, &plan, kind)?;
        let hook_style = adapter.status_hook_style();
        if let Err(refused) = self.validate_with_hooks(&mut launch, &mut command, hook_style) {
            if plan.session_name.is_none() {
                return Err(refused);
            }
            // A batch script cannot take some characters of a name: the name
            // stays in the office and the task run still starts (FR-007).
            plan.session_name = None;
            launch = unchecked;
            command = session_command(&*adapter, &plan, kind)?;
            self.validate_with_hooks(&mut launch, &mut command, hook_style)?;
        }
        Ok(Prepared {
            folder: folder.to_path_buf(),
            decision: checks.decision,
            named_at_start: command.names_session,
            launch,
            command,
            run_variables,
            adapter,
            general_reason,
            briefing,
        })
    }

    /// The id that the start proposes to the CLI: the one of a task session
    /// that is reopened, else one that no session has.
    fn proposed_cli_session_id(
        &self,
        session_id: SessionId,
        kind: &LaunchKind<'_>,
    ) -> Result<String, PrepareError> {
        match kind {
            LaunchKind::TaskSession {
                cli_session_id: Some(cli_session_id),
                ..
            } => Ok((*cli_session_id).to_owned()),
            _ => draw_unused_cli_session_id(&*self.sessions, session_id.to_string(), || {
                SessionId::generate().to_string()
            })
            .map_err(|error| PrepareError::Refused(error.into())),
        }
    }

    /// What the start asks of the host for the status hooks. A CLI with run
    /// options also passes the gate (0057 D4): the scan of its command came
    /// first, then the rules and the check.
    fn status_hooks_for(
        &self,
        adapter: &dyn CliAdapter,
        agent: &Agent,
        program: &str,
        fixed_arguments: &[String],
        folder: &Path,
        additions: &OfficeAdditions,
    ) -> StatusHooksRequest {
        let request = status_hooks_request(adapter, fixed_arguments, additions.flags());
        if request != StatusHooksRequest::Wanted(StatusHookStyle::RunOptions) {
            return request;
        }
        match self
            .hook_options
            .decision_for_start(agent.id, program, folder, additions)
        {
            HookOptionsDecision::Accepted(_) => request,
            HookOptionsDecision::Refused(reason) => StatusHooksRequest::Refused(reason),
        }
    }

    /// The session that a continue picks up, with whether it is still the
    /// agent's latest. A latest session that cannot be read counts as not
    /// the latest, so the briefing is given again.
    fn continued_session(&self, agent: &Agent, kind: &LaunchKind<'_>) -> Option<ContinuedSession> {
        let LaunchKind::Continue { from, .. } = kind else {
            return None;
        };
        let is_latest = self
            .sessions
            .latest_for_agent(agent.id)
            .ok()
            .flatten()
            .is_some_and(|latest| latest.id == from.id);
        Some(ContinuedSession {
            started_at: from.started_at,
            is_latest,
        })
    }

    /// Adds the hook arguments of 0024 to the command and checks the whole
    /// line. A line that the host refuses only because of them (a settings
    /// path or status options that a batch script cannot receive safely)
    /// starts without them, as a session with estimated status, instead of
    /// refusing the start.
    fn validate_with_hooks(
        &self,
        launch: &mut PreparedLaunch,
        command: &mut SessionCommand,
        style: StatusHookStyle,
    ) -> Result<(), PrepareError> {
        let own_length = command.arguments.len();
        command
            .arguments
            .extend(launch.hook_arguments.iter().cloned());
        let refused = match self
            .terminals
            .validate_arguments(launch, &command.arguments)
        {
            Ok(()) => return Ok(()),
            Err(error) => error,
        };
        if launch.hook_arguments.is_empty() {
            return Err(PrepareError::Refused(host_failure(refused)));
        }
        command.arguments.truncate(own_length);
        launch.hook_arguments.clear();
        launch.hook_note = Some(hooks_refused_note(style).to_owned());
        self.terminals
            .validate_arguments(launch, &command.arguments)
            .map_err(|error| PrepareError::Refused(host_failure(error)))
    }

    fn begin_terminal(
        &self,
        agent: &mut Agent,
        kind: &LaunchKind<'_>,
        session: Session,
        prepared: &Prepared,
        tracking: Option<Box<dyn SessionTracking>>,
    ) -> Result<StartOutcome, ApplicationError> {
        self.insert_session(agent, &session)
            .inspect_err(|_| self.terminals.remove_instructions(session.agent_id))?;
        let started = self.terminals.start(&StartTerminal {
            agent_id: agent.id,
            session_id: session.id,
            program: prepared.launch.program.clone(),
            arguments: prepared.command.arguments.clone(),
            working_folder: prepared.folder.clone(),
            environment: with_variables(&prepared.launch.environment, &prepared.run_variables),
            typed_input: prepared.command.typed_input.clone(),
            hook_style: hook_style_of(prepared),
            hook_note: prepared
                .general_reason
                .clone()
                .or_else(|| prepared.launch.hook_note.clone()),
            session_note: prepared.command.note.clone(),
            without_terminal_interface: prepared.command.without_terminal_interface,
            works_outside_session: prepared.command.works_outside_session,
            reports_program_status: prepared.adapter.reports_program_status(),
            sign_in: sign_in_to_watch(kind, prepared.adapter.sign_in()),
        });
        if let Err(error) = started {
            return self.fail_after_start(agent, session, error.to_string());
        }
        // Only a start that spawned spends the mark of a start without the
        // options; a failed spawn leaves it for the next start.
        self.hook_options.claim_skip(agent.id, session.id);
        // Before the caller publishes the session as started (0017/FR-001).
        self.processes.record_cli(&session);
        if let Some(planned) = &prepared.briefing.to_keep {
            self.briefing_gifts
                .keep_start(self.given_row(agent.id, planned));
        }
        let setting_names = setting_names_of(prepared);
        if !setting_names.is_empty() {
            self.briefing_option
                .record_passed(agent.id, session.id, setting_names);
        }
        let is_prompted = prepared.briefing.passes_first_prompt();
        if let Some(tracking) = tracking {
            match kind {
                LaunchKind::NewTask if tracking.appears_at_first_submit() => {
                    self.hold(
                        agent.id,
                        session.id,
                        HeldUntil::FirstLine,
                        tracking,
                        is_prompted,
                    );
                }
                LaunchKind::NewTask => self.follow(session.id, tracking, None),
                LaunchKind::TaskSession { .. } => {
                    self.hold(
                        agent.id,
                        session.id,
                        HeldUntil::TaskSubmit,
                        tracking,
                        is_prompted,
                    );
                }
                LaunchKind::Continue { .. } => Self::hold_attribution_window(tracking),
            }
        }
        Ok(StartOutcome {
            agent: agent.clone(),
            session,
            failure: None,
            sign_in_note: None,
            named_at_start: false,
            briefing_to_queue: None,
        })
    }

    /// Every spawn that did not fail tells the queue, which forgets what the
    /// last session needed no update for. A queued briefing is built again
    /// when it is typed; its given row is kept when the paste is confirmed
    /// (0068 D7).
    fn tell_briefing_queue(&self, agent_id: kernel::AgentId, start: &BriefingStart) {
        if let Some(queue) = &self.briefing_queue {
            queue.session_started(agent_id, start);
        }
    }

    /// A start that passed a change note keeps the way and the time of the
    /// last whole text; any other start gives the whole text now.
    fn given_row(&self, agent_id: kernel::AgentId, planned: &PlannedBriefing) -> GivenBriefing {
        let before = planned
            .note
            .as_ref()
            .and_then(|_| self.briefings.given(agent_id).ok().flatten());
        if let (Some(before), Some(note)) = (before, &planned.note) {
            let current = Briefing {
                text: planned.text.clone(),
                compared_text: planned.compared_text.clone(),
                cut_parts: planned.cut_parts.clone(),
                parts: planned.parts.clone(),
            };
            let note = ChangeNote {
                text: note.clone(),
                noted_at: self.now(),
            };
            return before.noted(current, note);
        }
        GivenBriefing {
            agent_id,
            text: planned.text.clone(),
            compared_text: Some(planned.compared_text.clone()),
            given_at: self.now(),
            way: planned.way,
            source: BriefingSource::SessionStart,
            reason: planned.reason.clone(),
            cut_parts: planned.cut_parts.clone(),
            parts: planned.parts.clone(),
            note: planned.earlier_note.clone(),
            has_typed_text: planned.has_typed_text,
        }
    }

    /// Stores the session row. `claim_starting` already wrote `starting`, so a
    /// failed insert must not leave the agent in it with no session to end it.
    fn insert_session(&self, agent: &mut Agent, session: &Session) -> Result<(), ApplicationError> {
        let Err(insert_error) = self.sessions.insert(session) else {
            self.learn_session_key(session);
            return Ok(());
        };
        // The insert error is the one to report; a failure to release the
        // claim adds nothing the caller can act on.
        if agent.apply(StatusEvent::ExitedWithFailure).is_ok() {
            let _ = self.agents.update_status(agent.id, agent.status);
        }
        Err(insert_error.into())
    }

    /// A key that cannot be read leaves the agent with no conversation, so an
    /// answer to its earlier one is never typed into this session.
    fn learn_session_key(&self, session: &Session) {
        match session_key_of(session, &*self.sessions) {
            Ok(key) => self.session_keys.stored(session.agent_id, key),
            Err(error) => self.failures.report(&error),
        }
    }

    /// Learns the CLI's session id in the background and tells `then` what
    /// the tracking found. A session that is not matched keeps no id, so it
    /// cannot be continued, which is safe.
    fn follow(
        &self,
        session_id: SessionId,
        tracking: Box<dyn SessionTracking>,
        then: Option<Box<dyn FnOnce(TrackedSession) + Send>>,
    ) {
        follow_tracking(&self.sessions, &self.failures, session_id, tracking, then);
    }

    /// A CLI that writes its session only at the first submit (`codex`,
    /// amendment A1): the tracking of a task run starts its time at the
    /// task's submit, and that of a run without a task at its first line. A
    /// later start drops a tracking whose run ended before it started, which
    /// frees its folder for other starts.
    fn hold(
        &self,
        agent_id: kernel::AgentId,
        session_id: SessionId,
        until: HeldUntil,
        tracking: Box<dyn SessionTracking>,
        is_submitted_at_start: bool,
    ) {
        self.held_tracking().insert(
            agent_id,
            Held {
                session_id,
                until,
                tracking,
                is_submitted_at_start,
            },
        );
    }

    /// The agent's earlier run ended, so its held tracking has nothing to
    /// wait for; nor has the tracking of any other run that ended without a
    /// submit, which would keep its folder from matching this start. A run
    /// whose row cannot be read keeps its tracking: ambiguity is safe.
    fn drop_held_without_submit(&self, agent_id: kernel::AgentId) {
        let sessions = &self.sessions;
        self.held_tracking().retain(|held_agent, held| {
            *held_agent != agent_id && !run_has_ended(sessions.as_ref(), held.session_id)
        });
    }

    /// What to call when a person or the office is about to send a line
    /// into an agent's run: in a run started without a task, the first line
    /// starts the tracking that the run holds, before the CLI writes its
    /// session. It keeps no launcher alive, since the terminal that sends
    /// the lines belongs to the launcher.
    pub fn first_line_listener(&self) -> impl Fn(kernel::AgentId) + Send + Sync + 'static {
        let held_tracking = Arc::downgrade(&self.held_tracking);
        let sessions = Arc::clone(&self.sessions);
        let failures = Arc::clone(&self.failures);
        move |agent_id| {
            let Some(held_tracking) = held_tracking.upgrade() else {
                return;
            };
            let held = {
                let mut held = held_tracking.lock().unwrap_or_else(PoisonError::into_inner);
                match held.get(&agent_id) {
                    Some(Held { until, .. }) if *until == HeldUntil::FirstLine => {
                        held.remove(&agent_id)
                    }
                    _ => None,
                }
            };
            if let Some(Held {
                session_id,
                mut tracking,
                is_submitted_at_start,
                ..
            }) = held
            {
                // A session written between the start and this line belongs to
                // someone else, such as a codex run in the person's terminal.
                if !is_submitted_at_start {
                    tracking.forget_earlier_sessions();
                }
                follow_tracking(&sessions, &failures, session_id, tracking, None);
            }
        }
    }

    /// Starts the tracking that a task run of `session_id` holds, after its
    /// task was submitted, and tells `then` what it found. Answers false
    /// when the run holds none: its CLI fixed the id at the start.
    #[must_use]
    pub fn follow_after_submit(
        &self,
        agent_id: kernel::AgentId,
        session_id: SessionId,
        then: Box<dyn FnOnce(TrackedSession) + Send>,
    ) -> bool {
        let held = {
            let mut held = self.held_tracking();
            match held.get(&agent_id) {
                Some(Held {
                    session_id: held_session,
                    ..
                }) if *held_session == session_id => held.remove(&agent_id),
                _ => None,
            }
        };
        let Some(Held { tracking, .. }) = held else {
            return false;
        };
        self.follow(session_id, tracking, Some(then));
        true
    }

    /// The task of the run `session_id` is about to be submitted: its held
    /// tracking takes no session that exists before the submit.
    pub fn before_submit(&self, agent_id: kernel::AgentId, session_id: SessionId) {
        if let Some(held) = self.held_tracking().get_mut(&agent_id)
            && held.session_id == session_id
            && !held.is_submitted_at_start
        {
            held.tracking.forget_earlier_sessions();
        }
    }

    /// Drops the tracking that a task run of `session_id` holds for a submit
    /// that will not come, which frees its folder for other starts.
    pub fn release_held(&self, agent_id: kernel::AgentId, session_id: SessionId) {
        let mut held = self.held_tracking();
        if held
            .get(&agent_id)
            .is_some_and(|held| held.session_id == session_id)
        {
            held.remove(&agent_id);
        }
    }

    fn held_tracking(&self) -> MutexGuard<'_, HeldTracking> {
        self.held_tracking
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// A continued session keeps the id it has. The tracking still runs, so
    /// that a new task that starts in the same folder meanwhile is not
    /// matched to a file this start may create.
    fn hold_attribution_window(tracking: Box<dyn SessionTracking>) {
        tracking.follow(Box::new(|_| {}));
    }

    /// The command could not be found: the session is stored as one that
    /// never started.
    fn fail_never_started(
        &self,
        agent: &mut Agent,
        mut session: Session,
        text: String,
    ) -> Result<StartOutcome, ApplicationError> {
        session.end(ExitResult::SpawnError(text.clone()), self.now());
        self.insert_session(agent, &session)?;
        self.fail_agent(agent, session, text)
    }

    /// The terminal refused to start the stored session.
    fn fail_after_start(
        &self,
        agent: &mut Agent,
        mut session: Session,
        text: String,
    ) -> Result<StartOutcome, ApplicationError> {
        let result = ExitResult::SpawnError(text.clone());
        self.sessions.end_running(agent.id, &result, self.now())?;
        session.end(result, self.now());
        self.fail_agent(agent, session, text)
    }

    fn fail_agent(
        &self,
        agent: &mut Agent,
        session: Session,
        text: String,
    ) -> Result<StartOutcome, ApplicationError> {
        agent.apply(StatusEvent::ExitedWithFailure)?;
        self.agents.update_status(agent.id, agent.status)?;
        Ok(StartOutcome {
            agent: agent.clone(),
            session,
            failure: Some(text),
            sign_in_note: None,
            named_at_start: false,
            briefing_to_queue: None,
        })
    }

    /// The additions a session uses: the stored ones, and for a continue
    /// without the startup prompt, which goes only to a new session.
    fn used_additions(
        &self,
        agent: &Agent,
        kind: &LaunchKind<'_>,
    ) -> Result<OfficeAdditions, ApplicationError> {
        let stored = self
            .additions
            .load(agent.id)?
            .map_or_default(|record| record.additions);
        match kind {
            LaunchKind::NewTask | LaunchKind::TaskSession { .. } => Ok(stored),
            LaunchKind::Continue { .. } => Ok(OfficeAdditions::new(
                stored.flags().to_vec(),
                stored.env().to_vec(),
                None,
            )?),
        }
    }

    /// The session name that a start passes as an option, for a CLI that takes
    /// one: the name of a task run (0052 D2), or the one that a continued
    /// session got since (0102 D5c).
    fn name_at_start(&self, adapter: &dyn CliAdapter, kind: &LaunchKind<'_>) -> Option<String> {
        if !adapter.session_naming().is_start_option() {
            return None;
        }
        match kind {
            LaunchKind::NewTask => None,
            LaunchKind::Continue { from, .. } => {
                self.continue_names.as_ref()?.name_to_give(from.id)
            }
            LaunchKind::TaskSession { session_name, .. } => Some(session_name.as_str().to_owned()),
        }
    }

    fn existing_working_folder(&self, agent: &Agent) -> Result<PathBuf, ApplicationError> {
        if let Some(worktree) = &agent.worktree {
            require_linked_worktree(worktree)?;
        }
        let (field, folder) = start_folder(&*self.projects, agent)?;
        if folder.is_dir() {
            return Ok(folder);
        }
        Err(ApplicationError::Invalid(format!(
            "the {field} does not exist: {}",
            folder.display()
        )))
    }

    fn now(&self) -> kernel::Timestamp {
        self.clock.now()
    }
}

/// Follows `tracking` in the background and stores the id it finds on the
/// run `session_id`.
fn follow_tracking(
    sessions: &Arc<dyn SessionStore>,
    failures: &Arc<dyn FailureReporter>,
    session_id: SessionId,
    tracking: Box<dyn SessionTracking>,
    then: Option<Box<dyn FnOnce(TrackedSession) + Send>>,
) {
    let sessions = Arc::clone(sessions);
    let failures = Arc::clone(failures);
    tracking.follow(Box::new(move |tracked| {
        if let TrackedSession::Found(cli_session_id) = &tracked {
            match sessions.set_cli_session_id(session_id, cli_session_id) {
                // A deleted agent takes its sessions along, so nothing is
                // left to report to.
                Ok(()) | Err(PortError::NotFound { .. }) => {}
                Err(error) => failures.report(&error),
            }
        }
        if let Some(then) = then {
            then(tracked);
        }
    }));
}

/// True when the run ended, or its row is gone with its agent.
fn run_has_ended(sessions: &dyn SessionStore, session_id: SessionId) -> bool {
    sessions
        .find(session_id)
        .is_ok_and(|run| run.is_none_or(|run| run.ended_at.is_some()))
}

/// Refuses the start of an agent whose worktree is gone or no longer linked
/// to its own repository (0010 FR-008).
fn require_linked_worktree(worktree: &AgentWorktree) -> Result<(), ApplicationError> {
    if is_linked_worktree(&worktree.folder, &worktree.repository) {
        return Ok(());
    }
    Err(ApplicationError::Invalid(format!(
        "the worktree folder is missing or broken: {}",
        worktree.folder.display()
    )))
}

/// The refusal of a continue that the version check turned into a general
/// start (0053 D3).
#[must_use]
pub fn cannot_continue(reason: &str) -> ApplicationError {
    ApplicationError::Refused(format!("{CANNOT_CONTINUE_PREFIX}{reason}"))
}

/// The question that a presence check of this start asks, `None` for a start
/// that cannot run or whose command cannot be split.
fn presence_key_of(
    agent: &Agent,
    prepared: &PreparedStart,
    cli_session_id: &str,
) -> Option<PresenceKey> {
    let place = prepared.launch_place()?;
    let (_, fixed_arguments) = split_command(&agent.command).ok()?;
    Some(PresenceKey::of(
        &place.presence_query(&fixed_arguments, cli_session_id),
    ))
}

fn definition_moved(agent: &Agent) -> ApplicationError {
    ApplicationError::Conflict(format!(
        "the definition of agent {} changed during the start",
        agent.name
    ))
}

/// What the command and the briefing of a start add to its environment.
fn run_variables_of(
    adapter: &dyn CliAdapter,
    fixed_arguments: &[String],
    launch: &PreparedLaunch,
    briefing: &BriefingStart,
) -> Result<Vec<(String, String)>, PrepareError> {
    let instructions_file = briefing
        .instructions
        .as_ref()
        .map(|_| launch.instructions_file.as_path());
    adapter
        .run_variables(&RunVariables {
            fixed_arguments,
            environment: &launch.environment,
            instructions_file,
        })
        .map_err(PrepareError::NotStartable)
}

/// How the CLI names the settings that carried the briefing of the start: the
/// name of the instructions file when it passed one, because no other word is
/// the setting's alone.
fn setting_names_of(prepared: &Prepared) -> Vec<String> {
    let file_name = prepared
        .briefing
        .instructions
        .as_ref()
        .and_then(|_| prepared.launch.instructions_file.file_name())
        .map(|name| name.to_string_lossy().into_owned());
    match file_name {
        Some(name) => vec![name],
        None => prepared
            .briefing
            .setting_names
            .iter()
            .map(|name| (*name).to_owned())
            .collect(),
    }
}

/// `environment` with `variables` in place of the ones of the same name.
fn with_variables(
    environment: &[(String, String)],
    variables: &[(String, String)],
) -> Vec<(String, String)> {
    let is_replaced = |name: &str| variables.iter().any(|(variable, _)| variable == name);
    environment
        .iter()
        .filter(|(name, _)| !is_replaced(name))
        .chain(variables)
        .cloned()
        .collect()
}

/// The lowest version that takes a setting which a start of `program` would
/// pass for its briefing; `None` when no such setting needs a check here.
fn setting_version_of(
    program: &str,
    user_arguments: &[String],
    adapter: &dyn CliAdapter,
) -> Option<CliVersion> {
    if briefing_kind(program) == Some(BriefingKind::Claude) {
        return (!passes_snapshot_option(user_arguments)).then_some(CLAUDE_SNAPSHOT_VERSION);
    }
    adapter.instructions_version()
}

fn readiness_of(built: Result<Prepared, PrepareError>) -> Result<Readiness, ApplicationError> {
    match built {
        Ok(prepared) => Ok(Readiness::Ready(Box::new(prepared))),
        Err(PrepareError::NotStartable(text)) => Ok(Readiness::NotStartable(text)),
        Err(PrepareError::CannotContinue(reason)) => Ok(Readiness::CannotContinue(reason)),
        Err(PrepareError::Refused(error)) => Err(error),
    }
}

enum PrepareError {
    /// The program cannot start: the agent fails, and the request succeeds.
    NotStartable(String),
    /// The session cannot be continued: the command keeps the CLI from
    /// continuing it, and the text says why (0053 D4).
    CannotContinue(String),
    /// The request is refused and nothing changes.
    Refused(ApplicationError),
}

/// Why the briefing goes the next way when its file cannot be written.
const INSTRUCTIONS_FILE_NOT_WRITTEN: &str = "The office could not write the instructions file";

/// The note that tells the host why a session gets no office settings file
/// of its own (0024/FR-004): the agent's command or its office additions
/// pass a settings option already.
const OWN_SETTINGS_OPTION_NOTE: &str =
    "the agent's command or office additions pass their own settings option";

/// The note when the host refuses the command line only because of the
/// settings path of the office (a Windows batch script cannot receive some
/// characters of a folder name safely).
pub(crate) const HOOKS_REFUSED_NOTE: &str =
    "the settings file path of the office cannot be passed to this command safely";

/// The note when the host refuses the command line only because of the
/// hook arguments, by the style of the CLI.
fn hooks_refused_note(style: StatusHookStyle) -> &'static str {
    match style {
        StatusHookStyle::RunOptions => OPTIONS_UNSAFE_REASON,
        StatusHookStyle::SettingsFile | StatusHookStyle::None => HOOKS_REFUSED_NOTE,
    }
}

/// The style of the hook arguments that a start passes, `None` when it
/// passes none.
fn hook_style_of(prepared: &Prepared) -> StatusHookStyle {
    if prepared.launch.hook_arguments.is_empty() {
        StatusHookStyle::None
    } else {
        prepared.adapter.status_hook_style()
    }
}

/// The text that the refusal of a continue starts with when the CLI fell
/// back to the general adapter.
const CANNOT_CONTINUE_PREFIX: &str = "cannot be continued: ";

const SETTINGS_OPTION: &str = "--settings";

fn passes_settings_option(arguments: &[String]) -> bool {
    passes_option(arguments, &[SETTINGS_OPTION])
}

/// Whether a session of the adapter's CLI wants the office settings file.
fn status_hooks_request(
    adapter: &dyn CliAdapter,
    fixed_arguments: &[String],
    flags: &[String],
) -> StatusHooksRequest {
    let style = adapter.status_hook_style();
    match style {
        StatusHookStyle::None => return StatusHooksRequest::Unsupported,
        StatusHookStyle::SettingsFile => {
            if passes_settings_option(fixed_arguments) || passes_settings_option(flags) {
                return StatusHooksRequest::Refused(OWN_SETTINGS_OPTION_NOTE.to_owned());
            }
        }
        StatusHookStyle::RunOptions => {
            if let Some(reason) = adapter.status_options_refusal(fixed_arguments, flags) {
                return StatusHooksRequest::Refused(reason);
            }
        }
    }
    StatusHooksRequest::Wanted(style)
}

/// The command line of the start that `kind` asks for.
fn session_command(
    adapter: &dyn CliAdapter,
    plan: &SessionPlan<'_>,
    kind: &LaunchKind<'_>,
) -> Result<SessionCommand, PrepareError> {
    match kind {
        LaunchKind::NewTask | LaunchKind::TaskSession { .. } => Ok(adapter.new_session(plan)),
        LaunchKind::Continue { cli_session_id, .. } => adapter
            .continue_session(plan, cli_session_id)
            .ok_or_else(|| match adapter.continue_refusal(plan) {
                Some(reason) => PrepareError::CannotContinue(reason),
                None => PrepareError::Refused(ApplicationError::Refused(
                    "the agent's command does not support continuing a session".to_owned(),
                )),
            }),
    }
}

/// The CLI session id for a new start: `first`, and a new draw while any
/// stored session of any agent already has the drawn id (0053 D4).
fn draw_unused_cli_session_id(
    sessions: &dyn SessionStore,
    first: String,
    mut draw: impl FnMut() -> String,
) -> Result<String, PortError> {
    let mut candidate = first;
    while sessions.cli_session_id_exists(&candidate)? {
        candidate = draw();
    }
    Ok(candidate)
}

fn host_failure(error: TerminalHostError) -> ApplicationError {
    match error {
        TerminalHostError::Refused(text) => ApplicationError::Invalid(text),
        other => ApplicationError::Internal(other.to_string()),
    }
}

fn begin_session(
    agent: &Agent,
    id: SessionId,
    cli_session_id: Option<String>,
    kind: &LaunchKind<'_>,
    additions: OfficeAdditions,
    started_at: kernel::Timestamp,
) -> Session {
    let (continued_from, task_session_id) = match kind {
        LaunchKind::NewTask => (None, None),
        LaunchKind::Continue { from, .. } => (Some(from.id), from.task_session_id),
        LaunchKind::TaskSession {
            task_session_id, ..
        } => (None, Some(*task_session_id)),
    };
    let session = Session::begin(
        id,
        agent.id,
        cli_session_id,
        continued_from,
        additions,
        started_at,
    );
    match task_session_id {
        Some(task_session_id) => session.holding_task_session(task_session_id),
        None => session,
    }
}

#[cfg(test)]
#[path = "session_launcher.tests.rs"]
mod tests;
