// SPDX-License-Identifier: AGPL-3.0-or-later

//! Starts each agent session hidden from the private files where it can,
//! and keeps, for each running session, whether it is (0080/FR-002, FR-009,
//! D5 as amended). On Linux every session starts through the shim while the
//! private files are in the private folder; the shim's status file says
//! whether the session is hidden, and a session that is not gets one entry
//! in the action record, with the cause.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::Clock;
use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use audit_presentation::action_recorded_event;
use kernel::{Actor, AgentId};
use terminal_application::common::interfaces::TerminalRuntime;

use super::SystemClock;
use crate::bootstrap::{ServerLog, StorageAlerts};
use crate::config::Layout;
use crate::confine::cause::{Cause, STARTED};
use crate::confine::{CONFINE, hides_sessions_on_this_system};
use crate::server::EventHub;

const PROBE_FLAG: &str = "--probe";
const STATUS_FILE_SUFFIX: &str = "confine-status";
const PID_FILE_SUFFIX: &str = "confine-pid";
const STATUS_POLL: Duration = Duration::from_millis(20);
/// How long a start waits for the shim's status file.
const STATUS_WAIT: Duration = Duration::from_secs(5);

/// Why a session runs where agents can read the private files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotHiddenReason {
    /// The system refused a step of the shim; the cause names it.
    SystemRefuses(Cause),
    /// The private files are still in the old place (FR-004).
    MoveNotFinished,
    /// The shim wrote no status in time.
    CheckTimedOut,
    /// Windows offers no way to hide them yet (A3).
    Windows,
    /// The hiding of this system is switched off (macOS, A9).
    SystemCannot,
}

impl NotHiddenReason {
    /// The reason in the words of the card (FR-005).
    #[must_use]
    pub const fn words(&self) -> &'static str {
        match self {
            Self::SystemRefuses(_) | Self::SystemCannot => "this system does not allow it",
            Self::MoveNotFinished => "the move did not finish",
            Self::CheckTimedOut => "the check timed out",
            Self::Windows => "Windows does not offer this yet",
        }
    }

    /// The exact cause, for the record and the log.
    #[must_use]
    pub const fn cause(&self) -> &'static str {
        match self {
            Self::SystemRefuses(cause) => cause.name(),
            Self::MoveNotFinished => "move-not-finished",
            Self::CheckTimedOut => "check-timed-out",
            Self::Windows => "windows",
            Self::SystemCannot => "switched-off",
        }
    }
}

/// Whether a running session is hidden from the private files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Protection {
    Hidden,
    NotHidden(NotHiddenReason),
}

/// The program and arguments that start a session, and the status file of
/// its shim when it starts through one.
#[derive(Debug, Clone)]
pub struct ConfinedLaunch {
    pub program: String,
    pub arguments: Vec<String>,
    /// The status file and the pid file that the shim writes.
    files: Option<(PathBuf, PathBuf)>,
}

#[derive(Debug, Clone)]
struct RunningSession {
    root: Option<u32>,
    started_at: Instant,
    protection: Protection,
}

/// What the check of the shim at the start of the server found.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ShimCheck {
    Works,
    Unusable(NotHiddenReason),
}

/// The shim of the sessions and what each running session got.
pub struct SessionConfinement {
    shim_check: ShimCheck,
    server_program: PathBuf,
    data_folder: PathBuf,
    hooks_folder: PathBuf,
    runtime: Arc<dyn TerminalRuntime>,
    record: RecordActionHandler,
    hub: EventHub,
    alerts: StorageAlerts,
    log: ServerLog,
    sessions: Mutex<HashMap<AgentId, RunningSession>>,
}

/// What `SessionConfinement` needs from the server.
pub struct ConfinementParts {
    pub server_program: PathBuf,
    pub data_folder: PathBuf,
    pub hooks_folder: PathBuf,
    pub layout: Layout,
    pub runtime: Arc<dyn TerminalRuntime>,
    pub record: RecordActionHandler,
    pub hub: EventHub,
    pub alerts: StorageAlerts,
    pub log: ServerLog,
}

