// SPDX-License-Identifier: AGPL-3.0-or-later

//! The relay of the shim and its stage: each forwards a stop to its child
//! and ends as the child ended.

use std::os::unix::process::ExitStatusExt;
use std::process::{Child, ExitCode, ExitStatus};

use nix::sys::signal::{Signal, kill, raise};
use nix::sys::signalfd::SignalFd;
use nix::unistd::Pid;

use super::signals::{SENT_BY_A_PROCESS, signal_of, unblock};

const SIGNAL_EXIT_BASE: i32 = 128;
const FAILURE_EXIT_CODE: u8 = 1;

/// Forwards a stop that a process sent, and every hangup, to `child` until
/// it ends, then ends the same way.
pub fn relay(mut child: Child, mut signals: SignalFd) -> ExitCode {
    let child_pid = Pid::from_raw(i32::try_from(child.id()).unwrap_or(0));
    loop {
        let info = match signals.read_signal() {
            Ok(Some(info)) => info,
            Ok(None) => continue,
            Err(_) => {
                return child
                    .wait()
                    .map_or(ExitCode::from(FAILURE_EXIT_CODE), mirror);
            }
        };
        match signal_of(&info) {
            Some(Signal::SIGCHLD) => {
                if let Ok(Some(status)) = child.try_wait() {
                    return mirror(status);
                }
            }
            Some(Signal::SIGTERM) if info.ssi_code == SENT_BY_A_PROCESS => {
                let _ = kill(child_pid, Signal::SIGTERM);
            }
            // A hangup of the terminal comes from the kernel to the session
            // leader alone; the session must end with it.
            Some(Signal::SIGHUP) => {
                let _ = kill(child_pid, Signal::SIGHUP);
            }
            _ => {}
        }
    }
}

/// Ends as the child ended: with its code, or of its signal.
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
