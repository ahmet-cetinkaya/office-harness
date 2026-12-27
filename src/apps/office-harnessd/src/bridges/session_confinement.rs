// SPDX-License-Identifier: AGPL-3.0-or-later

//! Starts each agent session hidden from the private files where it can,
//! and keeps, for each running session, whether it is (0080/FR-002, FR-009,
//! D5 as amended). On Linux every session starts through the shim while the
//! private files are in the private folder; the shim says on the status
//! channel whether the session is hidden, and only the session's own first
//! process can say it. A session that is not hidden gets one entry in the
//! action record, with the cause, and a second one when the cause comes late.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::Clock;
use agent_infrastructure::services::{HelperLaunch, NOT_STARTED_UNHIDDEN};
use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use audit_presentation::action_recorded_event;
use kernel::{Actor, AgentId};
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_domain::events::TerminalEvent;
use tokio::sync::broadcast::{self, error::RecvError};

use super::SystemClock;
use super::terminal_events::AgentTerminalEvent;
use crate::bootstrap::{ServerLog, StorageAlerts};
use crate::config::Layout;
use crate::confine::arguments::{INSTRUCTIONS_FILE_FLAG, ONLY_HIDDEN_FLAG};
use crate::confine::cause::{Cause, STARTED};
#[cfg(unix)]
use crate::confine::status_channel::StatusListener;
use crate::confine::{CONFINE, hides_sessions_on_this_system};
use crate::server::{EventHub, protection_changed_event};

const PROBE_FLAG: &str = "--probe";
/// The status file of a server before the status channel; the sweep still
/// removes one that an older server left.
const OLD_STATUS_FILE_SUFFIX: &str = "confine-status";
const PID_FILE_SUFFIX: &str = "confine-pid";
const PROBE_POLL: Duration = Duration::from_millis(20);
/// How long a start waits for the shim's status, and the probe for its end.
const STATUS_WAIT: Duration = Duration::from_secs(5);
/// A probe that failed for a passing reason is tried again at a start after
/// this long, so a slow login does not leave every session not hidden until
/// the server restarts (N1).
const PROBE_AGAIN_AFTER: Duration = Duration::from_secs(30);
/// The running program by its process entry: a start works also after the
/// program's file was removed, such as a login copy that the person turned
/// off (B3).
#[cfg(target_os = "linux")]
const RUNNING_PROGRAM: &str = "/proc/self/exe";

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
    /// The command of the agent lets a server outside the session do its
    /// work.
    WorksOutsideSession,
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
            Self::WorksOutsideSession => "the command of an agent works outside its session",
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
            Self::WorksOutsideSession => "works-outside-session",
        }
    }
}

/// Whether a running session is hidden from the private files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Protection {
    Hidden,
    NotHidden(NotHiddenReason),
}

/// What the office says of a session: it does not call one hidden whose work a
/// server outside it can do (0080/FR-005).
fn claimed_protection(protection: Protection, works_outside_session: bool) -> Protection {
    match protection {
        Protection::Hidden if works_outside_session => {
            Protection::NotHidden(NotHiddenReason::WorksOutsideSession)
        }
        other => other,
    }
}

/// The program and arguments that start a session, and how the server
/// learns whether it started hidden.
#[derive(Debug)]
pub struct ConfinedLaunch {
    pub program: String,
    pub arguments: Vec<String>,
    outcome: LaunchOutcome,
}

#[derive(Debug)]
enum LaunchOutcome {
    /// Through the shim: its status comes on the listener, and the shim
    /// writes the pid file.
    #[cfg(unix)]
    Shim {
        listener: StatusListener,
        pid_file: PathBuf,
    },
    /// Without the shim, for this reason.
    NotHidden(NotHiddenReason),
}

/// The state of the private files that the card shows (FR-005): the worst
/// state of the running sessions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtectionState {
    /// The move did not finish, or a running session started not hidden;
    /// the reason is that of the oldest such session.
    NotHidden(NotHiddenReason),
    /// No session runs; the reason why sessions would start not hidden, on
    /// a system that cannot hide them.
    NoSession(Option<NotHiddenReason>),
    /// Every running session is hidden from agent file reads.
    HiddenFileReads,
}

