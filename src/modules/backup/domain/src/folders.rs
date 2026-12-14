// SPDX-License-Identifier: AGPL-3.0-or-later

//! Folder texts of a file that may come from another system: a file exported
//! on Linux holds `/home/a`, one exported on Windows holds `C:\a`. Only the
//! text is judged; no folder is ever looked up (A7).

use std::path::Path;

/// Whether the folder is an absolute path on some system: a Unix path, or a
/// Windows path with a drive (`C:\a`, `C:/a`) or a share (`\\host\share`).
#[must_use]
pub fn is_absolute_on_some_system(folder: &str) -> bool {
    is_absolute_here(folder) || folder.starts_with('/') || is_windows_absolute(folder)
}

/// Whether the folder is an absolute path on this system. A folder of the file
/// that is absolute only on another system comes in as it is, and the agent
/// cannot start in it until the person edits it, so the preview warns.
#[must_use]
pub fn is_absolute_here(folder: &str) -> bool {
    Path::new(folder).is_absolute()
}

fn is_windows_absolute(folder: &str) -> bool {
    let bytes = folder.as_bytes();
    let has_drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    has_drive || folder.starts_with("\\\\")
}

#[cfg(test)]
#[path = "folders.tests.rs"]
mod tests;
