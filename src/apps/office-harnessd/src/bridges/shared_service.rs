// SPDX-License-Identifier: AGPL-3.0-or-later

//! Whether the background service that all windows of `opencode` share runs
//! beside the office (0116/FR-001). The command line alone tells it, so the
//! office opens no file of the service.

use std::ffi::{OsStr, OsString};
use std::path::Path;

use terminal_infrastructure::services::runs_outside_this_program;

const PROGRAM: &str = "opencode";
/// The name that a Nix package gives the program behind its start script.
const WRAPPED_PROGRAM: &str = ".opencode-wrapped";
const SERVE: &str = "serve";
/// The service has this option; the server of one agent has `--stdio`.
const SERVICE_FLAG: &str = "--service";

/// Whether such a service of the same user runs outside every session.
/// Always false on Windows, where no session is hidden.
#[must_use]
pub fn shared_service_runs() -> bool {
    !cfg!(windows) && runs_outside_this_program(is_shared_service)
}

/// `opencode serve --service`, also when an interpreter runs the program.
fn is_shared_service(command: &[OsString]) -> bool {
    let Some(serve) = command.iter().position(|argument| argument == SERVE) else {
        return false;
    };
    let (program, options) = command.split_at(serve);
    program.last().is_some_and(|path| is_opencode(path))
        && options.iter().any(|option| option == SERVICE_FLAG)
}

fn is_opencode(path: &OsStr) -> bool {
    Path::new(path)
        .file_name()
        .is_some_and(|name| name == PROGRAM || name == WRAPPED_PROGRAM)
}

#[cfg(test)]
#[path = "shared_service.tests.rs"]
mod tests;
