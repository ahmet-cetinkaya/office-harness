// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use access_application::common::interfaces::HookSecretStore;
use agent_application::common::hook_options_gate::{
    HOOK_STATUS_OFF_REASON, SETTINGS_UNREADABLE_REASON,
};
use agent_application::common::interfaces::SettingsStore;
use agent_application::common::models::StatusHooksRequest;
use agent_domain::services::program_stem;
use kernel::AgentId;
use serde_json::{Value, json};
use wire::HOOK_PATH_PREFIX;

use crate::bootstrap::ServerLog;

/// The environment variable that carries the session secret to the hooks of
/// the CLI. The settings file holds no secret (0024 D3).
pub const HOOK_SECRET_VARIABLE: &str = "OFFICE_HARNESS_HOOK_SECRET";

/// The option that names the office settings file.
pub const SETTINGS_OPTION: &str = "--settings";

/// The first version of `claude` known to have `http` hooks (0024 D5).
const MIN_HOOK_VERSION: [u32; 3] = [2, 1, 295];

/// The first version of `claude` that takes `--name` (0052 D2). It is older
/// than `MIN_HOOK_VERSION`, so a program with hooks takes it too.
const MIN_NAME_VERSION: [u32; 3] = [2, 1, 76];

/// The program stem of `pi`, whose own minimum version `CliVersionGate`
/// enforces, so the `claude` name probe does not apply to it (0053 D10).
const PI_PROGRAM_STEM: &str = "pi";

/// How long `<program> --version` may run.
const VERSION_PROBE_LIMIT: Duration = Duration::from_secs(5);
const VERSION_PROBE_POLL: Duration = Duration::from_millis(25);
/// How long a program that did not answer in time is not asked again, so a
/// hanging program delays one start, not every start.
const SLOW_PROGRAM_PAUSE: Duration = Duration::from_secs(60);

/// The longest one report may delay the CLI (0024/FR-006).
const HOOK_TIMEOUT_SECONDS: u32 = 2;

/// The events of the CLI whose reports the server maps to its event kinds.
const HOOK_EVENTS: [&str; 6] = [
    "UserPromptSubmit",
    "Stop",
    "StopFailure",
    "PermissionRequest",
    "PreCompact",
    "PostCompact",
];

const SETTINGS_FILE_EXTENSION: &str = "json";

const NOTE_NO_HOOKS: &str = "this CLI has no status hooks";
const NOTE_SWITCHED_OFF: &str = HOOK_STATUS_OFF_REASON;
const NOTE_NOT_LISTENING: &str = "the office was not listening yet";
const NOTE_SETTINGS_UNREADABLE: &str = SETTINGS_UNREADABLE_REASON;
const NOTE_OLD_VERSION: &str = "the CLI version does not support status hooks";
const NOTE_FILE_FAILED: &str = "the office settings file could not be written";
pub(super) const NOTE_FIRST_REPORT: &str = "no report has arrived yet";

/// What `plan` decided for one session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookPlan {
    /// The arguments that name the office settings file, empty for a session
    /// that gets none.
    pub arguments: Vec<String>,
    /// Why the session is estimated, until its first report arrives.
    pub note: String,
}

/// The office settings files of the `claude` sessions and the secrets that
/// go with them (0024 D3, D13). A file and its secret live from the spawn of
/// a session to its end. Clones share one record.
#[derive(Clone)]
pub struct StatusHookFiles {
    inner: Arc<Inner>,
}

struct Inner {
    folder: PathBuf,
    secrets: Arc<dyn HookSecretStore>,
    settings: Arc<dyn SettingsStore>,
    log: ServerLog,
    /// The port of the server's listener, known once it is bound.
    port: OnceLock<u16>,
    /// The programs that answered a version with hooks, for the server's
    /// life. A failed probe, or a version without hooks, is not kept, so the
    /// next start asks again and sees an update. A probe that timed out is
    /// asked again after `SLOW_PROGRAM_PAUSE`.
    hook_programs: Mutex<HashSet<String>>,
    /// When each program last timed out, so it is not asked again for a while.
    slow_programs: Mutex<HashMap<String, Instant>>,
    /// The session whose file each running agent has.
    sessions: Mutex<HashMap<AgentId, String>>,
}

