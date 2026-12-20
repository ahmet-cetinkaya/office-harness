// SPDX-License-Identifier: AGPL-3.0-or-later

//! The signals that the shim and its first process read instead of dying of
//! them. They are blocked before a child is spawned, so none is lost; a
//! child keeps the mask, and `confine-exec` opens them again before the
//! program starts.

use nix::sys::signal::{SigSet, Signal};
use nix::sys::signalfd::{SfdFlags, SignalFd};

/// A signal sent by a process with `kill`, not by the kernel or a terminal.
pub const SENT_BY_A_PROCESS: i32 = nix::libc::SI_USER;

const READ_SIGNALS: [Signal; 7] = [
    Signal::SIGCHLD,
    Signal::SIGTERM,
    Signal::SIGHUP,
    // A terminal sends these to the whole foreground group, the program
    // included, so the shim and its first process only must not die of them.
    Signal::SIGINT,
    Signal::SIGQUIT,
    Signal::SIGTSTP,
    Signal::SIGPIPE,
];

/// Blocks the read signals and opens a descriptor that reads them; the
/// descriptor closes when a program starts.
///
/// # Errors
/// The OS error of the mask or of the descriptor.
pub fn read_signals() -> nix::Result<SignalFd> {
    let set = read_set();
    set.thread_block()?;
    SignalFd::with_flags(&set, SfdFlags::SFD_CLOEXEC)
}

/// Unblocks the read signals again, so a signal can end this process.
pub fn unblock() {
    let _ = read_set().thread_unblock();
}

fn read_set() -> SigSet {
    let mut set = SigSet::empty();
    for signal in READ_SIGNALS {
        set.add(signal);
    }
    set
}

/// The signal that a read gave, when it is one the shim knows.
#[must_use]
pub fn signal_of(info: &nix::sys::signalfd::siginfo) -> Option<Signal> {
    i32::try_from(info.ssi_signo)
        .ok()
        .and_then(|number| Signal::try_from(number).ok())
}
