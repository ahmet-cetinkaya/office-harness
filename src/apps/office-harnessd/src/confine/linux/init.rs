// SPDX-License-Identifier: AGPL-3.0-or-later

//! The first process of the PID namespace (0080 D3, as amended). It is root
//! of the shim's user namespace, so it can mount a fresh process list. It
//! checks that every path to the private folder shows an empty folder,
//! enters a user namespace of its own that maps the real user back, and
//! starts the program as that user, without capabilities and unable to gain
//! any. It reaps every process of the namespace and ends with the program.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use nix::fcntl::{FcntlArg, FdFlag, fcntl};
use nix::mount::{MsFlags, mount};
use nix::sched::CloneFlags;
use nix::sys::prctl;
use nix::sys::signal::{Signal, kill};
use nix::sys::signalfd::SignalFd;
use nix::sys::statfs::{TMPFS_MAGIC, statfs};
use nix::sys::wait::{WaitPidFlag, WaitStatus, waitpid};
use nix::unistd::{Pid, close, read};

use super::namespaces::{enter, map_one};
use super::shim::CHECK_PASSED;
use super::signals::{SENT_BY_A_PROCESS, read_signals, signal_of};
use crate::confine::CONFINE_EXEC;
use crate::confine::arguments::InitArguments;
use crate::confine::cause::Cause;

const PROCESS_LIST: &str = "/proc";
const OWN_DESCRIPTORS: &str = "/proc/self/fd";
const ROOT: u32 = 0;
const FIRST_FREE_DESCRIPTOR: i32 = 3;
const SIGNAL_EXIT_BASE: i32 = 128;
const NOT_STARTED_EXIT_CODE: u8 = 127;
const FAILURE_EXIT_CODE: u8 = 1;

/// Runs the first process and gives the program's exit code.
pub fn run(arguments: &InitArguments) -> ExitCode {
    // The namespace ends with the shim, also when the shim ends first.
    let _ = prctl::set_pdeathsig(Signal::SIGKILL);
    let Ok(signals) = read_signals() else {
        return ExitCode::from(Cause::Unexpected.exit_code());
    };
    if !wait_for_release(arguments.sync_fd) {
        return ExitCode::from(Cause::Unexpected.exit_code());
    }
    let verdict = prepare(arguments);
    report(arguments.report_fd, verdict);
    if let Err(cause) = verdict {
        return ExitCode::from(cause.exit_code());
    }
    if arguments.is_probe {
        return ExitCode::SUCCESS;
    }
    keep_descriptors_from_the_program();
    start_program(&arguments.program, signals)
}

/// Waits until the shim wrote the pid file; the end of the pipe means the
/// shim is gone.
fn wait_for_release(sync_fd: i32) -> bool {
    let mut byte = [0_u8; 1];
    let released = matches!(read(sync_fd, &mut byte), Ok(1));
    let _ = close(sync_fd);
    released
}

/// The process list, the check, and the user namespace of the program.
fn prepare(arguments: &InitArguments) -> Result<(), Cause> {
    mount(
        Some("proc"),
        PROCESS_LIST,
        Some("proc"),
        MsFlags::MS_NOSUID | MsFlags::MS_NODEV | MsFlags::MS_NOEXEC,
        None::<&str>,
    )
    .map_err(|_| Cause::ProcessListRefused)?;
    check_covers(&arguments.covered)?;
    check_process_list()?;
    enter(CloneFlags::CLONE_NEWUSER)?;
    map_one((arguments.user, arguments.group), (ROOT, ROOT))?;
    prctl::set_dumpable(false).map_err(|_| Cause::Unexpected)?;
    prctl::set_no_new_privs().map_err(|_| Cause::Unexpected)
}

/// Every path to the private folder shows an empty file system in memory.
fn check_covers(covered: &[PathBuf]) -> Result<(), Cause> {
    if covered.iter().all(|path| is_empty_cover(path)) {
        Ok(())
    } else {
        Err(Cause::CheckFailed)
    }
}

fn is_empty_cover(path: &Path) -> bool {
    let is_memory = statfs(path).is_ok_and(|status| status.filesystem_type() == TMPFS_MAGIC);
    let is_empty = fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_none());
    is_memory && is_empty
}

