// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

/// What the CLI check needs from the machine before an agent exists (0078 D3).
pub trait CheckHost: Send + Sync {
    /// Whether `program` is found the way a start finds it: on the `PATH` of
    /// the login environment, or as a path against `working_folder`.
    fn finds_program(&self, program: &str, working_folder: &Path) -> bool;

    /// The folder a check runs in: no working folder exists yet, and a status
    /// command reads none.
    fn check_folder(&self) -> PathBuf;
}
