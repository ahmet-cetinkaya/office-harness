// SPDX-License-Identifier: AGPL-3.0-or-later

//! How the office starts a program of its own for an agent. The server puts
//! the hiding of its private files in front of it (0080/FR-010); a test runs
//! the program as it is.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::process::Command;
use std::sync::Arc;

/// What the reason of a program that was not started says, also on its error
/// output: it could not run hidden.
pub const NOT_STARTED_UNHIDDEN: &str = "not started, the private files cannot be hidden from it";

/// The program to start and the arguments that go before the caller's.
type Line = (OsString, Vec<OsString>);
type LineOf = dyn Fn(&OsStr) -> Result<Line, String> + Send + Sync;

#[derive(Clone)]
pub struct HelperLaunch(Arc<LineOf>);

impl HelperLaunch {
    pub fn new(line_of: impl Fn(&OsStr) -> Result<Line, String> + Send + Sync + 'static) -> Self {
        Self(Arc::new(line_of))
    }

    /// Starts each program as it is. The server never does this: what it
    /// builds gets the launch that hides the private files.
    #[must_use]
    pub fn unhidden_for_tests() -> Self {
        Self::new(|program| Ok((program.to_owned(), Vec::new())))
    }

    /// The command that starts `program`; the caller adds its arguments.
    ///
    /// # Errors
    /// Why the program must not start now.
    pub fn command(&self, program: impl AsRef<OsStr>) -> Result<Command, String> {
        let (program, leading_arguments) = (self.0)(program.as_ref())?;
        let mut command = Command::new(program);
        command.args(leading_arguments);
        Ok(command)
    }
}

impl fmt::Debug for HelperLaunch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("HelperLaunch")
    }
}
