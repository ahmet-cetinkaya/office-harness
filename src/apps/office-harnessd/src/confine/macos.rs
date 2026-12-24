// SPDX-License-Identifier: AGPL-3.0-or-later

//! The macOS shim (0080 D4, as amended): the program runs under the sandbox
//! profile of `seatbelt` through `sandbox-exec`. It is behind a switch that
//! stays off until a run on macOS shows that the agents and their tools work
//! inside it (A9); until then a session starts not hidden.

use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

use super::arguments::ShimArguments;
use super::cause::{Cause, STARTED};
use super::seatbelt;
use super::session_files::SessionFiles;
use super::status_channel;

/// Off (A9): `scripts/confine-macos-smoke.sh` on a Mac is the evidence that
/// turns it on.
pub const HIDING_IS_ON: bool = false;
const SANDBOX_PROGRAM: &str = "/usr/bin/sandbox-exec";
const NOT_STARTED_EXIT_CODE: u8 = 127;

pub fn run(arguments: &ShimArguments) -> ExitCode {
    if HIDING_IS_ON {
        run_hidden(arguments)
    } else {
        run_unhidden(arguments)
    }
}

fn run_unhidden(arguments: &ShimArguments) -> ExitCode {
    status_channel::tell(
        arguments.status_address.as_ref(),
        Cause::NamespacesOff.name(),
    );
    if arguments.is_probe || arguments.only_hidden {
        return ExitCode::from(Cause::NamespacesOff.exit_code());
    }
    // The agent still starts (A2), not hidden.
    let error = Command::new(&arguments.program[0])
        .args(&arguments.program[1..])
        .exec();
    eprintln!("office-harnessd: cannot start the program: {error}");
    ExitCode::from(NOT_STARTED_EXIT_CODE)
}

fn run_hidden(arguments: &ShimArguments) -> ExitCode {
    let mut files = SessionFiles::open(arguments);
    let Ok(data_folder) = arguments.data_folder.canonicalize() else {
        status_channel::tell(
            arguments.status_address.as_ref(),
            Cause::FolderNotFound.name(),
        );
        return ExitCode::from(Cause::FolderNotFound.exit_code());
    };
    let profile = seatbelt::profile(&data_folder, arguments.instructions_file.as_deref());
    if arguments.is_probe {
        let passed = Command::new(SANDBOX_PROGRAM)
            .args(["-p", &profile, "/usr/bin/true"])
            .status()
            .is_ok_and(|status| status.success());
        let cause = if passed {
            None
        } else {
            Some(Cause::MountRefused)
        };
        return cause.map_or(ExitCode::SUCCESS, |cause| ExitCode::from(cause.exit_code()));
    }
    // The sandbox program becomes the agent, so this pid stays the session's.
    files.write_pid(std::process::id());
    status_channel::tell(arguments.status_address.as_ref(), STARTED);
    let error = Command::new(SANDBOX_PROGRAM)
        .arg("-p")
        .arg(&profile)
        .args(&arguments.program)
        .exec();
    eprintln!("office-harnessd: cannot start the sandbox: {error}");
    ExitCode::from(NOT_STARTED_EXIT_CODE)
}

#[cfg(test)]
#[path = "macos.tests.rs"]
mod tests;
