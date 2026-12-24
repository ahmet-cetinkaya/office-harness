// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsString;
use std::path::PathBuf;

/// A path that the shim covers, so that a session sees nothing of the folder
/// behind it but its own file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    pub path: PathBuf,
    /// The name of the one file that the cover shows, read-only.
    pub own_file: Option<OsString>,
}
