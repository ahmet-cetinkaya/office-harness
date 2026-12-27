// SPDX-License-Identifier: AGPL-3.0-or-later

//! The export of the memory of one project or team (0101/FR-005). The core
//! reads every page of it from the server first and then writes one file for
//! each entry, into a new folder in the one that the person picked. It
//! replaces no file, and a write that fails leaves nothing behind.

use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};
use thiserror::Error;

use crate::api_error::{ApiError, MEMORY_EXPORT_FAILED};
use crate::office_transfer::OfficeRequests;

const MEMORY_EXPORT: &str = "memory.export";

/// How often the reading starts again when the memory changes meanwhile.
const MAX_READINGS: u32 = 5;

/// How many folder names an export tries: the name itself, then "-2", "-3".
const MAX_FOLDER_NAMES: u32 = 1_000;

#[derive(Debug, Error)]
pub enum MemoryExportError {
    #[error("the memory changes at the moment; try again")]
    KeepsChanging,
    #[error("there is no active entry to export")]
    Empty,
    #[error("the office named a file that cannot be written: {0}")]
    BadName(String),
    #[error("the folder of the office data cannot hold the export")]
    InsideDataFolder,
    #[error("the folder has {MAX_FOLDER_NAMES} exports of this day already")]
    NoFreeName,
    #[error("the files were not written, and none is left: {0}")]
    Write(#[from] io::Error),
}

impl From<MemoryExportError> for ApiError {
    fn from(error: MemoryExportError) -> Self {
        Self::new(MEMORY_EXPORT_FAILED, error.to_string())
    }
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
struct ExportedFile {
    name: String,
    text: String,
}

/// One page of the answer to `memory.export`.
#[derive(Deserialize)]
struct Page {
    folder_name: String,
    files: Vec<ExportedFile>,
    next: Option<Value>,
    revision: Value,
}

/// The whole export of one memory, as the server gave it.
#[derive(Debug, PartialEq, Eq)]
pub struct MemoryExport {
    folder_name: String,
    files: Vec<ExportedFile>,
}

impl MemoryExport {
    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}

/// Reads all pages. A page of another revision than the first one belongs to
/// a changed memory, so the reading starts again.
pub async fn download(
    office: &impl OfficeRequests,
    scope: &Value,
) -> Result<MemoryExport, ApiError> {
    for _ in 0..MAX_READINGS {
        if let Some(export) = read_once(office, scope).await? {
            if export.files.is_empty() {
                return Err(MemoryExportError::Empty.into());
            }
            return Ok(export);
        }
    }
    Err(MemoryExportError::KeepsChanging.into())
}

/// `None` when the memory changed between two pages.
async fn read_once(
    office: &impl OfficeRequests,
    scope: &Value,
) -> Result<Option<MemoryExport>, ApiError> {
    let first = read_page(office, json!({ "scope": scope })).await?;
    let (revision, mut next) = (first.revision, first.next);
    let mut export = MemoryExport {
        folder_name: first.folder_name,
        files: first.files,
    };
    while let Some(after) = next {
        let page = read_page(office, json!({ "scope": scope, "after": after })).await?;
        if page.revision != revision {
            return Ok(None);
        }
        export.files.extend(page.files);
        next = page.next;
    }
    Ok(Some(export))
}

async fn read_page(office: &impl OfficeRequests, fields: Value) -> Result<Page, ApiError> {
    let answer = office.send(MEMORY_EXPORT, fields).await?;
    serde_json::from_value(answer).map_err(|error| {
        ApiError::new(
            MEMORY_EXPORT_FAILED,
            format!("the answer of the office cannot be read: {error}"),
        )
    })
}

/// Writes the files into a new folder in `parent`, which must not lie in the
/// data folder of the server, and answers the new folder.
pub fn write(
    export: &MemoryExport,
    parent: &Path,
    data_folder: &Path,
) -> Result<PathBuf, MemoryExportError> {
    let names = export.files.iter().map(|file| &file.name);
    for name in names.chain([&export.folder_name]) {
        if !is_one_name(name) {
            return Err(MemoryExportError::BadName(name.escape_debug().to_string()));
        }
    }
    let parent = fs::canonicalize(parent)?;
    let data_folder = fs::canonicalize(data_folder).unwrap_or_else(|_| data_folder.to_owned());
    if parent.starts_with(data_folder) {
        return Err(MemoryExportError::InsideDataFolder);
    }
    let folder = create_folder(&parent, &export.folder_name)?;
    let mut written = Vec::new();
    match write_files(&folder, &export.files, &mut written) {
        Ok(()) => Ok(folder),
        Err(error) => {
            remove_written(&folder, &written);
            Err(error.into())
        }
    }
}

/// Whether the text names one entry of a folder, on every system: the server
/// makes these names from ids, and nothing it sends may lead out of the folder.
fn is_one_name(name: &str) -> bool {
    let is_plain = |character: char| character.is_ascii_alphanumeric() || "-_.".contains(character);
    let mut parts = Path::new(name).components();
    name.chars().all(is_plain)
        && matches!(parts.next(), Some(Component::Normal(_)))
        && parts.next().is_none()
}

/// Makes a folder that did not exist, with a number at the end of a taken name.
fn create_folder(parent: &Path, name: &str) -> Result<PathBuf, MemoryExportError> {
    for number in 1..=MAX_FOLDER_NAMES {
        let folder = parent.join(if number == 1 {
            name.to_owned()
        } else {
            format!("{name}-{number}")
        });
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
    Err(MemoryExportError::NoFreeName)
}

/// Notes each file in `written` as soon as it exists, so that a failure can
/// take back exactly the files of this export.
fn write_files(
    folder: &Path,
    files: &[ExportedFile],
    written: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for ExportedFile { name, text } in files {
        let path = folder.join(name);
        let mut file = private_fs::create_new_private_file(&path)?;
        written.push(path);
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
    }
    Ok(())
}

/// Removes only what this export made. A file that somebody else put into the
/// new folder meanwhile keeps the folder.
fn remove_written(folder: &Path, written: &[PathBuf]) {
    for path in written {
        let _ = fs::remove_file(path);
    }
    let _ = fs::remove_dir(folder);
}

#[cfg(test)]
#[path = "memory_export.tests.rs"]
mod tests;
