// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use access_application::common::interfaces::AgentCallStore;
use agent_application::common::errors::TerminalHostError;
use agent_application::common::interfaces::Clock;
use agent_application::common::interfaces::TerminalHost;
use agent_application::common::models::{
    PrepareLaunch, PreparedLaunch, StartTerminal, StatusHooksRequest,
};
use agent_infrastructure::services::{claude_config_folder_in, plan_key_folder};
use kernel::AgentId;
use terminal_application::common::errors::TerminalRuntimeError;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_domain::errors::TerminalError;
use terminal_domain::services::{
    first_unsafe_batch_argument, first_unsafe_batch_character, is_batch_script,
};
use terminal_domain::value_objects::{OutputKey, TerminalSize};
use usage_application::common::models::ReasonRecord;
use usage_domain::NoReading;

use super::hook_sessions::HookSessions;
use super::person_input::PersonInput;
use super::sign_in_watch::SignInWatch;
use super::status_hook_files::{NOTE_SWITCHED_OFF, SETTINGS_OPTION, SessionPlace, StatusHookFiles};
use super::system_clock::SystemClock;
use super::terminal_events::TerminalEvents;
use super::terminal_launcher::{LaunchError, PrepareRequest, SpawnRequest, TerminalLauncher};
use super::typed_input::type_after_first_output;
use super::usage_service::{ClaudeFolders, UsageKind, UsageService, UsageSessionStart};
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
    /// Makes and removes the office settings file of each `claude` session
    /// (0024).
    hook_files: StatusHookFiles,
    /// Told when a session starts, so that its usage is read (0054).
    usage: UsageService,
    /// The sessions that were prepared for a `claude` CLI and have not
    /// started yet; the start tells a `claude` session from another CLI.
    claude_sessions: Mutex<HashSet<String>>,
}

/// What an agent session needs to call the office back: the store that
/// issues its credential and the helper that performs the call.
pub struct AgentCalls {
    pub store: Arc<dyn AgentCallStore>,
    pub helper: CallHelper,
    /// The office settings files and secrets of the status hooks (0024).
    pub hook_files: StatusHookFiles,
    /// The usage service that reads the usage of each session (0054).
    pub usage: UsageService,
}

/// How an agent finds the office again from inside its session.
#[derive(Debug, Clone)]
pub struct CallHelper {
    pub server_binary: String,
    pub server_file: String,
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
            hook_files: agent_calls.hook_files,
            usage: agent_calls.usage,
            claude_sessions: Mutex::default(),
        }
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
        let prepared = self
            .launcher
            .prepare(&PrepareRequest {
                program: request.program.clone(),
                working_folder: request.working_folder.clone(),
                additions,
            })
            .map_err(|error| failed(&error))?;
        let program = prepared.program.to_string_lossy().into_owned();
        let session_id = request.session_id.to_string();
        if request.status_hooks != StatusHooksRequest::Unsupported {
            self.claude_sessions
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(session_id.clone());
        }
        let known_config_folders = self.usage.known_plan_folders();
        let hooks = self.hook_files.plan(
            &request.status_hooks,
            &session_id,
            &program,
            &prepared.environment,
            &SessionPlace {
                server_binary: Path::new(&self.call_helper.server_binary),
                working_folder: &request.working_folder,
                known_config_folders: &known_config_folders,
            },
        );
        let takes_name_option = request.wants_name_option
            && self
                .hook_files
                .takes_name_option(&program, &prepared.environment);
        Ok(PreparedLaunch {
            is_batch_script: is_batch_script(&program),
            program,
            environment: prepared.environment,
            hook_arguments: hooks.arguments,
            hook_note: Some(hooks.note),
            takes_name_option,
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
        if let Some(character) = first_unsafe_batch_character(&prepared.program) {
            return Err(refused(&TerminalError::UnsafeBatchProgram { character }));
        }
        match first_unsafe_batch_argument(arguments) {
            Some((index, character)) => Err(refused(&TerminalError::UnsafeBatchArgument {
                index,
                character,
            })),
            None => Ok(()),
        }
    }

    fn start(&self, request: &StartTerminal) -> Result<(), TerminalHostError> {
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
        let is_claude = self.take_claude_session(request);
        let started_at = SystemClock.now();
        let mut hooks = self.activate_hooks(request);
        if let Err(error) = self.add_call_credential(request, &mut hooks.environment) {
            self.hook_files.end(request.agent_id);
            return Err(error);
        }
        let usage_kind = self.usage_kind(request, is_claude, &hooks);
        self.launcher
            .spawn_prepared(SpawnRequest {
                agent_id: request.agent_id,
                program: request.program.clone(),
                arguments: hooks.arguments,
                working_folder: request.working_folder.clone(),
                environment: hooks.environment,
                size,
                output_key,
            })
            .inspect_err(|_| {
                self.calls
                    .revoke_session(request.agent_id, &request.session_id.to_string());
                self.hook_files.end(request.agent_id);
            })
            .map_err(|error| match error {
                LaunchError::Runtime(TerminalRuntimeError::AlreadyRunning(_)) => {
                    TerminalHostError::AlreadyRunning
                }
                other => failed(&other),
            })?;
        self.usage.session_started(UsageSessionStart {
            session_id: request.session_id.to_string(),
            agent_id: request.agent_id,
            started_at,
            kind: usage_kind,
        });
        if let Some(watch) = &self.sign_in_watch {
            watch.start(
                request.agent_id,
                request.sign_in,
                request.typed_input.as_deref(),
            );
        }
        if let (Some(text), Some(events)) = (request.typed_input.clone(), first_output) {
            type_after_first_output(
                Arc::clone(&self.runtime),
                events,
                request.agent_id,
                text,
                self.log.clone(),
                self.person_input.clone(),
            );
        }
        let run = self.runtime.current_run(request.agent_id);
        self.person_input
            .wait_tracker()
            .session_started(request.agent_id, run);
        self.hook_sessions
            .session_started(request.agent_id, run, hooks.note);
        Ok(())
    }

    fn stop(&self, agent_id: AgentId, grace: Duration) -> Result<(), TerminalHostError> {
        self.runtime
            .stop(agent_id, grace)
            .map_err(|error| match error {
                TerminalRuntimeError::NotRunning(_) => TerminalHostError::NotRunning,
                other => TerminalHostError::Failed(other.to_string()),
            })
    }
}

