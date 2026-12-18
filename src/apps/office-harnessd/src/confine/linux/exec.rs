// SPDX-License-Identifier: AGPL-3.0-or-later

//! The last step before the program: a started process keeps the signal
//! mask of its parent, and the first process blocks the signals it reads.
//! This step opens them again and becomes the program, with the same pid.

use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

use super::signals::unblock;

const NOT_STARTED_EXIT_CODE: u8 = 127;

/// Becomes the program; returns only when it cannot start.
pub fn run(program: &[OsString]) -> ExitCode {
    let Some((name, arguments)) = program.split_first() else {
        return ExitCode::from(NOT_STARTED_EXIT_CODE);
    };
    unblock();
    let error = Command::new(name).args(arguments).exec();
    eprintln!(
        "office-harnessd: cannot start {}: {error}",
        name.to_string_lossy()
    );
    ExitCode::from(NOT_STARTED_EXIT_CODE)
}