impl StatusHookFiles {
    #[must_use]
    pub fn new(
        folder: PathBuf,
        secrets: Arc<dyn HookSecretStore>,
        settings: Arc<dyn SettingsStore>,
        log: ServerLog,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                folder,
                secrets,
                settings,
                log,
                port: OnceLock::new(),
                hook_programs: Mutex::default(),
                slow_programs: Mutex::default(),
                sessions: Mutex::default(),
            }),
        }
    }

    /// Files over default settings and a fresh secret store, for the tests
    /// of the bridges that only need something to end.
    #[cfg(test)]
    pub(crate) fn for_tests(folder: PathBuf, log: ServerLog) -> Self {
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
            folder,
            Arc::new(access_infrastructure::services::MemoryHookSecretStore::new().expect("store")),
            Arc::new(DefaultSettings),
            log,
        )
    }

    /// Tells the files where the listener is. The first port stays.
    pub fn set_port(&self, port: u16) {
        let _ = self.inner.port.set(port);
    }

    /// Decides whether the session of `session_id` gets the office settings
    /// file, and names its arguments. Nothing is written yet: the host
    /// writes the file right before the spawn, so a start that never runs
    /// leaves nothing behind.
    #[must_use]
    pub fn plan(
        &self,
        request: &StatusHooksRequest,
        session_id: &str,
        program: &str,
        environment: &[(String, String)],
    ) -> HookPlan {
        match self.reason_for_none(request, program, environment) {
            Some(note) => HookPlan {
                arguments: Vec::new(),
                note,
            },
            None => HookPlan {
                arguments: vec![
                    SETTINGS_OPTION.to_owned(),
                    self.file_path(session_id).display().to_string(),
                ],
                note: NOTE_FIRST_REPORT.to_owned(),
            },
        }
    }

    fn reason_for_none(
        &self,
        request: &StatusHooksRequest,
        program: &str,
        environment: &[(String, String)],
    ) -> Option<String> {
        match request {
            StatusHooksRequest::Unsupported => return Some(NOTE_NO_HOOKS.to_owned()),
            StatusHooksRequest::Refused(reason) => return Some(reason.clone()),
            StatusHooksRequest::Wanted(_) => {}
        }
        if let Some(note) = self.switched_off_reason() {
            return Some(note);
        }
        if self.inner.port.get().is_none() {
            return Some(NOTE_NOT_LISTENING.to_owned());
        }
        if !self.supports_hooks(program, environment) {
            return Some(NOTE_OLD_VERSION.to_owned());
        }
        None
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

    /// Writes the file of `session_id` and issues its secret, for the agent.
    /// Returns the environment variable for the spawn, or the reason that
    /// the session runs without hooks.
    ///
    /// # Errors
    /// The note for the agent's details when the secret or the file cannot
    /// be made.
    pub fn activate(
        &self,
        agent_id: AgentId,
        session_id: &str,
    ) -> Result<(String, String), String> {
        let Some(port) = self.inner.port.get().copied() else {
            return Err(NOTE_NOT_LISTENING.to_owned());
        };
        // A new session replaces the files of the agent's earlier one.
        self.end(agent_id);
        let secret = self
            .inner
            .secrets
            .issue(agent_id, session_id)
            .map_err(|error| {
                self.inner
                    .log
                    .error(&format!("a hook secret cannot be made: {error}"));
                NOTE_FILE_FAILED.to_owned()
            })?;
        if let Err(error) = self.write_file(session_id, port) {
            self.inner.secrets.revoke_session(session_id);
            self.inner.log.error(&format!(
                "the office settings file of a session cannot be written: {error}"
            ));
            return Err(NOTE_FILE_FAILED.to_owned());
        }
        self.sessions().insert(agent_id, session_id.to_owned());
        Ok((
            HOOK_SECRET_VARIABLE.to_owned(),
            secret.expose_secret().to_owned(),
        ))
    }

    /// The agent's session ends, or never ran: its secret and its file go.
    pub fn end(&self, agent_id: AgentId) {
        self.inner.secrets.revoke_agent(agent_id);
        let session = self.sessions().remove(&agent_id);
        if let Some(session_id) = session {
            self.remove_file(&self.file_path(&session_id));
        }
    }

    /// The server stops: every session ends, so every secret and file goes
    /// (0024/FR-010).
    pub fn end_all(&self) {
        let agents: Vec<AgentId> = self.sessions().keys().copied().collect();
        for agent_id in agents {
            self.end(agent_id);
        }
        self.sweep_stale();
    }

    /// Deletes every office settings file in the folder. At the server's
    /// start no session runs, so none belongs to one (0024/FR-010).
    pub fn sweep_stale(&self) {
        let Ok(entries) = std::fs::read_dir(&self.inner.folder) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|ext| ext == SETTINGS_FILE_EXTENSION)
            {
                self.remove_file(&path);
            }
        }
    }

    fn sessions(&self) -> MutexGuard<'_, HashMap<AgentId, String>> {
        self.inner
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn file_path(&self, session_id: &str) -> PathBuf {
        self.inner
            .folder
            .join(format!("{session_id}.{SETTINGS_FILE_EXTENSION}"))
    }

    fn write_file(&self, session_id: &str, port: u16) -> std::io::Result<()> {
        private_fs::create_private_dir_all(&self.inner.folder)?;
        let contents = settings_file_text(port, session_id);
        private_fs::replace_private_file(&self.file_path(session_id), contents.as_bytes())
    }

    fn remove_file(&self, path: &Path) {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => self.inner.log.error(&format!(
                "the office settings file {} cannot be deleted: {error}",
                path.display()
            )),
        }
    }

    /// Whether `program` takes the session name as a start option (0052
    /// D2), by the same probe as the hooks. The probe holds the `claude`
    /// versions only, so `pi` takes the option without it.
    #[must_use]
    pub fn takes_name_option(&self, program: &str, environment: &[(String, String)]) -> bool {
        if program_stem(program).as_deref() == Some(PI_PROGRAM_STEM) {
            return true;
        }
        self.version_at_least(program, environment, MIN_NAME_VERSION)
    }

    fn supports_hooks(&self, program: &str, environment: &[(String, String)]) -> bool {
        self.version_at_least(program, environment, MIN_HOOK_VERSION)
    }

    /// Whether `program` answers `minimum` or a later version. A program
    /// known to have hooks is not asked again, because `MIN_HOOK_VERSION` is
    /// the latest minimum asked.
    fn version_at_least(
        &self,
        program: &str,
        environment: &[(String, String)],
        minimum: [u32; 3],
    ) -> bool {
        if self.hook_programs().contains(program) {
            return true;
        }
        if self.is_paused(program) {
            return false;
        }
        match probe_version(program, environment) {
            Probe::Version(version) => {
                if has_hooks(version) {
                    self.hook_programs().insert(program.to_owned());
                }
                version >= minimum
            }
            Probe::TimedOut => {
                self.slow_programs()
                    .insert(program.to_owned(), Instant::now());
                false
            }
            Probe::NoVersion => false,
        }
    }

    /// True while a program that timed out is left alone.
    fn is_paused(&self, program: &str) -> bool {
        self.slow_programs()
            .get(program)
            .is_some_and(|timed_out| timed_out.elapsed() < SLOW_PROGRAM_PAUSE)
    }

    fn slow_programs(&self) -> MutexGuard<'_, HashMap<String, Instant>> {
        self.inner
            .slow_programs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn hook_programs(&self) -> MutexGuard<'_, HashSet<String>> {
        self.inner
            .hook_programs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// The text of the office settings file: one `http` hook per event, with the
