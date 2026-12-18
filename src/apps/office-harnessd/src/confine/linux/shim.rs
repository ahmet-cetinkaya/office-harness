// SPDX-License-Identifier: AGPL-3.0-or-later

//! The shim process (0080 D3, as amended): it makes a user namespace where
//! the user is root, a mount namespace, and a PID namespace; it makes the
//! mounts; and it starts the first process of the PID namespace, which
//! checks the mounts and starts the program. It writes the pid file and the
//! status file that the server reads, forwards a stop to the first process,
//! and exits as the program did.

use std::env;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, ExitCode, ExitStatus};

use nix::fcntl::{FcntlArg, FdFlag, OFlag, fcntl};
use nix::sched::CloneFlags;
use nix::sys::signal::{Signal, kill, raise};
use nix::sys::signalfd::SignalFd;
use nix::unistd::{Pid, getgid, getuid, pipe2};

use super::mounts::{self, MountPlan};
use super::namespaces::{enter, map_one};
use super::signals::{SENT_BY_A_PROCESS, read_signals, signal_of, unblock};
use crate::confine::CONFINE_INIT;
use crate::confine::arguments::{InitArguments, ShimArguments};
use crate::confine::cause::{Cause, STARTED};

const FILE_MODE: u32 = 0o600;
const ROOT: u32 = 0;
const SIGNAL_EXIT_BASE: i32 = 128;
const FAILURE_EXIT_CODE: u8 = 1;
/// The byte that the first process sends when its check passed.
pub const CHECK_PASSED: u8 = 0;
/// The byte that lets the first process go on.
pub const RELEASE: u8 = 1;

/// Runs the shim and gives its exit code: the program's, or the code of
/// the cause when the session could not start hidden.
pub fn run(arguments: &ShimArguments) -> ExitCode {
    let mut files = SessionFiles::open(arguments);
    match start(arguments, &mut files) {
        Ok(session) => session.serve(),
        Err(cause) => {
            files.write_status(cause.name());
            ExitCode::from(cause.exit_code())
        }
    }
}

/// The first process and what the shim reads its end from.
struct Session {
    first_process: Child,
    signals: SignalFd,
}

fn start(arguments: &ShimArguments, files: &mut SessionFiles) -> Result<Session, Cause> {
    let user = getuid().as_raw();
    let group = getgid().as_raw();
    let program = env::current_exe().map_err(|_| Cause::Unexpected)?;
    let working_folder = env::current_dir().ok();
    let data_folder = arguments
        .data_folder
        .canonicalize()
        .map_err(|_| Cause::FolderNotFound)?;
    let plan = mounts::plan(&data_folder)?;
    let signals = read_signals().map_err(|_| Cause::Unexpected)?;
    enter(CloneFlags::CLONE_NEWUSER | CloneFlags::CLONE_NEWNS | CloneFlags::CLONE_NEWPID)?;
    map_one((ROOT, ROOT), (user, group))?;
    mounts::apply(&plan)?;
    // A working folder keeps the mount it was opened on; entering it again
    // puts it on the new mounts.
    if let Some(folder) = &working_folder {
        let _ = env::set_current_dir(folder);
    }
    let first_process = spawn_first_process(arguments, &plan, &program, (user, group), files)?;
    Ok(Session {
        first_process,
        signals,
    })
}

/// Starts the first process, lets it go once the pid file names it, and
/// waits for the result of its check.
fn spawn_first_process(
    arguments: &ShimArguments,
    plan: &MountPlan,
    program: &Path,
    (user, group): (u32, u32),
    files: &mut SessionFiles,
) -> Result<Child, Cause> {
    let (sync_read, sync_write) = pipe2(OFlag::O_CLOEXEC).map_err(|_| Cause::Unexpected)?;
    let (report_read, report_write) = pipe2(OFlag::O_CLOEXEC).map_err(|_| Cause::Unexpected)?;
    inherit(&sync_read)?;
    inherit(&report_write)?;
    let init = InitArguments {
        is_probe: arguments.is_probe,
        covered: plan.private_covers.clone(),
        sync_fd: sync_read.as_raw_fd(),
        report_fd: report_write.as_raw_fd(),
        user,
        group,
        program: arguments.program.clone(),
    };
    let child = Command::new(program)
        .arg(CONFINE_INIT)
        .args(init.to_arguments())
        .spawn()
        .map_err(|_| Cause::Unexpected)?;
    drop(sync_read);
    drop(report_write);
    files.write_pid(child.id());
    // The first process waits for this byte before it changes anything.
    File::from(sync_write)
        .write_all(&[RELEASE])
        .map_err(|_| Cause::Unexpected)?;
    read_verdict(report_read)?;
    files.write_status(STARTED);
    Ok(child)
}