/// The channel of a shim that said nothing in time and may still do so.
#[cfg_attr(
    not(unix),
    allow(dead_code, reason = "only a Unix system starts the shim")
)]
#[derive(Debug)]
struct LateStatus {
    #[cfg(unix)]
    listener: StatusListener,
    pid_file: PathBuf,
}

/// The terminal process of one session start, and what its command does.
#[derive(Debug, Clone, Copy)]
struct StartedSession {
    agent_id: AgentId,
    root: Option<u32>,
    works_outside_session: bool,
}

#[derive(Debug, Clone)]
struct RunningSession {
    root: Option<u32>,
    started_at: Instant,
    protection: Protection,
    /// The pid file of a shim that had not reported when the wait ended; it
    /// may still write the file, so it goes when the session has ended.
    late_pid_file: Option<PathBuf>,
}

/// What the check of the shim found.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ShimCheck {
    Works,
    Unusable(NotHiddenReason),
}

impl ShimCheck {
    /// A probe that may pass when it runs again: it ran out of time, or it
    /// failed in a way that names no refusal of the system.
    fn may_pass_later(&self) -> bool {
        matches!(
            self,
            Self::Unusable(
                NotHiddenReason::CheckTimedOut
                    | NotHiddenReason::SystemRefuses(Cause::Unexpected | Cause::NamespaceLimit)
            )
        )
    }
}

#[derive(Debug, Clone)]
struct ProbeResult {
    check: ShimCheck,
    at: Instant,
}