/// secret read from the session's environment (0024 D3).
fn settings_file_text(port: u16, session_id: &str) -> String {
    let hook = json!({
        "type": "http",
        "url": format!("http://127.0.0.1:{port}{HOOK_PATH_PREFIX}{session_id}"),
        "headers": {"Authorization": format!("Bearer ${HOOK_SECRET_VARIABLE}")},
        "allowedEnvVars": [HOOK_SECRET_VARIABLE],
        "timeout": HOOK_TIMEOUT_SECONDS,
    });
    let hooks: serde_json::Map<String, Value> = HOOK_EVENTS
        .iter()
        .map(|event| ((*event).to_owned(), json!([{"hooks": [hook.clone()]}])))
        .collect();
    json!({ "hooks": hooks }).to_string()
}

/// True for a version whose CLI sends the status hooks.
fn has_hooks(version: [u32; 3]) -> bool {
    version >= MIN_HOOK_VERSION
}

/// What `<program> --version` gave.
enum Probe {
    Version([u32; 3]),
    /// The program did not answer in time.
    TimedOut,
    /// The program did not run, or its answer has no version.
    NoVersion,
}

/// Runs `<program> --version` and reads the first `major.minor.patch` of its
/// answer.
fn probe_version(program: &str, environment: &[(String, String)]) -> Probe {
    let Some(mut child) = Command::new(program)
        .arg("--version")
        .env_clear()
        .envs(environment.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()
    else {
        return Probe::NoVersion;
    };
    let deadline = Instant::now() + VERSION_PROBE_LIMIT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(VERSION_PROBE_POLL),
            Ok(None) | Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Probe::TimedOut;
            }
        }
    }
    let mut text = String::new();
    let Some(mut stdout) = child.stdout.take() else {
        return Probe::NoVersion;
    };
    if stdout.read_to_string(&mut text).is_err() {
        return Probe::NoVersion;
    }
    parse_version(&text).map_or(Probe::NoVersion, Probe::Version)
}

/// The first `major.minor.patch` in `text`.
fn parse_version(text: &str) -> Option<[u32; 3]> {
    text.split(|character: char| !(character.is_ascii_digit() || character == '.'))
        .find_map(|word| {
            let mut parts = word.split('.').map(str::parse::<u32>);
            let version = [
                parts.next()?.ok()?,
                parts.next()?.ok()?,
                parts.next()?.ok()?,
            ];
            parts.next().is_none().then_some(version)
        })
}

#[cfg(test)]
#[path = "status_hook_files.tests.rs"]
mod tests;
