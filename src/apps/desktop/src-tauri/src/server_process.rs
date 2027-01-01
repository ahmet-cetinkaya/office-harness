// SPDX-License-Identifier: AGPL-3.0-or-later

//! Starts the office server so that it outlives the app (FR-001, FR-026), and
//! asks the sidecar to register itself as a login item (FR-002, plan D13).

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::thread;

use thiserror::Error;
use wire::{
    DEVELOPMENT_BUILD_ARGUMENT, IS_DEVELOPMENT_BUILD, LOGIN_START_NOT_REGISTERED_EXIT_CODE,
};

use crate::system_programs::leave_app;

const SIDECAR_NAME: &str = "office-harnessd";
const REGISTER_ARGUMENT: &str = "register";
/// Registers only on a first start or a new version, and never after the
/// user's `unregister` (plan D13).
const AT_APP_START_ARGUMENT: &str = "--at-app-start";
const STATUS_ARGUMENT: &str = "status";

#[derive(Debug, Error)]
pub enum StartServerError {
    #[error("the app cannot find its own folder: {0}")]
    NoAppFolder(io::Error),
    #[error("the server program could not be started: {0}")]
    Spawn(io::Error),
}

#[derive(Debug, Error)]
pub enum LoginStartError {
    #[error("the app cannot find its own folder: {0}")]
    NoAppFolder(io::Error),
    #[error("the server program could not be run: {0}")]
    Run(io::Error),
    #[error("the server program could not change the login item: {0}")]
    Failed(String),
}

/// The sidecar sits next to the app. The app may be started through a
/// symlink, so the path comes from the real file.
fn locate_sidecar() -> io::Result<PathBuf> {
    let app = std::env::current_exe().and_then(std::fs::canonicalize)?;
    Ok(sidecar_path(&app))
}

/// The build id of the sidecar (0048/FR-004), read once: hashing the program
/// file takes a moment, and the file does not change while the app runs.
/// `None` when the sidecar cannot be read.
pub fn sidecar_build_id() -> Option<&'static str> {
    static BUILD_ID: OnceLock<Option<String>> = OnceLock::new();
    BUILD_ID
        .get_or_init(|| {
            locate_sidecar()
                .and_then(|sidecar| wire::program_build_id(&sidecar))
                .ok()
        })
        .as_deref()
}

/// The exit code of a server that finds another one running for the same data
/// folder; it is `ALREADY_RUNNING_EXIT_CODE` of the server.
pub const ALREADY_RUNNING_EXIT_CODE: i32 = 75;

/// Set once the started server process has ended, to its exit code, or to none
/// when the system ended it without one.
pub type ServerExit = Arc<OnceLock<Option<i32>>>;

/// Starts the sidecar that sits next to the app, as a process of its own. The
/// exit it returns is set when that process has ended.
pub fn start_detached() -> Result<ServerExit, StartServerError> {
    let mut command = sidecar_command(&locate_sidecar().map_err(StartServerError::NoAppFolder)?);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "linux")]
    if crate::file_dialogs::is_set_by_app() {
        command.env_remove(crate::file_dialogs::PORTAL_VARIABLE);
    }
    detach(&mut command);
    let mut child = command.spawn().map_err(StartServerError::Spawn)?;
    let exit = ServerExit::default();
    let exit_to_set = Arc::clone(&exit);
    // The server keeps running after the app. This collects the exit status of
    // a server that stops while the app is still open, and tells the start
    // that waits for it.
    thread::spawn(move || {
        let code = child.wait().ok().and_then(|status| status.code());
        let _ = exit_to_set.set(code);
    });
    Ok(exit)
}

/// Brings the login copy up to date, then starts the sidecar. On Windows the
/// app start cannot replace a copy that a server runs from, so an older build
/// would start again at the next login; once that server has stopped, for
/// example after a Restart, the copy is free (0048). A failed refresh is
/// logged and the start goes on.
pub fn start_with_fresh_login_copy() -> Result<ServerExit, StartServerError> {
    start_after_refresh(refresh_login_start, start_detached)
}

