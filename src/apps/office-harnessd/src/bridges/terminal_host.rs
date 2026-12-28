// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::time::{Duration, Instant};

use access_application::common::interfaces::AgentCallStore;
use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::errors::TerminalHostError;
use agent_application::common::interfaces::TerminalHost;
use agent_application::common::models::{
    PrepareLaunch, PreparedLaunch, StartTerminal, StatusHookStyle,
};
use agent_domain::services::{BriefingKind, briefing_kind, program_stem};
use agent_domain::value_objects::SessionId;
use kernel::AgentId;
use terminal_application::common::errors::TerminalRuntimeError;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_domain::errors::TerminalError;
use terminal_domain::services::{BatchRefusal, first_batch_refusal, is_batch_script};
use terminal_domain::value_objects::{OutputKey, TerminalSize};
use tokio::sync::broadcast::Receiver;

use super::call_folder::CallFolder;
use super::hook_sessions::{HelperAsks, HookSessions, SessionStart, StatusChannel};
use super::instructions_files::InstructionsFiles;
use super::pending_retries::{PendingRetries, SpawnedRun};
use super::person_input::PersonInput;
use super::program_status_plan::{
    PROGRAM_STATUS_VARIABLE, ProgramStatusInputs, ProgramStatusPlan, REPORTS_ON,
};
use super::session_confinement::SessionConfinement;
use super::sign_in_watch::SignInWatch;
use super::status_hook_launch::{NOTE_FIRST_REPORT, StatusHookLaunch};
use super::terminal_events::AgentTerminalEvent;
use super::terminal_events::TerminalEvents;
use super::terminal_launcher::{LaunchError, PrepareRequest, SpawnRequest, TerminalLauncher};
use super::typed_input::{
    PiPromptServices, is_pi_program, type_after_first_output, type_startup_prompt_of_pi,
};
use crate::bootstrap::ServerLog;

/// The size of a terminal until the first client attaches and resizes it.
const DEFAULT_COLUMNS: u16 = 120;
const DEFAULT_ROWS: u16 = 30;

/// The agent module's `TerminalHost`, backed by the terminal module. It
/// names no agent type to the terminal and no terminal type to the agent.
pub struct TerminalHostBridge {
    launcher: TerminalLauncher,
    runtime: Arc<dyn TerminalRuntime>,
    events: TerminalEvents,
    log: ServerLog,
    /// Where each agent's call credential is issued (0002).
    calls: Arc<dyn AgentCallStore>,
    /// The two values that tell an agent how to call the office back: the
    /// server binary and the file that names its port.
    call_helper: CallHelper,
    /// Told when a startup prompt waits for the person (0012 A11).
    person_input: PersonInput,
    /// Watches each new session for the CLI's sign-in screen (0019).
    sign_in_watch: Option<SignInWatch>,
    /// Told when a session starts, so that it is estimated until its first
    /// report (0024).
    hook_sessions: HookSessions,
    /// Makes the secret, and for `claude` the settings file, of each session
    /// with status hooks, and takes them back at its end (0024, 0057).
    hook_launch: StatusHookLaunch,
    /// The file of each session that takes its briefing from one (0106).
    instructions: InstructionsFiles,
    confinement: Arc<SessionConfinement>,
    /// The runs with the status options, the stop marks, and the starts
    /// that wait for their retry without the options (0057 D11).
    pending_retries: PendingRetries,
}

/// What an agent session needs to call the office back: the store that
/// issues its credential and the helper that performs the call.
pub struct AgentCalls {
    pub store: Arc<dyn AgentCallStore>,
    pub helper: CallHelper,
    /// The secrets and settings files of the status hooks (0024, 0057).
    pub hook_launch: StatusHookLaunch,
    pub instructions: InstructionsFiles,
    /// The gate of the briefing texts, which `instructions` holds too.
    pub briefing_texts: BriefingTextGate,
    /// The shim that hides the private files from a session (0080).
    pub confinement: Arc<SessionConfinement>,
}