/// Lets the child keep this end of a pipe across its start.
fn inherit(end: &OwnedFd) -> Result<(), Cause> {
    fcntl(end.as_raw_fd(), FcntlArg::F_SETFD(FdFlag::empty()))
        .map(|_| ())
        .map_err(|_| Cause::Unexpected)
}

/// The one byte of the first process: its check passed, or the code of the
/// cause. No byte means it ended before it could tell.
fn read_verdict(report: OwnedFd) -> Result<(), Cause> {
    let mut byte = [0_u8; 1];
    match File::from(report).read(&mut byte) {
        Ok(1) if byte[0] == CHECK_PASSED => Ok(()),
        Ok(1) => Err(Cause::from_exit_code(i32::from(byte[0])).unwrap_or(Cause::Unexpected)),
        _ => Err(Cause::Unexpected),
    }
}

impl Session {
    /// Forwards a stop to the first process until it ends, then ends the
    /// same way.
    fn serve(mut self) -> ExitCode {
        let first_pid = Pid::from_raw(i32::try_from(self.first_process.id()).unwrap_or(0));
        loop {
            let info = match self.signals.read_signal() {
                Ok(Some(info)) => info,
                Ok(None) => continue,
                Err(_) => return self.wait_and_mirror(),
            };
            match signal_of(&info) {
                Some(Signal::SIGCHLD) => {
                    if let Ok(Some(status)) = self.first_process.try_wait() {
                        return mirror(status);
                    }
                }
                Some(Signal::SIGTERM) if info.ssi_code == SENT_BY_A_PROCESS => {
                    let _ = kill(first_pid, Signal::SIGTERM);
                }
                // A hangup of the terminal comes from the kernel to this
                // process alone; the session must end with it.
                Some(Signal::SIGHUP) => {
                    let _ = kill(first_pid, Signal::SIGHUP);
                }
                _ => {}
            }
        }
    }

    fn wait_and_mirror(mut self) -> ExitCode {
        self.first_process
            .wait()
            .map_or(ExitCode::from(FAILURE_EXIT_CODE), mirror)
    }
}

/// Ends as the first process ended: with its code, or of its signal.
fn mirror(status: ExitStatus) -> ExitCode {
    if let Some(code) = status.code() {
        return ExitCode::from(u8::try_from(code).unwrap_or(FAILURE_EXIT_CODE));
    }
    let Some(number) = status.signal() else {
        return ExitCode::from(FAILURE_EXIT_CODE);
    };
    if let Ok(signal) = Signal::try_from(number) {
        unblock();
        let _ = raise(signal);
    }
    ExitCode::from(u8::try_from(SIGNAL_EXIT_BASE + number).unwrap_or(FAILURE_EXIT_CODE))
}

/// The pid file and the status file of the session, opened before the
/// mounts make `hooks/` read-only. A write that fails leaves the file
/// short, which the server reads as a start that is not hidden.
struct SessionFiles {
    pid: Option<File>,
    status: Option<File>,
}

impl SessionFiles {
    fn open(arguments: &ShimArguments) -> Self {
        Self {
            pid: arguments.pid_file.as_deref().and_then(open_owner_only),
            status: arguments.status_file.as_deref().and_then(open_owner_only),
        }
    }

    fn write_pid(&mut self, pid: u32) {
        write_line(self.pid.as_mut(), &pid.to_string());
    }

    fn write_status(&mut self, text: &str) {
        write_line(self.status.as_mut(), text);
    }
}

fn open_owner_only(path: &Path) -> Option<File> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(FILE_MODE)
        .open(path)
        .ok()
}

fn write_line(file: Option<&mut File>, text: &str) {
    if let Some(file) = file {
        let _ = writeln!(file, "{text}").and_then(|()| file.flush());
    }
}
