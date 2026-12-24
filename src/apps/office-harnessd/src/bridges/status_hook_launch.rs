// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use access_application::common::interfaces::HookSecretStore;
use agent_application::common::hook_options_gate::{
    HOOK_STATUS_OFF_REASON, SETTINGS_UNREADABLE_REASON, StatusOptionsOffer,
};
use agent_application::common::interfaces::SettingsStore;
use agent_application::common::models::{CliVersion, StatusHookStyle, StatusHooksRequest};
use kernel::AgentId;
use wire::HOOK_PATH_PREFIX;

use super::status_hook_files::StatusHookFiles;
use crate::bootstrap::ServerLog;

/// The environment variable that carries the session secret to the hooks of
/// the CLI. Nothing the office writes holds the secret (0024 D3).
pub const HOOK_SECRET_VARIABLE: &str = "OFFICE_HARNESS_HOOK_SECRET";

/// The environment variable that carries the address of the office's
/// listener, with the session id, to the hooks of a CLI with run options
/// (0057 D6).
pub const HOOK_URL_VARIABLE: &str = "OFFICE_HARNESS_HOOK_URL";

/// The option that carries the status hooks of a CLI with run options.
pub const CONFIG_OPTION: &str = "-c";

const NOTE_NO_HOOKS: &str = "this CLI has no status hooks";
const NOTE_SWITCHED_OFF: &str = HOOK_STATUS_OFF_REASON;
const NOTE_NOT_LISTENING: &str = "the office was not listening yet";
const NOTE_SETTINGS_UNREADABLE: &str = SETTINGS_UNREADABLE_REASON;
const NOTE_OLD_VERSION: &str = "the CLI version does not support status hooks";
const NOTE_FILE_FAILED: &str = "the office settings file could not be written";
const NOTE_SECRET_FAILED: &str = "the session secret could not be made";
pub(super) const NOTE_FIRST_REPORT: &str = "no report has arrived yet";

/// What `plan` decided for one session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookPlan {
    /// The arguments that bring the status hooks to the CLI, empty for a
    /// session that gets none.
    pub arguments: Vec<String>,
    /// Why the session is estimated, until its first report arrives.
    pub note: String,
}

impl HookPlan {
    fn none(note: impl Into<String>) -> Self {
        Self {
            arguments: Vec::new(),
            note: note.into(),
        }
    }
}

/// The launch lifecycle of the status hooks (0024 D3, D13; 0057 D6): the
/// listener's port, the secret of each running session, and what each
/// session got, so that its end takes back exactly that. The `claude` file
/// text lives in `StatusHookFiles` and the `codex` option in
/// `status_hook_options`. Clones share one record.
#[derive(Clone)]
pub struct StatusHookLaunch {
    inner: Arc<Inner>,
}

struct Inner {
    files: StatusHookFiles,
    secrets: Arc<dyn HookSecretStore>,
    settings: Arc<dyn SettingsStore>,
    log: ServerLog,
    /// What the host offers a CLI with run options.
    option_offer: StatusOptionsOffer,
    /// The port of the server's listener, known once it is bound.
    port: OnceLock<u16>,
    /// What each running agent's session got.
    sessions: Mutex<HashMap<AgentId, ActiveSession>>,
}

struct ActiveSession {
    session_id: String,
    style: StatusHookStyle,
}