/// How an agent finds the office again from inside its session.
#[derive(Clone)]
pub struct CallHelper {
    pub server_binary: String,
    pub server_file: String,
    /// The folder in which a `claude` session finds the helper by its name.
    pub call_folder: Arc<CallFolder>,
}

/// The environment names of the call credential (contract, Environment).
pub const AGENT_TOKEN_VARIABLE: &str = "OFFICE_HARNESS_AGENT_TOKEN";
pub const CLI_VARIABLE: &str = "OFFICE_HARNESS_CLI";
pub const SERVER_FILE_VARIABLE: &str = "OFFICE_HARNESS_SERVER_FILE";

impl TerminalHostBridge {
    #[must_use]
    pub fn new(
        launcher: TerminalLauncher,
        runtime: Arc<dyn TerminalRuntime>,
        events: TerminalEvents,
        log: ServerLog,
        agent_calls: AgentCalls,
    ) -> Self {
        Self {
            launcher,
            runtime,
            events,
            log,
            calls: agent_calls.store,
            call_helper: agent_calls.helper,
            person_input: PersonInput::default(),
            sign_in_watch: None,
            hook_sessions: HookSessions::default(),
            hook_launch: agent_calls.hook_launch,
            instructions: agent_calls.instructions,
            confinement: agent_calls.confinement,
            pending_retries: PendingRetries::default(),
        }
    }

    /// Shares the record of the retries without the status options (0057
    /// D11) with the status bridge and the agent gateway.
    #[must_use]
    pub fn with_pending_retries(mut self, pending_retries: PendingRetries) -> Self {
        self.pending_retries = pending_retries;
        self
    }

    /// Watches the first seconds of each new session for the CLI's sign-in
    /// screen (0019/FR-005).
    #[must_use]
    pub fn with_sign_in_watch(mut self, watch: SignInWatch) -> Self {
        self.sign_in_watch = Some(watch);
        self
    }

    /// Shares the record of what the reports of each session say (0024).
    #[must_use]
    pub fn with_hook_sessions(mut self, hook_sessions: HookSessions) -> Self {
        self.hook_sessions = hook_sessions;
        self
    }

    /// Shares the record that a pasted startup prompt waits for the person,
    /// so directives hold back until the person types (0012 A11).
    #[must_use]
    pub fn with_person_input(mut self, person_input: PersonInput) -> Self {
        self.person_input = person_input;
        self
    }
}

fn failed(error: &dyn std::fmt::Display) -> TerminalHostError {
    TerminalHostError::Failed(error.to_string())
}

impl TerminalHost for TerminalHostBridge {
    fn prepare(&self, request: &PrepareLaunch) -> Result<PreparedLaunch, TerminalHostError> {
        // The call credential is issued at the spawn (`start`), not here: a
        // launch that is prepared and then dropped must leave the running
        // session's credential in force, and the helper processes that run
        // in the prepared place never get it.
        let mut additions = request.environment_additions.clone();
        additions.push((
            CLI_VARIABLE.to_owned(),
            self.call_helper.server_binary.clone(),
        ));
        additions.push((
            SERVER_FILE_VARIABLE.to_owned(),
            self.call_helper.server_file.clone(),
        ));
        let mut prepared = self
            .launcher
            .prepare(&PrepareRequest {
                program: request.program.clone(),
                working_folder: request.working_folder.clone(),
                additions,
            })
            .map_err(|error| failed(&error))?;
        if briefing_kind(&request.program) == Some(BriefingKind::Claude) {
            self.call_helper
                .call_folder
                .put_on_path(&mut prepared.environment);
        }
        let program = prepared.program.to_string_lossy().into_owned();
        let hooks = self.hook_launch.plan(
            &request.status_hooks,
            &request.session_id.to_string(),
            &program,
            &prepared.environment,
        );
        let takes_name_option = request.wants_name_option
            && self
                .hook_launch
                .takes_name_option(&program, &prepared.environment);
        let takes_setting = request.setting_version.is_some_and(|minimum| {
            self.hook_launch
                .version_at_least(&program, &prepared.environment, minimum)
        });
        Ok(PreparedLaunch {
            is_batch_script: is_batch_script(&program),
            program,
            environment: prepared.environment,
            hook_arguments: hooks.arguments,
            hook_note: Some(hooks.note),
            takes_name_option,
            takes_setting,
            instructions_file: self.instructions.path_of(&request.session_id.to_string()),
        })
    }