/// What the spawn of one session gets of the office settings file (0024).
struct SpawnHooks {
    arguments: Vec<String>,
    environment: Vec<(String, String)>,
    /// The note that the hook state starts with.
    note: Option<String>,
    /// True when the office settings file was made, so the session has a
    /// source of usage readings.
    has_file: bool,
}

impl TerminalHostBridge {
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

    /// Whether the session was prepared for a `claude` CLI. A prepare that
    /// never reaches `start` leaves one session id here until the server
    /// stops.
    fn take_claude_session(&self, request: &StartTerminal) -> bool {
        self.claude_sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&request.session_id.to_string())
    }

    /// What the usage service gets of the session. It is sent only after the
    /// spawn succeeded, so a failed start leaves no usage row.
    fn usage_kind(
        &self,
        request: &StartTerminal,
        is_claude: bool,
        hooks: &SpawnHooks,
    ) -> UsageKind {
        let session_id = request.session_id.to_string();
        let folders = is_claude
            .then(|| claude_folders(request, &hooks.environment))
            .flatten();
        match (hooks.has_file, folders) {
            (true, Some(folders)) => UsageKind::Counted {
                folders,
                context_reason: self.hook_files.status_line_reason(&session_id),
            },
            (true, None) => no_source(None, NoReading::RecordUnreadable, None),
            (false, folders) if is_claude => {
                if hooks.note.as_deref() == Some(NOTE_SWITCHED_OFF) {
                    no_source(folders, NoReading::HookStatusOff, None)
                } else {
                    no_source(folders, NoReading::NoSettingsFile, hooks.note.clone())
                }
            }
            (false, _) => no_source(None, NoReading::CliUnsupported, None),
        }
    }

    /// Makes the file and the secret right before the spawn. A session whose
    /// file cannot be made runs without the option that names it.
    fn activate_hooks(&self, request: &StartTerminal) -> SpawnHooks {
        let mut hooks = SpawnHooks {
            arguments: request.arguments.clone(),
            environment: request.environment.clone(),
            note: request.hook_note.clone(),
            has_file: false,
        };
        if !request.has_hook_arguments {
            return hooks;
        }
        match self
            .hook_files
            .activate(request.agent_id, &request.session_id.to_string())
        {
            Ok(secret) => {
                hooks.environment.push(secret);
                hooks.has_file = true;
            }
            Err(reason) => {
                remove_settings_arguments(&mut hooks.arguments);
                hooks.note = Some(reason);
            }
        }
        hooks
    }
}

/// The plan folder of a `claude` session and the folder it runs in; `None`
/// when no configuration folder can be named.
fn claude_folders(
    request: &StartTerminal,
    environment: &[(String, String)],
) -> Option<ClaudeFolders> {
    let config_folder = claude_config_folder_in(environment, &request.working_folder)?;
    Some(ClaudeFolders {
        plan_folder: plan_key_folder(&config_folder),
        working_folder: request.working_folder.clone(),
    })
}

fn no_source(
    folders: Option<ClaudeFolders>,
    reason: NoReading,
    detail: Option<String>,
) -> UsageKind {
    UsageKind::NoSource {
        folders,
        reason: ReasonRecord {
            code: reason,
            detail,
        },
    }
}

/// Removes the last `--settings <file>` pair, the one that the office added.
fn remove_settings_arguments(arguments: &mut Vec<String>) {
    if let Some(position) = arguments
        .iter()
        .rposition(|argument| argument == SETTINGS_OPTION)
    {
        let end = (position + 2).min(arguments.len());
        arguments.drain(position..end);
    }
}

fn refused(error: &TerminalError) -> TerminalHostError {
    TerminalHostError::Refused(error.to_string())
}
