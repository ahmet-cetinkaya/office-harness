// SPDX-License-Identifier: AGPL-3.0-or-later

//! Opens a project folder in the person's code editor (0043). The program
//! comes from the `code_editor` setting, which only the person can change,
//! and runs with the folder as its only argument: no shell reads either.

use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use serde_json::Value;
use thiserror::Error;

use crate::server_process::detach;
use crate::system_programs::leave_app_image;

/// The extensions tried after a bare program name. Rust's `Command` adds only
/// `.exe` on Windows, so the `.cmd` programs that `code`, `codium` and
/// `cursor` put on the PATH would not be found. Since Rust 1.77 a `.cmd` or
/// `.bat` program runs with its arguments escaped for `cmd.exe`, or not at all.
const PROGRAM_EXTENSIONS: &[&str] = if cfg!(windows) {
    &["exe", "cmd", "bat"]
} else {
    &[]
};

#[derive(Debug, Error)]
pub enum OpenEditorError {
    #[error("no code editor is set; choose one in Settings")]
    NotSet,
    #[error("a network folder does not open in the code editor")]
    NetworkFolder,
    #[error("the folder is not a project folder or an agent folder of this office")]
    UnknownFolder,
    #[error("the folder is not a folder on this computer")]
    NotAFolder,
    #[error("the code editor program was not found; check the Code editor setting")]
    NotFound,
    #[error("the code editor could not be started: {0}")]
    Spawn(io::Error),
}

/// The folders that the editor may open: each project folder, and each
/// agent's working folder, own worktree folder, and folder of the session
/// that it runs in its project (0097/FR-002), from the answers of
/// `project.list` and `agent.list`.
#[must_use]
pub fn office_folders(projects: &Value, agents: &Value) -> Vec<PathBuf> {
    let project_folders = items(projects).map(|project| project.get("folder"));
    let agent_folders = items(agents).flat_map(|agent| {
        [
            agent.get("working_folder"),
            agent.pointer("/worktree/folder"),
            agent.get("session_folder"),
        ]
    });
    project_folders
        .chain(agent_folders)
        .flatten()
        .filter_map(Value::as_str)
        .map(PathBuf::from)
        .collect()
}

fn items(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}

/// The detached command that opens `folder` with `program`.
///
/// # Errors
/// `NotSet` for an empty program, `NetworkFolder` for a `\\host\share`
/// folder, `UnknownFolder` for a folder not in `office_folders`, and
/// `NotAFolder` for a folder that is not an absolute path to an existing
/// folder. The checks run in this order, so no network host and no folder
/// outside the office is looked at.
pub fn editor_command(
    program: &str,
    folder: &Path,
    office_folders: &[PathBuf],
) -> Result<Command, OpenEditorError> {
    if program.is_empty() {
        return Err(OpenEditorError::NotSet);
    }
    if is_network_path(folder) {
        return Err(OpenEditorError::NetworkFolder);
    }
    if !office_folders.iter().any(|known| known == folder) {
        return Err(OpenEditorError::UnknownFolder);
    }
    if !folder.is_absolute() || !folder.is_dir() {
        return Err(OpenEditorError::NotAFolder);
    }
    let path = std::env::var_os("PATH");
    let mut command = Command::new(find_program(program, path.as_deref(), PROGRAM_EXTENSIONS));
    command
        .arg(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    leave_app_image(&mut command);
    detach(&mut command);
    Ok(command)
}

/// A `\\host\share` or `//host/share` path: even checking that it is a
/// folder would make the computer contact that host.
fn is_network_path(folder: &Path) -> bool {
    let text = folder.as_os_str().as_encoded_bytes();
    text.starts_with(br"\\") || text.starts_with(b"//")
}

/// The file that a bare program name means: the first folder of `path` that
/// holds the name with one of `extensions`, in that order. A name with a
/// folder part or an extension, or one that is not found, stays as it is.
fn find_program(program: &str, path: Option<&OsStr>, extensions: &[&str]) -> PathBuf {
    let name = Path::new(program);
    if extensions.is_empty() || name.extension().is_some() || name.components().count() > 1 {
        return name.to_path_buf();
    }
    path.into_iter()
        .flat_map(std::env::split_paths)
        .filter(|folder| folder.is_absolute())
        .find_map(|folder| {
            extensions
                .iter()
                .map(|extension| folder.join(name).with_extension(extension))
                .find(|file| file.is_file())
        })
        .unwrap_or_else(|| name.to_path_buf())
}

/// Starts the editor and returns; the editor outlives the app.
///
/// # Errors
/// As `editor_command`, `NotFound` when the program does not exist, and
/// `Spawn` for any other start failure.
pub fn open_in_editor(
    program: &str,
    folder: &Path,
    office_folders: &[PathBuf],
) -> Result<(), OpenEditorError> {
    let mut child = editor_command(program, folder, office_folders)?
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
