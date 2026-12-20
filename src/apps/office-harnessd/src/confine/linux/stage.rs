// SPDX-License-Identifier: AGPL-3.0-or-later

//! The stage of the shim (0080 D3 and D5, as amended): it makes a user
//! namespace where the user is root, a mount namespace, and a PID
//! namespace; it makes the mounts; and it starts the first process of the
//! PID namespace, which checks the mounts and starts the program. It writes
//! the pid file and the status file that the server reads, tells the shim
//! the verdict, forwards a stop to the first process, and exits as the
//! program did.

use std::env;
use std::fs::File;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::process::{Child, Command, ExitCode};

use nix::fcntl::OFlag;
use nix::sched::CloneFlags;
use nix::sys::prctl;
use nix::sys::signal::Signal;
use nix::sys::signalfd::SignalFd;
use nix::unistd::{getgid, getuid, pipe2};

use super::mounts::{self, MountPlan};
use super::namespaces::{enter, map_one};
use super::pipes::{RELEASE, inherit, read_verdict, send_verdict_on, take_end};
use super::relay::relay;
use super::signals::read_signals;
use crate::confine::CONFINE_INIT;
use crate::confine::arguments::{InitArguments, ShimArguments};
use crate::confine::cause::{Cause, STARTED};
use crate::confine::session_files::SessionFiles;

const ROOT: u32 = 0;

/// Runs the stage and gives its exit code: the program's, or the code of
/// the cause when the session could not start hidden.
pub fn run(arguments: &ShimArguments) -> ExitCode {
    // The session ends with the shim, also when the shim ends first.
    let _ = prctl::set_pdeathsig(Signal::SIGKILL);
    // Taken before the first process mounts the process list of the new
    // PID namespace, where this process has no entry.
    let verdict_pipe = arguments.verdict_fd.and_then(take_end);
    let mut files = SessionFiles::open(arguments);
    let started = start(arguments, &mut files);
    if let Some(pipe) = verdict_pipe {
        send_verdict_on(pipe, started.as_ref().map(|_| ()).map_err(|cause| *cause));
    }
    match started {
        Ok(session) => relay(session.first_process, session.signals),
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
    #[cfg(feature = "confine-fault")]
    fault_for_tests(arguments)?;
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

/// The fault that a test asks for in `hooks/confine-fault`: the name of a
/// cause, or `hang`, which waits past the server's wait for the status.
#[cfg(feature = "confine-fault")]
fn fault_for_tests(arguments: &ShimArguments) -> Result<(), Cause> {
    const FAULT_FILE: &str = "hooks/confine-fault";
    const HANG: &str = "hang";
    const HANG_TIME: std::time::Duration = std::time::Duration::from_secs(8);

    let Ok(fault) = std::fs::read_to_string(arguments.data_folder.join(FAULT_FILE)) else {
        return Ok(());
    };
    let fault = fault.trim();
    if fault == HANG {
        std::thread::sleep(HANG_TIME);
        return Err(Cause::Unexpected);
    }
    Err(Cause::from_name(fault).unwrap_or(Cause::Unexpected))
}