/// The shim of the sessions and what each running session got.
pub struct SessionConfinement {
    shim_check: Mutex<ProbeResult>,
    is_probing: AtomicBool,
    is_moved: bool,
    server_program: PathBuf,
    data_folder: PathBuf,
    hooks_folder: PathBuf,
    instructions_folder: PathBuf,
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
    pub instructions_folder: PathBuf,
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
        let is_moved = parts.layout == Layout::Private;
        let shim_check = check_shim(
            is_moved,
            &parts.server_program,
            &parts.data_folder,
            &parts.log,
        );
        log_unusable(&shim_check, &parts.log);
        Self {
            shim_check: Mutex::new(ProbeResult {
                check: shim_check,
                at: Instant::now(),
            }),
            is_probing: AtomicBool::new(false),
            is_moved,
            server_program: parts.server_program,
            data_folder: parts.data_folder,
            hooks_folder: parts.hooks_folder,
            instructions_folder: parts.instructions_folder,
            runtime: parts.runtime,
            record: parts.record,
            hub: parts.hub,
            alerts: parts.alerts,
            log: parts.log,
            sessions: Mutex::new(HashMap::new()),
        }
    }

    /// The command line that starts the session: through the shim where it
    /// can hide the private files, else the program as it is. A hidden session
    /// reads `instructions_file` and no other of its kind.
    #[must_use]
    pub fn launch(
        self: &Arc<Self>,
        session_id: &str,
        program: &str,
        arguments: Vec<String>,
        instructions_file: Option<&Path>,
    ) -> ConfinedLaunch {
        self.probe_again_if_it_may_pass();
        let reason = self
            .reason_without_shim()
            .or_else(|| self.keep_instructions_folder().err());
        if let Some(reason) = reason {
            return without_shim(program, arguments, reason);
        }
        match self.shim_launch(session_id, program, &arguments, instructions_file) {
            Some(launch) => launch,
            None => without_shim(
                program,
                arguments,
                NotHiddenReason::SystemRefuses(Cause::Unexpected),
            ),
        }
    }

    #[cfg(unix)]
    fn shim_launch(
        &self,
        session_id: &str,
        program: &str,
        arguments: &[String],
        instructions_file: Option<&Path>,
    ) -> Option<ConfinedLaunch> {
        let Some(shim_program) = self.program_for_start() else {
            self.log
                .error("the session shim program is gone; the session starts not hidden");
            return None;
        };
        let listener = match StatusListener::bind() {
            Ok(listener) => listener,
            Err(error) => {
                self.log.error(&format!(
                    "the status channel of a session could not open: {error}"
                ));
                return None;
            }
        };
        let pid_file = self.session_file(session_id, PID_FILE_SUFFIX);
        let mut shim_arguments = vec![
            CONFINE.to_owned(),
            "--data-folder".to_owned(),
            path_text(&self.data_folder),
            "--pid-file".to_owned(),
            path_text(&pid_file),
            "--status-socket".to_owned(),
            listener.address().to_owned(),
        ];
        if let Some(file) = instructions_file {
            shim_arguments.extend([INSTRUCTIONS_FILE_FLAG.to_owned(), path_text(file)]);
        }
        shim_arguments.extend(["--".to_owned(), program.to_owned()]);
        shim_arguments.extend(arguments.iter().cloned());
        Some(ConfinedLaunch {
            program: path_text(&shim_program),
            arguments: shim_arguments,
            outcome: LaunchOutcome::Shim { listener, pid_file },
        })
    }

    #[cfg(not(unix))]
    fn shim_launch(
        &self,
        _: &str,
        _: &str,
        _: &[String],
        _: Option<&Path>,
    ) -> Option<ConfinedLaunch> {
        None
    }

    /// The shim covers the folder only where it finds it. One that appeared
    /// after a session started would show in that session, so it is there
    /// before each start.
    ///
    /// # Errors
    /// The folder cannot be made, so no start can be called hidden.
    fn keep_instructions_folder(&self) -> Result<(), NotHiddenReason> {
        private_fs::create_private_dir_all(&self.instructions_folder).map_err(|error| {
            self.log.error(&format!(
                "the folder of the instructions files cannot be made: {error}"
            ));
            NotHiddenReason::SystemRefuses(Cause::FolderNotFound)
        })
    }

    /// The command line of a program that the office starts for an agent and
    /// that belongs to no session (0080/FR-010). Where the system can never
    /// hide the private files, the program runs as it is. Elsewhere it runs
    /// hidden or not at all: nothing would record a run that is not hidden.
    ///
    /// # Errors
    /// Why it cannot run hidden now; a later try may work.
    pub fn hidden_command(
        self: &Arc<Self>,
        program: &str,
        arguments: Vec<String>,
    ) -> Result<(String, Vec<String>), NotHiddenReason> {
        self.probe_again_if_it_may_pass();
        let check = self.probe_result().check;
        if let ShimCheck::Unusable(reason) = &check {
            if check.may_pass_later() {
                return Err(reason.clone());
            }
            return Ok((program.to_owned(), arguments));
        }
        self.keep_instructions_folder()?;
        let shim_program = self
            .program_for_start()
            .ok_or(NotHiddenReason::SystemRefuses(Cause::Unexpected))?;
        let mut shim_arguments = vec![
            CONFINE.to_owned(),
            "--data-folder".to_owned(),
            path_text(&self.data_folder),
            ONLY_HIDDEN_FLAG.to_owned(),
            "--".to_owned(),
            program.to_owned(),
        ];
        shim_arguments.extend(arguments);
        Ok((path_text(&shim_program), shim_arguments))
    }

    /// The program that starts the shim now: the one of the server start
    /// while its file is there; on Linux the running program by its process
    /// entry once the file is gone (B3).
    #[cfg_attr(
        not(unix),
        allow(dead_code, reason = "only a Unix system starts the shim")
    )]
    #[cfg_attr(
        target_os = "linux",
        allow(
            clippy::unnecessary_wraps,
            reason = "other systems have no process entry of the running program"
        )
    )]
    fn program_for_start(&self) -> Option<PathBuf> {
        if self.server_program.exists() {
            return Some(self.server_program.clone());
        }
        #[cfg(target_os = "linux")]
        return Some(PathBuf::from(RUNNING_PROGRAM));
        #[cfg(not(target_os = "linux"))]
        return None;
    }

    /// Learns, without holding up the start or the requests behind it, what
    /// the started session got; keeps it and records a session that is not
    /// hidden. A session is hidden only when its own first process said
    /// `started` (N2). A status that comes late corrects what was kept.
    pub fn started(
        self: &Arc<Self>,
        agent_id: AgentId,
        launch: ConfinedLaunch,
        works_outside_session: bool,
    ) {
        let root = self.runtime.process_id(agent_id);
        let session = StartedSession {
            agent_id,
            root,
            works_outside_session,
        };
        let confinement = Arc::clone(self);
        let spawned = thread::Builder::new()
            .name("session-confinement".to_owned())
            .spawn(move || {
                let (protection, late_status) = protection_of(launch.outcome, root);
                let claimed = confinement.settle_end_and_claim(session, protection);
                let late_pid_file = late_status.as_ref().map(|late| late.pid_file.clone());
                confinement.keep(agent_id, session.root, claimed, late_pid_file);
                if let Some(late_status) = late_status {
                    confinement.follow_late_status(session, late_status);
                }
            });
        if let Err(error) = spawned {
            self.log.error(&format!(
                "the status of a session start could not be read: {error}"
            ));
            self.keep(
                agent_id,
                root,
                Protection::NotHidden(NotHiddenReason::CheckTimedOut),
                None,
            );
        }
    }

    /// What the office claims for a session that got `protection`. A session
    /// that is hidden itself ends as one, whatever the office may claim for it.
    fn settle_end_and_claim(&self, session: StartedSession, protection: Protection) -> Protection {
        if protection == Protection::Hidden {
            self.runtime.ask_child_alone_to_end(session.agent_id);
        }
        claimed_protection(protection, session.works_outside_session)
    }

    /// Waits for the status as long as the session runs, and corrects what
    /// was kept without it.
    #[cfg(unix)]
    fn follow_late_status(&self, session: StartedSession, late: LateStatus) {
        let Some(root) = session.root else {
            return;
        };
        let runs = || self.runs(session.agent_id, session.root);
        let status = late.listener.receive_late(root, runs);
        // The agent can have another session by now.
        if status.is_empty() || !runs() {
            return;
        }
        let _ = fs::remove_file(late.pid_file);
        let claimed = self.settle_end_and_claim(session, protection_from(&status));
        self.correct(session, &claimed);
    }

    #[cfg(not(unix))]
    fn follow_late_status(&self, _: StartedSession, _: LateStatus) {}

    #[cfg(unix)]
    fn correct(&self, session: StartedSession, protection: &Protection) {
        {
            let mut sessions = self.locked();
            let Some(kept) = sessions
                .get_mut(&session.agent_id)
                .filter(|kept| kept.root == session.root)
            else {
                return;
            };
            kept.protection = protection.clone();
            kept.late_pid_file = None;
        }
        if let Protection::NotHidden(reason) = protection {
            self.record_not_hidden(session.agent_id, reason);
        }
        self.publish_protection();
    }

    /// True while the session whose terminal process is `root` runs.
    fn runs(&self, agent_id: AgentId, root: Option<u32>) -> bool {
        root.is_some()
            && self.runtime.is_running(agent_id)
            && self.runtime.process_id(agent_id) == root
    }

    fn keep(
        &self,
        agent_id: AgentId,
        root: Option<u32>,
        protection: Protection,
        late_pid_file: Option<PathBuf>,
    ) {
        if let Protection::NotHidden(reason) = &protection {
            self.record_not_hidden(agent_id, reason);
        }
        self.locked().insert(
            agent_id,
            RunningSession {
                root,
                started_at: Instant::now(),
                protection,
                late_pid_file,
            },
        );
        self.publish_protection();
    }

    /// The state that the card shows: a move that did not finish, then the
    /// oldest running session that is not hidden, then no session, then
    /// hidden (contract `protection.md`).
    #[must_use]
    pub fn protection_state(&self) -> ProtectionState {
        if !self.is_moved {
            return ProtectionState::NotHidden(NotHiddenReason::MoveNotFinished);
        }
        let running = self.running();
        let oldest_not_hidden = running.iter().find_map(|(_, protection)| match protection {
            Protection::NotHidden(reason) => Some(reason.clone()),
            Protection::Hidden => None,
        });
        if let Some(reason) = oldest_not_hidden {
            return ProtectionState::NotHidden(reason);
        }
        if running.is_empty() {
            return ProtectionState::NoSession(self.reason_without_shim());
        }
        ProtectionState::HiddenFileReads
    }

    /// Tells every client the state again after each session that ends, so
    /// the card follows the running sessions (FR-005).
    pub fn follow_session_ends(
        self: &Arc<Self>,
        mut events: broadcast::Receiver<AgentTerminalEvent>,
    ) {
        let confinement = Arc::clone(self);
        tokio::spawn(async move {
            loop {
                match events.recv().await {
                    Ok(item) if matches!(item.event, TerminalEvent::Exited { .. }) => {
                        confinement.publish_protection();
                    }
                    Ok(_) => {}
                    // A missed end is caught up by telling the state now.
                    Err(RecvError::Lagged(_)) => confinement.publish_protection(),
                    Err(RecvError::Closed) => break,
                }
            }
        });
    }

    fn publish_protection(&self) {
        self.hub
            .publish(&protection_changed_event(&self.protection_state()));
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
            let still_runs = self.runs(*agent_id, session.root);
            if !still_runs && let Some(pid_file) = &session.late_pid_file {
                let _ = fs::remove_file(pid_file);
            }
            still_runs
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
                extension == OLD_STATUS_FILE_SUFFIX || extension == PID_FILE_SUFFIX
            });
            if is_shim_file {
                let _ = fs::remove_file(path);
            }
        }
    }

    /// Why no session can start through the shim on this server.
    fn reason_without_shim(&self) -> Option<NotHiddenReason> {
        match &self.probe_result().check {
            ShimCheck::Works => None,
            ShimCheck::Unusable(reason) => Some(reason.clone()),
        }
    }

    fn probe_result(&self) -> ProbeResult {
        self.shim_check
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Runs the probe again in the background when the last one failed for
    /// a passing reason long enough ago; this start goes on with what the
    /// last probe found.
    fn probe_again_if_it_may_pass(self: &Arc<Self>) {
        let last = self.probe_result();
        if !last.check.may_pass_later() || last.at.elapsed() < PROBE_AGAIN_AFTER {
            return;
        }
        if self.is_probing.swap(true, Ordering::AcqRel) {
            return;
        }
        let confinement = Arc::clone(self);
        let spawned = thread::Builder::new()
            .name("session-shim-probe".to_owned())
            .spawn(move || {
                let check = check_shim(
                    confinement.is_moved,
                    &confinement.server_program,
                    &confinement.data_folder,
                    &confinement.log,
                );
                log_unusable(&check, &confinement.log);
                *confinement
                    .shim_check
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = ProbeResult {
                    check,
                    at: Instant::now(),
                };
                confinement.is_probing.store(false, Ordering::Release);
                confinement.publish_protection();
            });
        if spawned.is_err() {
            self.is_probing.store(false, Ordering::Release);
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

    #[cfg_attr(
        not(unix),
        allow(dead_code, reason = "only a Unix system starts the shim")
    )]
    fn session_file(&self, session_id: &str, suffix: &str) -> PathBuf {
        self.hooks_folder.join(format!("{session_id}.{suffix}"))
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, RunningSession>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Why no session can start through the shim before any probe: the move of
/// the private files comes first on every system, so the card names it on
/// Windows and macOS too (B2).
fn reason_before_probe(
    is_moved: bool,
    is_windows: bool,
    hides_sessions: bool,
) -> Option<NotHiddenReason> {
    if !is_moved {
        return Some(NotHiddenReason::MoveNotFinished);
    }
    if is_windows {
        return Some(NotHiddenReason::Windows);
    }
    if !hides_sessions {
        return Some(NotHiddenReason::SystemCannot);
    }
    None
}

/// Whether sessions can start through the shim: the private files are in
/// the private folder, the system offers it, and the server program answers
/// a probe of the shim. A program that gives no code of a cause is not the
/// shim (a test harness runs the server in its own program).
fn check_shim(
    is_moved: bool,
    server_program: &Path,
    data_folder: &Path,
    log: &ServerLog,
) -> ShimCheck {
    if let Some(reason) =
        reason_before_probe(is_moved, cfg!(windows), hides_sessions_on_this_system())
    {
        return ShimCheck::Unusable(reason);
    }
    let probe = Command::new(server_program)
        .args([CONFINE, PROBE_FLAG, "--data-folder"])
        .arg(data_folder)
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
        log.error(&format!(
            "the probe of the session shim ended with code {code}; sessions start as before"
        ));
    }
    ShimCheck::Unusable(NotHiddenReason::SystemRefuses(cause))
}

fn log_unusable(check: &ShimCheck, log: &ServerLog) {
    if let ShimCheck::Unusable(reason) = check {
        log.info(&format!(
            "sessions start where agents can read the private files: {} ({})",
            reason.words(),
            reason.cause()
        ));
    }
}

/// The exit code of the probe, or `None` when it ran past the wait (it is
/// then ended) or ended of a signal.
fn wait_with_deadline(probe: &mut Child) -> Option<i32> {
    let deadline = Instant::now() + STATUS_WAIT;
    loop {
        match probe.try_wait() {
            Ok(Some(status)) => return status.code(),
            Ok(None) if Instant::now() < deadline => thread::sleep(PROBE_POLL),
            _ => {
                let _ = probe.kill();
                let _ = probe.wait();
                return None;
            }
        }
    }
}

fn without_shim(program: &str, arguments: Vec<String>, reason: NotHiddenReason) -> ConfinedLaunch {
    ConfinedLaunch {
        program: program.to_owned(),
        arguments,
        outcome: LaunchOutcome::NotHidden(reason),
    }
}

/// What a started session got: the status that its first process sent, or
/// the reason it started without the shim. The pid file is removed once the
/// status is in. Without a status in time the shim may still write it, so
/// it is given back to be removed when the session ends.
#[cfg_attr(
    not(unix),
    allow(unused_variables, reason = "only a Unix shim reports")
)]
fn protection_of(outcome: LaunchOutcome, root: Option<u32>) -> (Protection, Option<LateStatus>) {
    match outcome {
        #[cfg(unix)]
        LaunchOutcome::Shim { listener, pid_file } => {
            let status = root.map_or_else(String::new, |root| listener.receive(root, STATUS_WAIT));
            let late_status = remove_unless_status_missing(&status, pid_file)
                .map(|pid_file| LateStatus { listener, pid_file });
            (protection_from(&status), late_status)
        }
        LaunchOutcome::NotHidden(reason) => (Protection::NotHidden(reason), None),
    }
}

