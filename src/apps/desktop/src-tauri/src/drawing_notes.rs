// SPDX-License-Identifier: AGPL-3.0-or-later

//! The note that the page is drawing a document (0107/FR-006). A note that is
//! still there after a restart says that the drawing never ended, so the page
//! asks before it draws the document again. A file written here survives a
//! forced end of the app, which the page's own storage does not promise.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager, Runtime};

use crate::api_error::ApiError;

const FOLDER_NAME: &str = "drawing-notes";
const DRAWING_NOTE_FAILED: &str = "drawing_note_failed";
const LONGEST_ID: usize = 64;

/// The file of one note. The id comes from the page, so only the characters of
/// an id can name a file.
fn note_path(folder: &Path, document_id: &str) -> Option<PathBuf> {
    let is_id = !document_id.is_empty()
        && document_id.len() <= LONGEST_ID
        && document_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    is_id.then(|| folder.join(document_id))
}

fn write_note(folder: &Path, note: &Path, is_drawing: bool) -> io::Result<()> {
    if is_drawing {
        fs::create_dir_all(folder)?;
        return fs::write(note, b"");
    }
    match fs::remove_file(note) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

// `map_err` hands the error over by value.
#[allow(clippy::needless_pass_by_value)]
fn failure(reason: impl ToString) -> ApiError {
    ApiError::new(DRAWING_NOTE_FAILED, reason.to_string())
}

fn folder_and_note<R: Runtime>(
    app: &AppHandle<R>,
    document_id: &str,
) -> Result<(PathBuf, PathBuf), ApiError> {
    let folder = app
        .path()
        .app_local_data_dir()
        .map_err(failure)?
        .join(FOLDER_NAME);
    let note = note_path(&folder, document_id).ok_or_else(|| failure("not a document id"))?;
    Ok((folder, note))
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn set_drawing_note<R: Runtime>(
    app: AppHandle<R>,
    document_id: String,
    is_drawing: bool,
) -> Result<(), ApiError> {
    let (folder, note) = folder_and_note(&app, &document_id)?;
    write_note(&folder, &note, is_drawing).map_err(failure)
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn has_drawing_note<R: Runtime>(
    app: AppHandle<R>,
    document_id: String,
) -> Result<bool, ApiError> {
    let (_, note) = folder_and_note(&app, &document_id)?;
    Ok(note.is_file())
}

#[cfg(test)]
#[path = "drawing_notes.tests.rs"]
mod tests;