impl SessionConfinement {
    /// Checks once that the shim works on this system, so a session never
    /// starts through a program that does not answer as the shim.
    #[must_use]
    pub fn new(mut parts: ConfinementParts) -> Self {
        // The shim's steps name their program by its real path; the first
        // step names it the same way, so the probe knows every step.
        if let Ok(real_path) = std::fs::canonicalize(&parts.server_program) {
            parts.server_program = real_path;
        }
        let shim_check = check_shim(&parts);
        if let ShimCheck::Unusable(reason) = &shim_check {
            parts.log.info(&format!(
                "sessions start where agents can read the private files: {} ({})",
                reason.words(),
                reason.cause()
            ));
        }
        Self {
            shim_check,
            server_program: parts.server_program,
            data_folder: parts.data_folder,
            hooks_folder: parts.hooks_folder,
            runtime: parts.runtime,
            record: parts.record,
            hub: parts.hub,
            alerts: parts.alerts,
            log: parts.log,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    /// The command line that starts the session: through the shim where it
    /// can hide the private files, else the program as it is.
    #[must_use]
    pub fn launch(
        &self,
        session_id: &str,
        program: &str,
        arguments: Vec<String>,
    ) -> ConfinedLaunch {
        if self.reason_without_shim().is_some() {
            return ConfinedLaunch {
                program: program.to_owned(),
                arguments,
                files: None,
            };
        }
        let status_file = self.session_file(session_id, STATUS_FILE_SUFFIX);
        let pid_file = self.session_file(session_id, PID_FILE_SUFFIX);
        // A file of an earlier start must not read as this one's.
        let _ = fs::remove_file(&status_file);
        let mut shim_arguments = vec![
            CONFINE.to_owned(),
            "--data-folder".to_owned(),
            path_text(&self.data_folder),
            "--pid-file".to_owned(),
            path_text(&pid_file),
            "--status-file".to_owned(),
            path_text(&status_file),
            "--".to_owned(),
            program.to_owned(),
        ];
        shim_arguments.extend(arguments);
        ConfinedLaunch {
            program: path_text(&self.server_program),
            arguments: shim_arguments,
            files: Some((status_file, pid_file)),
        }
    }

    /// Reads what the started session got, keeps it, and records a session
    /// that is not hidden. A session is hidden only when its shim wrote
    /// `started`.
    pub fn started(&self, agent_id: AgentId, launch: &ConfinedLaunch) -> Protection {
        let protection = match &launch.files {
            Some((status_file, pid_file)) => {
                let status = read_status(status_file);
                // Nothing reads them after the status; a shim that writes
                // them after the wait leaves them to the sweep of the next
                // start.
                let _ = fs::remove_file(status_file);
                let _ = fs::remove_file(pid_file);
                protection_from(&status)
            }
            None => Protection::NotHidden(
                self.reason_without_shim()
                    .unwrap_or(NotHiddenReason::SystemCannot),
            ),
        };
        match &protection {
            Protection::Hidden => self.runtime.ask_child_alone_to_end(agent_id),
            Protection::NotHidden(reason) => self.record_not_hidden(agent_id, reason),
        }
        self.locked().insert(
            agent_id,
            RunningSession {
                root: self.runtime.process_id(agent_id),
                started_at: Instant::now(),
                protection: protection.clone(),
            },
        );
        protection
    }

    /// The program that runs each step of the shim.
    #[must_use]
    pub fn shim_program(&self) -> &Path {
        &self.server_program
    }

    /// What each session that still runs got, the oldest first.
    #[must_use]
    pub fn running(&self) -> Vec<(AgentId, Protection)> {
        let mut sessions = self.locked();
        sessions.retain(|agent_id, session| {
            session.root.is_some() && self.runtime.process_id(*agent_id) == session.root
        });
        let mut running: Vec<(Instant, AgentId, Protection)> = sessions
            .iter()
            .map(|(agent_id, session)| (session.started_at, *agent_id, session.protection.clone()))
            .collect();
        running.sort_by_key(|(started_at, _, _)| *started_at);
        running
            .into_iter()
            .map(|(_, agent_id, protection)| (agent_id, protection))
            .collect()
    }

    /// Removes the status and pid files that no running session owns; at a
    /// start of the server no session runs.
    pub fn sweep_stale(&self) {
        let Ok(entries) = fs::read_dir(&self.hooks_folder) else {
            return;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            let is_shim_file = path.extension().is_some_and(|extension| {
                extension == STATUS_FILE_SUFFIX || extension == PID_FILE_SUFFIX
            });
            if is_shim_file {
                let _ = fs::remove_file(path);
            }
        }
    }

    /// Why no session can start through the shim on this server.
    fn reason_without_shim(&self) -> Option<NotHiddenReason> {
        match &self.shim_check {
            ShimCheck::Works => None,
            ShimCheck::Unusable(reason) => Some(reason.clone()),
        }
    }

    fn record_not_hidden(&self, agent_id: AgentId, reason: &NotHiddenReason) {
        let detail = format!("{} ({})", reason.words(), reason.cause());
        if matches!(reason, NotHiddenReason::SystemRefuses(Cause::Unexpected)) {
            self.log.error(&format!(
                "a session of agent {agent_id} started not hidden: {detail}"
            ));
        } else {
            self.log.info(&format!(
                "a session of agent {agent_id} started not hidden: {detail}"
            ));
        }
        let stored = self.record.handle(&ActionRecord {
            actor: Actor::Office,
            target_agent_id: Some(agent_id),
            action: ActionKind::PrivateFilesNotHidden,
            result: ActionResult::Ok,
            detail: Some(detail),
            actor_label: None,
            at: SystemClock.now(),
        });
        match stored {
            Ok(entry) => self.hub.publish(&action_recorded_event(&entry)),
            Err(error) => self
                .alerts
                .report_disk_failure(&format!("the action record failed: {error}")),
        }
    }

    fn session_file(&self, session_id: &str, suffix: &str) -> PathBuf {
        self.hooks_folder.join(format!("{session_id}.{suffix}"))
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, RunningSession>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether sessions can start through the shim: the system offers it, the
/// private files are in the private folder, and the server program answers
/// a probe of the shim. A program that gives no code of a cause is not the
/// shim (a test harness runs the server in its own program).
fn check_shim(parts: &ConfinementParts) -> ShimCheck {
    if cfg!(windows) {
        return ShimCheck::Unusable(NotHiddenReason::Windows);
    }
    if !hides_sessions_on_this_system() {
        return ShimCheck::Unusable(NotHiddenReason::SystemCannot);
    }
    if parts.layout == Layout::Legacy {
        return ShimCheck::Unusable(NotHiddenReason::MoveNotFinished);
    }
    let probe = Command::new(&parts.server_program)
        .args([CONFINE, PROBE_FLAG, "--data-folder"])
        .arg(&parts.data_folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut probe) = probe else {
        return ShimCheck::Unusable(NotHiddenReason::SystemRefuses(Cause::Unexpected));
    };
    let Some(code) = wait_with_deadline(&mut probe) else {
        return ShimCheck::Unusable(NotHiddenReason::CheckTimedOut);
    };
    if code == 0 {
        return ShimCheck::Works;
    }
    let cause = Cause::from_exit_code(code).unwrap_or(Cause::Unexpected);
    if cause == Cause::Unexpected {
        parts.log.error(&format!(
            "the probe of the session shim ended with code {code}; sessions start as before"
        ));
    }
    ShimCheck::Unusable(NotHiddenReason::SystemRefuses(cause))
}

/// The exit code of the probe, or `None` when it ran past the wait (it is
/// then ended) or ended of a signal.
fn wait_with_deadline(probe: &mut Child) -> Option<i32> {
    let deadline = Instant::now() + STATUS_WAIT;
    loop {
        match probe.try_wait() {
            Ok(Some(status)) => return status.code(),
            Ok(None) if Instant::now() < deadline => thread::sleep(STATUS_POLL),
            _ => {
                let _ = probe.kill();
                let _ = probe.wait();
                return None;
            }
        }
    }
}

/// Waits for the shim to write its status; an empty text when it wrote none
/// in time.
fn read_status(status_file: &Path) -> String {
    let deadline = Instant::now() + STATUS_WAIT;
    loop {
        let text = fs::read_to_string(status_file).unwrap_or_default();
        let line = text.trim();
        if !line.is_empty() || Instant::now() >= deadline {
            return line.to_owned();
        }
        thread::sleep(STATUS_POLL);
    }
}

fn protection_from(status: &str) -> Protection {
    if status == STARTED {
        return Protection::Hidden;
    }
    if status.is_empty() {
        return Protection::NotHidden(NotHiddenReason::CheckTimedOut);
    }
    let cause = Cause::from_name(status).unwrap_or(Cause::Unexpected);
    Protection::NotHidden(NotHiddenReason::SystemRefuses(cause))
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
#[path = "session_confinement.tests.rs"]
mod tests;
