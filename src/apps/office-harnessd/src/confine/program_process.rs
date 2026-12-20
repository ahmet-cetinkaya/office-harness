// SPDX-License-Identifier: AGPL-3.0-or-later

//! Which process of a session is its program (0080 D7): the office records
//! the agent's program, not the shim that starts it.

use std::ffi::OsString;

use super::{CONFINE, CONFINE_EXEC, CONFINE_INIT, CONFINE_STAGE};

const SHIM_STEPS: [&str; 4] = [CONFINE, CONFINE_STAGE, CONFINE_INIT, CONFINE_EXEC];
/// The name of the shim when the server started it from the running
/// program's process entry, after the program's file was removed (B3).
const RUNNING_PROGRAM: &str = "/proc/self/exe";

/// The root when it is not a step of the shim (a session started without
/// the shim, or a shim that became the program), else the first descendant
/// that is not one. `None` while the program has not started yet.
pub fn program_process(
    root: u32,
    descendants: &[u32],
    is_shim_step: impl Fn(u32) -> bool,
) -> Option<u32> {
    if !is_shim_step(root) {
        return Some(root);
    }
    descendants.iter().copied().find(|pid| !is_shim_step(*pid))
}

/// Whether a command line is a step of this program's shim: its program is
/// `own_program`, or the running program's process entry, and its first
/// argument names a step.
#[must_use]
pub fn is_shim_command(command: &[OsString], own_program: &OsString) -> bool {
    let [program, step, ..] = command else {
        return false;
    };
    (program == own_program || program == RUNNING_PROGRAM)
        && SHIM_STEPS.iter().any(|name| step == name)
}

/// Reads the command line of a process. The first process of a session
/// refuses reads of its memory, but its command line stays readable.
#[cfg(target_os = "linux")]
#[must_use]
pub fn command_of(pid: u32) -> Vec<OsString> {
    use std::os::unix::ffi::OsStrExt;

    let Ok(bytes) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return Vec::new();
    };
    bytes
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| std::ffi::OsStr::from_bytes(part).to_owned())
        .collect()
}

/// No other system starts a session through the shim's steps.
#[cfg(not(target_os = "linux"))]
#[must_use]
pub fn command_of(_pid: u32) -> Vec<OsString> {
    Vec::new()
}

#[cfg(test)]
#[path = "program_process.tests.rs"]
mod tests;