    fn validate_arguments(
        &self,
        prepared: &PreparedLaunch,
        arguments: &[String],
    ) -> Result<(), TerminalHostError> {
        if !prepared.is_batch_script {
            return Ok(());
        }
        match first_batch_refusal(&prepared.program, arguments) {
            Some(BatchRefusal::Program { character }) => {
                Err(refused(&TerminalError::UnsafeBatchProgram { character }))
            }
            Some(BatchRefusal::Argument { index, character }) => {
                Err(refused(&TerminalError::UnsafeBatchArgument {
                    index,
                    character,
                }))
            }
            None => Ok(()),
        }
    }

    fn write_instructions(
        &self,
        agent_id: AgentId,
        session_id: SessionId,
        text: &str,
    ) -> Result<(), TerminalHostError> {
        self.instructions
            .write(agent_id, &session_id.to_string(), text)
            .map_err(|error| failed(&error))
    }

    fn remove_instructions(&self, agent_id: AgentId) {
        self.instructions.end(agent_id);
    }

    fn start(&self, request: &StartTerminal) -> Result<(), TerminalHostError> {
        self.start_session(request)
            .inspect_err(|_| self.instructions.end(request.agent_id))
    }

    fn stop(&self, agent_id: AgentId, grace: Duration) -> Result<(), TerminalHostError> {
        // Each stop but the end of a run at its sign-in screen, which marks
        // that run itself, passes here, so the exit of the run is never taken
        // for a start that `codex` refused (0057 D11).
        if let Some(run) = self.runtime.current_run(agent_id) {
            self.pending_retries.mark_stop(agent_id, run);
        }
        // Before the child ends, so a process that outlives it cannot act for
        // the agent. The stop sets the status itself and needs no last report.
        self.calls.revoke_agent(agent_id);
        self.hook_launch.revoke(agent_id);
        self.runtime
            .stop(agent_id, grace)
            .map_err(|error| match error {
                TerminalRuntimeError::NotRunning(_) => TerminalHostError::NotRunning,
                other => TerminalHostError::Failed(other.to_string()),
            })
    }

    fn take_pending_retry(&self, agent_id: AgentId) -> bool {
        self.pending_retries.take(agent_id).is_some()
    }
}

/// What the spawn of one session gets of the office settings file (0024).
struct SpawnHooks {
    arguments: Vec<String>,
    environment: Vec<(String, String)>,
    /// The reason that the hook state starts with.
    reason: Option<String>,
    /// Where the reports of the run come from.
    channel: StatusChannel,
    /// The run got the status options on its command line.
    has_run_options: bool,
}