impl StatusHookLaunch {
    #[must_use]
    pub fn new(
        files: StatusHookFiles,
        secrets: Arc<dyn HookSecretStore>,
        settings: Arc<dyn SettingsStore>,
        log: ServerLog,
        option_offer: StatusOptionsOffer,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                files,
                secrets,
                settings,
                log,
                option_offer,
                port: OnceLock::new(),
                sessions: Mutex::default(),
            }),
        }
    }

    /// A launch over default settings and a fresh secret store, for the tests
    /// of the bridges that only need something to end.
    #[cfg(test)]
    pub(crate) fn for_tests(folder: std::path::PathBuf, log: ServerLog) -> Self {
        struct DefaultSettings;
        impl SettingsStore for DefaultSettings {
            fn load(
                &self,
            ) -> Result<
                agent_domain::value_objects::Settings,
                agent_application::common::errors::PortError,
            > {
                Ok(agent_domain::value_objects::Settings::default())
            }
            fn save(
                &self,
                _settings: &agent_domain::value_objects::Settings,
            ) -> Result<(), agent_application::common::errors::PortError> {
                Ok(())
            }
        }
        Self::new(
            StatusHookFiles::new(
                folder,
                log.clone(),
                agent_infrastructure::services::HelperLaunch::unhidden_for_tests(),
            ),
            Arc::new(access_infrastructure::services::MemoryHookSecretStore::new().expect("store")),
            Arc::new(DefaultSettings),
            log,
            StatusOptionsOffer::Unavailable(String::new()),
        )
    }

    /// Tells the launch where the listener is. The first port stays.
    pub fn set_port(&self, port: u16) {
        let _ = self.inner.port.set(port);
    }

    /// Decides whether the session of `session_id` gets status hooks, and
    /// names its arguments. Nothing is written or issued yet: that happens
    /// right before the spawn, so a start that never runs leaves nothing
    /// behind.
    #[must_use]
    pub fn plan(
        &self,
        request: &StatusHooksRequest,
        session_id: &str,
        program: &str,
        environment: &[(String, String)],
    ) -> HookPlan {
        let style = match request {
            StatusHooksRequest::Unsupported => return HookPlan::none(NOTE_NO_HOOKS),
            StatusHooksRequest::Refused(reason) => return HookPlan::none(reason.clone()),
            StatusHooksRequest::Wanted(style) => *style,
        };
        if let Some(note) = self.switched_off_reason() {
            return HookPlan::none(note);
        }
        if self.inner.port.get().is_none() {
            return HookPlan::none(NOTE_NOT_LISTENING);
        }
        match style {
            StatusHookStyle::SettingsFile => {
                self.plan_settings_file(session_id, program, environment)
            }
            StatusHookStyle::RunOptions => self.plan_run_options(),
            StatusHookStyle::None => HookPlan::none(NOTE_NO_HOOKS),
        }
    }

    fn plan_settings_file(
        &self,
        session_id: &str,
        program: &str,
        environment: &[(String, String)],
    ) -> HookPlan {
        if !self.inner.files.supports_hooks(program, environment) {
            return HookPlan::none(NOTE_OLD_VERSION);
        }
        HookPlan {
            arguments: self.inner.files.arguments_for(session_id),
            note: NOTE_FIRST_REPORT.to_owned(),
        }
    }

    fn plan_run_options(&self) -> HookPlan {
        match &self.inner.option_offer {
            StatusOptionsOffer::Value(value) => HookPlan {
                arguments: run_options_arguments(value),
                note: NOTE_FIRST_REPORT.to_owned(),
            },
            StatusOptionsOffer::Unavailable(reason) => HookPlan::none(reason.clone()),
        }
    }

    /// The arguments that `plan` added to a start of `session_id`, so that a
    /// failed activation takes back exactly those and nothing of the
    /// person's.
    #[must_use]
    pub fn arguments_added(&self, style: StatusHookStyle, session_id: &str) -> Vec<String> {
        match (style, &self.inner.option_offer) {
            (StatusHookStyle::SettingsFile, _) => self.inner.files.arguments_for(session_id),
            (StatusHookStyle::RunOptions, StatusOptionsOffer::Value(value)) => {
                run_options_arguments(value)
            }
            _ => Vec::new(),
        }
    }

    /// What this system offers a CLI with run options: the one source for
    /// the gate that checks it and the plan that adds it.
    #[must_use]
    pub fn option_offer(&self) -> StatusOptionsOffer {
        self.inner.option_offer.clone()
    }

    /// Why the status reports are off for a start: the hook status setting
    /// is off or cannot be read. `None` when they are on.
    #[must_use]
    pub fn switched_off_reason(&self) -> Option<String> {
        match self.inner.settings.load() {
            Ok(settings) if !settings.hook_status => Some(NOTE_SWITCHED_OFF.to_owned()),
            Ok(_) => None,
            Err(error) => {
                self.inner
                    .log
                    .error(&format!("the status hook setting cannot be read: {error}"));
                Some(NOTE_SETTINGS_UNREADABLE.to_owned())
            }
        }
    }

    /// Issues the secret of `session_id` for the agent, and for a CLI with a
    /// settings file writes that file. Returns the environment values for
    /// the spawn, or the reason that the session runs without hooks.
    ///
    /// # Errors
    /// The note for the agent's details when the secret or the file cannot
    /// be made.
    pub fn activate(
        &self,
        agent_id: AgentId,
        session_id: &str,
        style: StatusHookStyle,
    ) -> Result<Vec<(String, String)>, String> {
        if style == StatusHookStyle::None {
            return Ok(Vec::new());
        }
        let Some(port) = self.inner.port.get().copied() else {
            return Err(NOTE_NOT_LISTENING.to_owned());
        };
        // A new session replaces the secret and file of the agent's earlier one.
        self.end(agent_id);
        let secret = self
            .inner
            .secrets
            .issue(agent_id, session_id)
            .map_err(|error| {
                self.inner
                    .log
                    .error(&format!("a hook secret cannot be made: {error}"));
                secret_failed_note(style).to_owned()
            })?;
        let mut environment = vec![(
            HOOK_SECRET_VARIABLE.to_owned(),
            secret.expose_secret().to_owned(),
        )];
        match style {
            StatusHookStyle::SettingsFile => self.write_settings_file(session_id, port)?,
            StatusHookStyle::RunOptions => environment.push((
                HOOK_URL_VARIABLE.to_owned(),
                format!("http://127.0.0.1:{port}{HOOK_PATH_PREFIX}{session_id}"),
            )),
            StatusHookStyle::None => {}
        }
        self.sessions().insert(
            agent_id,
            ActiveSession {
                session_id: session_id.to_owned(),
                style,
            },
        );
        Ok(environment)
    }

    fn write_settings_file(&self, session_id: &str, port: u16) -> Result<(), String> {
        self.inner
            .files
            .write_file(session_id, port)
            .map_err(|error| {
                self.inner.secrets.revoke_session(session_id);
                self.inner.log.error(&format!(
                    "the office settings file of a session cannot be written: {error}"
                ));
                NOTE_FILE_FAILED.to_owned()
            })
    }

    /// The session whose hooks post the agent's reports, while it runs with
    /// hooks.
    #[must_use]
    pub fn session_of(&self, agent_id: AgentId) -> Option<String> {
        self.sessions()
            .get(&agent_id)
            .map(|session| session.session_id.clone())
    }

    /// The agent's session ends, or never ran: its secret goes, and so does
    /// its settings file, if it had one.
    pub fn end(&self, agent_id: AgentId) {
        self.inner.secrets.revoke_agent(agent_id);
        let Some(session) = self.sessions().remove(&agent_id) else {
            return;
        };
        if session.style == StatusHookStyle::SettingsFile {
            self.inner.files.remove_file_of(&session.session_id);
        }
    }

    /// The agent is about to stop: its secret goes at once. Its settings file
    /// stays until `end`, because the CLI still runs.
    pub fn revoke(&self, agent_id: AgentId) {
        self.inner.secrets.revoke_agent(agent_id);
    }

    /// Ends the session of each agent that does not run.
    pub fn end_sessions_that_ended(&self, is_running: impl Fn(AgentId) -> bool) {
        let agents: Vec<AgentId> = self.sessions().keys().copied().collect();
        for agent_id in agents.into_iter().filter(|agent_id| !is_running(*agent_id)) {
            self.end(agent_id);
        }
    }

    /// The server stops: every session ends, so every secret and file goes
    /// (0024/FR-010).
    pub fn end_all(&self) {
        let agents: Vec<AgentId> = self.sessions().keys().copied().collect();
        for agent_id in agents {
            self.end(agent_id);
        }
        self.inner.files.sweep_stale();
    }

    /// Deletes every office settings file in the folder (0024/FR-010).
    pub fn sweep_stale(&self) {
        self.inner.files.sweep_stale();
    }

    /// Whether `program` takes the session name as a start option (0052 D2).
    #[must_use]
    pub fn takes_name_option(&self, program: &str, environment: &[(String, String)]) -> bool {
        self.inner.files.takes_name_option(program, environment)
    }

    /// Whether `program` answers `minimum` or a later version, for a setting
    /// that a start would pass (0106/FR-003).
    #[must_use]
    pub fn version_at_least(
        &self,
        program: &str,
        environment: &[(String, String)],
        minimum: CliVersion,
    ) -> bool {
        self.inner
            .files
            .version_at_least(program, environment, minimum)
    }

    fn sessions(&self) -> MutexGuard<'_, HashMap<AgentId, ActiveSession>> {
        self.inner
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn run_options_arguments(value: &str) -> Vec<String> {
    vec![CONFIG_OPTION.to_owned(), value.to_owned()]
}

/// The note when no secret could be made. A CLI with a settings file keeps
/// the note of the file that goes with it (0024).
const fn secret_failed_note(style: StatusHookStyle) -> &'static str {
    match style {
        StatusHookStyle::RunOptions => NOTE_SECRET_FAILED,
        StatusHookStyle::SettingsFile | StatusHookStyle::None => NOTE_FILE_FAILED,
    }
}

#[cfg(test)]
#[path = "status_hook_launch.tests.rs"]
mod tests;
