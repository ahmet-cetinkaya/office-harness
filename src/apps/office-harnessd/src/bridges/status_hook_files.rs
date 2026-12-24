// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use agent_domain::services::program_stem;
use agent_infrastructure::services::HelperLaunch;
use serde_json::{Value, json};
use wire::HOOK_PATH_PREFIX;

use super::status_hook_launch::HOOK_SECRET_VARIABLE;
use crate::bootstrap::ServerLog;

/// The option that names the office settings file.
pub const SETTINGS_OPTION: &str = "--settings";

/// The first version of `claude` known to have `http` hooks (0024 D5).
const MIN_HOOK_VERSION: [u32; 3] = [2, 1, 295];

/// The first version of `claude` that takes `--name` (0052 D2). It is older
/// than `MIN_HOOK_VERSION`, so a program with hooks takes it too.
const MIN_NAME_VERSION: [u32; 3] = [2, 1, 76];

/// The first version of `claude` that takes `--system-prompt-snapshot`
/// (0106/FR-003). It is older than `MIN_HOOK_VERSION`, as the one above.
const MIN_SNAPSHOT_VERSION: [u32; 3] = [2, 1, 257];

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

/// The office settings files of the `claude` sessions (0024 D3, D13) and the
/// probe of the CLI version that decides whether a program takes them. Clones
/// share one record.
#[derive(Clone)]
pub struct StatusHookFiles {
    inner: Arc<Inner>,
    helpers: HelperLaunch,
}

struct Inner {
    folder: PathBuf,
    log: ServerLog,
    /// The programs that answered a version with hooks, for the server's
    /// life. A failed probe, or a version without hooks, is not kept, so the
    /// next start asks again and sees an update. A probe that timed out is
    /// asked again after `SLOW_PROGRAM_PAUSE`.
    hook_programs: Mutex<HashSet<String>>,
    /// When each program last timed out, so it is not asked again for a while.
    slow_programs: Mutex<HashMap<String, Instant>>,
}

impl StatusHookFiles {
    #[must_use]
    pub fn new(folder: PathBuf, log: ServerLog, helpers: HelperLaunch) -> Self {
        Self {
            inner: Arc::new(Inner {
                folder,
                log,
                hook_programs: Mutex::default(),
                slow_programs: Mutex::default(),
            }),
            helpers,
        }
    }

    /// The arguments that name the file of `session_id`. Nothing is written
    /// yet: the file is written right before the spawn, so a start that
    /// never runs leaves nothing behind.
    #[must_use]
    pub fn arguments_for(&self, session_id: &str) -> Vec<String> {
        vec![
            SETTINGS_OPTION.to_owned(),
            self.file_path(session_id).display().to_string(),
        ]
    }

    /// Writes the file of `session_id`, which posts to the listener at `port`.
    ///
    /// # Errors
    /// The folder or the file cannot be made.
    pub fn write_file(&self, session_id: &str, port: u16) -> std::io::Result<()> {
        private_fs::create_private_dir_all(&self.inner.folder)?;
        let contents = settings_file_text(port, session_id);
        private_fs::replace_private_file(&self.file_path(session_id), contents.as_bytes())
    }

    /// Deletes the file of `session_id`.
    pub fn remove_file_of(&self, session_id: &str) {
        self.remove_file(&self.file_path(session_id));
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

    fn file_path(&self, session_id: &str) -> PathBuf {
        self.inner
            .folder
            .join(format!("{session_id}.{SETTINGS_FILE_EXTENSION}"))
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

    /// Whether `program` is a `claude` whose continued sessions take new
    /// start instructions by an option (0106/FR-003).
    #[must_use]
    pub fn takes_snapshot_option(&self, program: &str, environment: &[(String, String)]) -> bool {
        self.version_at_least(program, environment, MIN_SNAPSHOT_VERSION)
    }

    /// Whether `program` answers a version whose CLI has `http` hooks.
    #[must_use]
    pub fn supports_hooks(&self, program: &str, environment: &[(String, String)]) -> bool {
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
        match probe_version(&self.helpers, program, environment) {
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

    /// Marks `program` as one that timed out just now.
    #[cfg(test)]
    pub(super) fn mark_slow(&self, program: &str) {
        self.slow_programs()
            .insert(program.to_owned(), Instant::now());
    }

    /// Forgets every program that timed out.
    #[cfg(test)]
    pub(super) fn forget_slow(&self) {
        self.slow_programs().clear();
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
fn probe_version(helpers: &HelperLaunch, program: &str, environment: &[(String, String)]) -> Probe {
    let Ok(mut command) = helpers.command(program) else {
        return Probe::NoVersion;
    };
    let Some(mut child) = command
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
