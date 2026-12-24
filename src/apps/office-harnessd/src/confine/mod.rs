// SPDX-License-Identifier: AGPL-3.0-or-later

//! The shim that starts an agent session with the private folder hidden from
//! its file reads (0080/FR-002, D3). The server runs it as a hidden
//! subcommand; `main` dispatches it before any thread starts, because a
//! process with more than one thread cannot make a user namespace.

pub mod arguments;
pub mod cause;
pub mod installed_program;
pub mod mount_aliases;
pub mod program_process;
pub mod seatbelt;
#[cfg(unix)]
mod session_files;
#[cfg(unix)]
pub mod status_channel;

#[cfg(target_os = "linux")]
mod cover;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

use std::ffi::OsString;
use std::process::ExitCode;

use arguments::{InitArguments, ShimArguments};
#[cfg(not(target_os = "linux"))]
use cause::Cause;

/// The subcommand that starts a session through the shim.
pub const CONFINE: &str = "confine";
/// The subcommand of the stage that makes the namespaces for the shim.
pub const CONFINE_STAGE: &str = "confine-stage";
/// The subcommand of the first process inside the namespaces.
pub const CONFINE_INIT: &str = "confine-init";
/// The subcommand that becomes the program, with the signals that the shim
/// reads open again.
pub const CONFINE_EXEC: &str = "confine-exec";

const USAGE_EXIT_CODE: u8 = 2;

/// Whether a session on this system starts through the shim: on Linux, and
/// on macOS while its switch is on (A9).
#[must_use]
pub const fn hides_sessions_on_this_system() -> bool {
    #[cfg(target_os = "linux")]
    return true;
    #[cfg(target_os = "macos")]
    return macos::HIDING_IS_ON;
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    return false;
}

/// Runs `confine` with the arguments after the subcommand.
pub fn run_shim(arguments: &[OsString]) -> ExitCode {
    match ShimArguments::parse(arguments) {
        Ok(parsed) if parsed.prints_profile => print_profile(&parsed),
        Ok(parsed) => start_shim(&parsed),
        Err(error) => usage_failure(&error),
    }
}

/// Runs `confine-stage` with the arguments after the subcommand.
pub fn run_stage(arguments: &[OsString]) -> ExitCode {
    match ShimArguments::parse(arguments) {
        Ok(parsed) => start_stage(&parsed),
        Err(error) => usage_failure(&error),
    }
}

/// Runs `confine-init` with the arguments after the subcommand.
pub fn run_init(arguments: &[OsString]) -> ExitCode {
    match InitArguments::parse(arguments) {
        Ok(parsed) => start_init(&parsed),
        Err(error) => usage_failure(&error),
    }
}

/// Runs `confine-exec -- <program> <arguments>`.
pub fn run_exec(arguments: &[OsString]) -> ExitCode {
    let program = arguments
        .split_first()
        .filter(|(separator, _)| *separator == "--")
        .map(|(_, program)| program);
    match program {
        Some(program) => start_exec(program),
        None => usage_failure(&arguments::ArgumentError::NoProgram),
    }
}

fn print_profile(arguments: &ShimArguments) -> ExitCode {
    let Ok(data_folder) = arguments.data_folder.canonicalize() else {
        eprintln!("office-harnessd confine: the data folder is not found");
        return ExitCode::from(USAGE_EXIT_CODE);
    };
    print!(
        "{}",
        seatbelt::profile(&data_folder, arguments.instructions_file.as_deref())
    );
    ExitCode::SUCCESS
}

fn usage_failure(error: &arguments::ArgumentError) -> ExitCode {
    eprintln!("office-harnessd confine: {error}");
    ExitCode::from(USAGE_EXIT_CODE)
}

#[cfg(target_os = "linux")]
fn start_shim(arguments: &ShimArguments) -> ExitCode {
    linux::shim::run(arguments)
}

#[cfg(target_os = "linux")]
fn start_stage(arguments: &ShimArguments) -> ExitCode {
    linux::stage::run(arguments)
}

#[cfg(target_os = "linux")]
fn start_init(arguments: &InitArguments) -> ExitCode {
    linux::init::run(arguments)
}

#[cfg(target_os = "linux")]
fn start_exec(program: &[OsString]) -> ExitCode {
    linux::exec::run(program)
}

#[cfg(not(target_os = "linux"))]
fn start_exec(_program: &[OsString]) -> ExitCode {
    ExitCode::from(Cause::NamespacesOff.exit_code())
}

#[cfg(target_os = "macos")]
fn start_shim(arguments: &ShimArguments) -> ExitCode {
    macos::run(arguments)
}

/// This system has no mechanism the shim can use.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn start_shim(_arguments: &ShimArguments) -> ExitCode {
    ExitCode::from(Cause::NamespacesOff.exit_code())
}

#[cfg(not(target_os = "linux"))]
fn start_stage(_arguments: &ShimArguments) -> ExitCode {
    ExitCode::from(Cause::NamespacesOff.exit_code())
}

#[cfg(not(target_os = "linux"))]
fn start_init(_arguments: &InitArguments) -> ExitCode {
    ExitCode::from(Cause::NamespacesOff.exit_code())
}