/// Removes the pid file of a shim that reported; a shim that did not report
/// may still write it, so its file is given back.
#[cfg_attr(
    not(unix),
    allow(dead_code, reason = "only a Unix system starts the shim")
)]
fn remove_unless_status_missing(status: &str, pid_file: PathBuf) -> Option<PathBuf> {
    if status.is_empty() {
        return Some(pid_file);
    }
    let _ = fs::remove_file(pid_file);
    None
}

#[cfg_attr(
    not(unix),
    allow(dead_code, reason = "only a Unix system starts the shim")
)]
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

/// Starts the office's helper programs through `confinement`, which the
/// server fills once it has built it; until then no helper starts.
#[must_use]
pub fn helper_launch(confinement: Arc<OnceLock<Arc<SessionConfinement>>>) -> HelperLaunch {
    HelperLaunch::new(move |program| {
        let confinement = confinement
            .get()
            .ok_or_else(|| format!("{NOT_STARTED_UNHIDDEN}: the server is still starting"))?;
        let (program, arguments) = confinement
            .hidden_command(&program.to_string_lossy(), Vec::new())
            .map_err(|reason| format!("{NOT_STARTED_UNHIDDEN}: {}", reason.words()))?;
        let arguments = arguments.into_iter().map(OsString::from).collect();
        Ok((program.into(), arguments))
    })
}

#[cfg_attr(
    not(unix),
    allow(dead_code, reason = "only a Unix system starts the shim")
)]
fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
#[path = "session_confinement.tests.rs"]
mod tests;
