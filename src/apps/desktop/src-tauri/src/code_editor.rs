// SPDX-License-Identifier: AGPL-3.0-or-later

//! Opens a project folder in the person's code editor (0043). The program
//! comes from the `code_editor` setting, which only the person can change,
//! and runs with the folder as its only argument: no shell reads either.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

use thiserror::Error;

use crate::server_process::detach;

#[derive(Debug, Error)]
pub enum OpenEditorError {
    #[error("no code editor is set; choose one in Settings")]
    NotSet,
    #[error("the folder is not a folder on this computer")]
    NotAFolder,
    #[error("the code editor program was not found; check the Code editor setting")]
    NotFound,
    #[error("the code editor could not be started: {0}")]
    Spawn(io::Error),
}

/// The detached command that opens `folder` with `program`.
///
/// # Errors
/// `NotSet` for an empty program, `NotAFolder` for a folder that is not an
/// absolute path to an existing folder.
pub fn editor_command(program: &str, folder: &Path) -> Result<Command, OpenEditorError> {
    if program.is_empty() {
        return Err(OpenEditorError::NotSet);
    }
    if !folder.is_absolute() || !folder.is_dir() {
        return Err(OpenEditorError::NotAFolder);
    }
    let mut command = Command::new(program);
    command
        .arg(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    detach(&mut command);
    Ok(command)
}

/// Starts the editor and returns; the editor outlives the app.
///
/// # Errors
/// As `editor_command`, `NotFound` when the program does not exist, and
/// `Spawn` for any other start failure.
pub fn open_in_editor(program: &str, folder: &Path) -> Result<(), OpenEditorError> {
    let mut child =
        editor_command(program, folder)?
            .spawn()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => OpenEditorError::NotFound,
                _ => OpenEditorError::Spawn(error),
            })?;
    // Collects the exit status, so a closed editor leaves no zombie process.
    thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
#[path = "code_editor.tests.rs"]
mod tests;