impl TerminalHostBridge {
    fn start_session(&self, request: &StartTerminal) -> Result<(), TerminalHostError> {
        let size = TerminalSize::new(DEFAULT_COLUMNS, DEFAULT_ROWS).map_err(|e| failed(&e))?;
        // The session's output file is named by its id.
        let output_key =
            OutputKey::parse(&request.session_id.to_string()).map_err(|e| failed(&e))?;
        // A new session has an empty input line: nothing a person or the
        // office typed into an earlier one holds its directives (0012).
        self.person_input.session_started(request.agent_id);
        // Subscribed before the start, so the first output is not missed.
        let first_output = request
            .typed_input
            .as_ref()
            .map(|_| self.events.subscribe());
        let mut hooks = spawn_hooks(&self.hook_launch, request);
        self.plan_program_status(request, &mut hooks);
        if let Err(error) = self.add_call_credential(request, &mut hooks.environment) {
            self.hook_launch.end(request.agent_id);
            return Err(error);
        }
        let launch = self.confinement.launch(
            &request.session_id.to_string(),
            &request.program,
            hooks.arguments,
            self.instructions
                .file_of_start(request.agent_id, &request.session_id.to_string())
                .as_deref(),
        );
        self.launcher
            .spawn_prepared(SpawnRequest {
                agent_id: request.agent_id,
                program: launch.program.clone(),
                arguments: launch.arguments.clone(),
                working_folder: request.working_folder.clone(),
                environment: hooks.environment,
                size,
                output_key,
                scan_program_status: hooks.channel == StatusChannel::ProgramStatus,
            })
            .inspect_err(|_| {
                self.calls
                    .revoke_session(request.agent_id, &request.session_id.to_string());
                self.hook_launch.end(request.agent_id);
            })
            .map_err(|error| match error {
                LaunchError::Runtime(TerminalRuntimeError::AlreadyRunning(_)) => {
                    TerminalHostError::AlreadyRunning
                }
                other => failed(&other),
            })?;
        let spawned_at = Instant::now();
        self.confinement
            .started(request.agent_id, launch, request.works_outside_session);
        if let Some(watch) = &self.sign_in_watch {
            watch.start(
                request.agent_id,
                request.sign_in,
                request
                    .arguments
                    .iter()
                    .chain(&request.typed_input)
                    .map(String::as_str),
            );
        }
        let run = self.runtime.current_run(request.agent_id);
        self.person_input
            .wait_tracker()
            .session_started(request.agent_id, run);
        self.hook_sessions.session_started_on(
            request.agent_id,
            run,
            SessionStart {
                channel: hooks.channel,
                reason: hooks.reason,
                note: request.session_note.clone(),
            },
        );
        if matches!(hooks.channel, StatusChannel::Hooks { .. }) {
            self.hook_sessions
                .bind_hook_session(request.agent_id, &request.session_id.to_string());
        }
        if let Some(run) = run {
            self.pending_retries.run_started(
                request.agent_id,
                SpawnedRun {
                    run,
                    session_id: request.session_id,
                    spawned_at,
                    has_status_options: hooks.has_run_options,
                },
            );
        }
        // After the session record exists, so that the question hold of a Pi
        // run is read from its first moment. A start holds the status order,
        // so the status bridge applies no event of this run before then.
        if let (Some(text), Some(events)) = (request.typed_input.clone(), first_output) {
            self.type_startup_prompt(request, events, text);
        }
        Ok(())
    }

    /// Types the startup prompt: a Pi agent waits for its questions to be
    /// answered (0053 D9), every other agent pastes at the first output.
    fn type_startup_prompt(
        &self,
        request: &StartTerminal,
        events: Receiver<AgentTerminalEvent>,
        text: String,
    ) {
        if is_pi_program(program_stem(&request.program).as_deref()) {
            type_startup_prompt_of_pi(
                PiPromptServices {
                    runtime: Arc::clone(&self.runtime),
                    hooks: self.hook_sessions.clone(),
                    person_input: self.person_input.clone(),
                    log: self.log.clone(),
                },
                events,
                request.agent_id,
                text,
            );
            return;
        }
        type_after_first_output(
            Arc::clone(&self.runtime),
            events,
            request.agent_id,
            text,
            self.log.clone(),
            self.person_input.clone(),
        );
    }

