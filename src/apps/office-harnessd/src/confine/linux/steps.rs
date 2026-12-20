// SPDX-License-Identifier: AGPL-3.0-or-later

//! How a step of the shim starts the next one.

use std::env;
use std::os::unix::process::CommandExt;
use std::process::Command;

/// The running program by its process entry: the kernel keeps it while it
/// runs, so a step starts also after its file was removed (a login copy
/// that the person turned off, or an update).
const OWN_PROGRAM: &str = "/proc/self/exe";

/// A command that runs this program again, under the name that this step
/// was started with, so the command line of each step still names the
/// program that the server knows as its shim.
#[must_use]
pub fn next_step() -> Command {
    let mut command = Command::new(OWN_PROGRAM);
    if let Some(name) = env::args_os().next() {
        command.arg0(name);
    }
    command
}