/// The new process list shows this process alone, as number 1.
fn check_process_list() -> Result<(), Cause> {
    let entries = fs::read_dir(PROCESS_LIST).map_err(|_| Cause::CheckFailed)?;
    let only_this_one = entries.flatten().all(|entry| {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        !name.bytes().all(|byte| byte.is_ascii_digit()) || name == "1"
    });
    if only_this_one {
        Ok(())
    } else {
        Err(Cause::CheckFailed)
    }
}

/// Sends the result of the check to the shim, which writes the status file.
fn report(report_fd: i32, verdict: Result<(), Cause>) {
    let byte = verdict.map_or_else(Cause::exit_code, |()| CHECK_PASSED);
    // A pipe opens again through the process list as a new descriptor.
    let reopened = OpenOptions::new()
        .write(true)
        .open(Path::new(OWN_DESCRIPTORS).join(report_fd.to_string()));
    if let Ok(mut pipe) = reopened {
        let _ = pipe.write_all(&[byte]);
    }
    let _ = close(report_fd);
}

/// Marks every descriptor above the standard three to close when the
/// program starts, so no handle of the shim reaches the session.
fn keep_descriptors_from_the_program() {
    let Ok(entries) = fs::read_dir(OWN_DESCRIPTORS) else {
        return;
    };
    let descriptors: Vec<i32> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .filter(|descriptor| *descriptor >= FIRST_FREE_DESCRIPTOR)
        .collect();
    for descriptor in descriptors {
        let _ = fcntl(descriptor, FcntlArg::F_SETFD(FdFlag::FD_CLOEXEC));
    }
}

/// Starts the program and serves until it ends. The program starts through
/// `confine-exec`, which opens the signals this process blocks.
fn start_program(program: &[std::ffi::OsString], signals: SignalFd) -> ExitCode {
    let spawned = env::current_exe().and_then(|own_program| {
        Command::new(own_program)
            .arg(CONFINE_EXEC)
            .arg("--")
            .args(program)
            .spawn()
    });
    match spawned {
        Ok(child) => {
            let pid = Pid::from_raw(i32::try_from(child.id()).unwrap_or(0));
            // Every process of the namespace is reaped here, the program
            // through `waitpid` too, so the handle is not waited on.
            drop(child);
            serve(pid, signals)
        }
        Err(error) => {
            eprintln!("office-harnessd: cannot start the session: {error}");
            ExitCode::from(NOT_STARTED_EXIT_CODE)
        }
    }
}

/// Forwards a stop that a process sent to the program, reaps every child,
/// and ends with the program's status.
fn serve(program: Pid, mut signals: SignalFd) -> ExitCode {
    loop {
        let info = match signals.read_signal() {
            Ok(Some(info)) => info,
            Ok(None) => continue,
            Err(_) => return wait_for(program),
        };
        match signal_of(&info) {
            Some(Signal::SIGCHLD) => {
                if let Some(code) = reap(program) {
                    return ExitCode::from(code);
                }
            }
            Some(signal @ (Signal::SIGTERM | Signal::SIGHUP))
                if info.ssi_code == SENT_BY_A_PROCESS =>
            {
                let _ = kill(program, signal);
            }
            _ => {}
        }
    }
}

/// Waits for the program alone, when the signals can no longer be read.
fn wait_for(program: Pid) -> ExitCode {
    match waitpid(program, None) {
        Ok(status) => ExitCode::from(code_of(status).unwrap_or(FAILURE_EXIT_CODE)),
        Err(_) => ExitCode::from(FAILURE_EXIT_CODE),
    }
}

/// Reaps every ended child and gives the program's exit code once it ended.
fn reap(program: Pid) -> Option<u8> {
    let mut program_code = None;
    loop {
        match waitpid(None, Some(WaitPidFlag::WNOHANG)) {
            Ok(WaitStatus::StillAlive) | Err(_) => return program_code,
            Ok(status) if status.pid() == Some(program) => {
                program_code = code_of(status).or(program_code);
            }
            Ok(_) => {}
        }
    }
}

/// The exit code of an ended process: its own, or 128 plus its signal.
fn code_of(status: WaitStatus) -> Option<u8> {
    let code = match status {
        WaitStatus::Exited(_, code) => code,
        WaitStatus::Signaled(_, signal, _) => SIGNAL_EXIT_BASE + signal as i32,
        _ => return None,
    };
    Some(u8::try_from(code).unwrap_or(FAILURE_EXIT_CODE))
}