fn start_after_refresh<Started>(
    refresh: impl FnOnce() -> Result<(), LoginStartError>,
    start: impl FnOnce() -> Result<Started, StartServerError>,
) -> Result<Started, StartServerError> {
    report_login_start_failure(refresh());
    start()
}

/// A failure here must not stop the app; the access panel shows the state
/// and offers the action again.
pub fn refresh_login_start_quietly() {
    report_login_start_failure(refresh_login_start());
}

fn report_login_start_failure(outcome: Result<(), LoginStartError>) {
    if let Err(error) = outcome {
        eprintln!("office-harness could not register the server for login: {error}");
    }
}

/// Asks the sidecar to copy itself to a stable place and start that copy at
/// login. It is safe to repeat, and a new app version makes a new copy.
pub fn register_login_start() -> Result<(), LoginStartError> {
    let answer = run_sidecar(&[REGISTER_ARGUMENT])?;
    answer_to_success(&answer)
}

/// As `register_login_start`, but only on the first start of the app or of a
/// new version, and not after `office-harnessd unregister` (plan D13). A copy
/// of this version with other bytes is replaced by the sidecar (0048/FR-001).
pub fn refresh_login_start() -> Result<(), LoginStartError> {
    let answer = run_sidecar(&[REGISTER_ARGUMENT, AT_APP_START_ARGUMENT])?;
    answer_to_success(&answer)
}

/// Whether a login item for the server exists.
pub fn is_login_start_registered() -> Result<bool, LoginStartError> {
    let answer = run_sidecar(&[STATUS_ARGUMENT])?;
    answer_to_registered(&answer)
}

/// A development build of the app can find a release build of the server beside
/// it, which would open the office of the installed app. That server does not
/// know the argument, so it ends first.
fn sidecar_command(program: &Path) -> Command {
    let mut command = Command::new(program);
    if IS_DEVELOPMENT_BUILD {
        command.arg(DEVELOPMENT_BUILD_ARGUMENT);
    }
    command
}

/// What a finished sidecar left behind.
struct SidecarAnswer {
    exit_code: Option<i32>,
    stderr: String,
}

fn run_sidecar(arguments: &[&str]) -> Result<SidecarAnswer, LoginStartError> {
    let program = locate_sidecar().map_err(LoginStartError::NoAppFolder)?;
    let mut command = sidecar_command(&program);
    command.args(arguments).stdin(Stdio::null());
    // The sidecar asks `systemctl`, which does not start with the libraries of
    // an AppImage: the login item would then miss its restart after a failure.
    leave_app(&mut command);
    let output = command.output().map_err(LoginStartError::Run)?;
    Ok(SidecarAnswer {
        exit_code: output.status.code(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    })
}

fn answer_to_success(answer: &SidecarAnswer) -> Result<(), LoginStartError> {
    if answer.exit_code == Some(0) {
        return Ok(());
    }
    Err(failure(answer))
}

fn answer_to_registered(answer: &SidecarAnswer) -> Result<bool, LoginStartError> {
    match answer.exit_code {
        Some(0) => Ok(true),
        Some(code) if code == i32::from(LOGIN_START_NOT_REGISTERED_EXIT_CODE) => Ok(false),
        _ => Err(failure(answer)),
    }
}

fn failure(answer: &SidecarAnswer) -> LoginStartError {
    let reason = if answer.stderr.is_empty() {
        "it gave no reason"
    } else {
        &answer.stderr
    };
    LoginStartError::Failed(reason.to_owned())
}

fn sidecar_path(app: &Path) -> PathBuf {
    let file_name = format!("{SIDECAR_NAME}{}", std::env::consts::EXE_SUFFIX);
    app.with_file_name(file_name)
}

/// A new process group, so a signal to the app's group (a terminal's Ctrl+C)
/// does not reach the server.
#[cfg(unix)]
pub(crate) fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(windows)]
pub(crate) fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    // No new process group: that would make the server and every agent
    // ignore Ctrl+C, which a stop sends first.
    command.creation_flags(DETACHED_PROCESS);
}

#[cfg(test)]
#[path = "server_process.tests.rs"]
mod tests;