    /// Issues the session's call credential right before the spawn and puts
    /// it in the spawn environment only. A new session gets a new
    /// credential, so the one of an earlier session never works again.
    fn add_call_credential(
        &self,
        request: &StartTerminal,
        environment: &mut Vec<(String, String)>,
    ) -> Result<(), TerminalHostError> {
        let credential = self
            .calls
            .issue(request.agent_id, &request.session_id.to_string())
            .map_err(|error| failed(&error))?;
        environment.retain(|(name, _)| name != AGENT_TOKEN_VARIABLE);
        environment.push((
            AGENT_TOKEN_VARIABLE.to_owned(),
            format!("{}:{}", request.agent_id, credential.token.expose_secret()),
        ));
        Ok(())
    }

    /// Decides the status channel of a CLI that reports its own status
    /// (0053 D7): the one environment value that turns the reports on is
    /// the only change to the child's environment.
    fn plan_program_status(&self, request: &StartTerminal, hooks: &mut SpawnHooks) {
        if !request.reports_program_status {
            return;
        }
        let plan = ProgramStatusPlan::decide(&ProgramStatusInputs {
            switched_off: self.hook_launch.switched_off_reason(),
            environment: &hooks.environment,
            without_terminal_interface: request.without_terminal_interface,
        });
        match plan {
            ProgramStatusPlan::Reporting { add_variable } => {
                if add_variable {
                    hooks
                        .environment
                        .push((PROGRAM_STATUS_VARIABLE.to_owned(), REPORTS_ON.to_owned()));
                }
                hooks.channel = StatusChannel::ProgramStatus;
                hooks.reason = Some(NOTE_FIRST_REPORT.to_owned());
            }
            ProgramStatusPlan::Estimated(reason) => hooks.reason = Some(reason),
        }
    }
}

/// Makes the secret, and for `claude` the file, right before the spawn. A
/// session whose secret or file cannot be made runs without the arguments
/// that the office added, and says why.
fn spawn_hooks(launch: &StatusHookLaunch, request: &StartTerminal) -> SpawnHooks {
    // Every start ends what the earlier run of the agent had, also one that
    // gets no hooks: the exit of that run is dropped when a start replaced it.
    launch.end(request.agent_id);
    let mut hooks = SpawnHooks {
        arguments: request.arguments.clone(),
        environment: request.environment.clone(),
        reason: request.hook_note.clone(),
        channel: StatusChannel::None,
        has_run_options: false,
    };
    if request.hook_style == StatusHookStyle::None {
        return hooks;
    }
    let session_id = request.session_id.to_string();
    match launch.activate(request.agent_id, &session_id, request.hook_style) {
        Ok(environment) => {
            hooks.environment.extend(environment);
            hooks.channel = StatusChannel::Hooks {
                helper_asks: helper_asks_of(request.hook_style),
            };
            hooks.has_run_options = request.hook_style == StatusHookStyle::RunOptions;
        }
        Err(reason) => {
            let added = launch.arguments_added(request.hook_style, &session_id);
            remove_hook_arguments(&mut hooks.arguments, &added);
            hooks.reason = Some(reason);
        }
    }
    hooks
}

/// A CLI with run options reports the permission asks of its helper
/// sub-agents too, as its own (0057 D9); a CLI with a settings file does not.
const fn helper_asks_of(style: StatusHookStyle) -> HelperAsks {
    match style {
        StatusHookStyle::RunOptions => HelperAsks::Counted,
        StatusHookStyle::SettingsFile | StatusHookStyle::None => HelperAsks::Ignored,
    }
}

/// Removes the last occurrence of `added`, the arguments that the office put
/// at the end of the command. Arguments of the person that look the same are
/// never the last occurrence, because the office's come after them.
fn remove_hook_arguments(arguments: &mut Vec<String>, added: &[String]) {
    if added.is_empty() {
        return;
    }
    if let Some(position) = arguments
        .windows(added.len())
        .rposition(|window| window == added)
    {
        arguments.drain(position..position + added.len());
    }
}

fn refused(error: &TerminalError) -> TerminalHostError {
    TerminalHostError::Refused(error.to_string())
}

#[cfg(test)]
#[path = "terminal_host.tests.rs"]
mod tests;
