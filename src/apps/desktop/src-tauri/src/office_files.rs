// SPDX-License-Identifier: AGPL-3.0-or-later

//! The two file actions of the office backup (0061 D11). They work on a path
//! the person picked in a system dialog and never on a path from the webview.

use std::fs::{self, File};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use thiserror::Error;
use wire::MAX_FILE_BYTES;

use crate::template_files::{CappedReadError, read_regular_file};

/// How many random temp names a write tries before it gives up.
const TEMP_NAME_ATTEMPTS: u32 = 16;

/// Makes each temp name of this process different, with the process id and
/// a random part.
static TEMP_NAME_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum OfficeFileError {
    #[error("the file was not read: it is not a regular file")]
    NotRegularFile,
    #[error("the file was not read: it is larger than 32 MiB")]
    TooLarge,
    #[error("the file was not saved: the folder of the office data cannot hold it")]
    InsideDataFolder,
    #[error("the file was not read: {0}")]
    Read(#[source] io::Error),
    #[error("the file was not saved: {0}")]
    Write(#[source] io::Error),
}

/// Reads the picked import file whole, at most `MAX_FILE_BYTES`.
pub fn read_import_file(path: &Path) -> Result<Vec<u8>, OfficeFileError> {
    read_regular_file(path, MAX_FILE_BYTES as u64).map_err(|error| match error {
        CappedReadError::NotRegularFile => OfficeFileError::NotRegularFile,
        CappedReadError::TooLarge => OfficeFileError::TooLarge,
        CappedReadError::Read(error) => OfficeFileError::Read(error),
    })
}

/// Saves the export file at `target`, which must not lie in `data_folder`.
/// The bytes go to an owner-only temp file beside the target that then takes
/// its place, so a failure leaves no partial file and an existing file as it
/// was. A failed sync of the folder after the rename still counts as saved,
/// because the new file is in place.
pub fn write_export_file(
    target: &Path,
    bytes: &[u8],
    data_folder: &Path,
) -> Result<(), OfficeFileError> {
    write_export_file_with(target, bytes, data_folder, private_fs::sync_parent_folder)
}

fn write_export_file_with(
    target: &Path,
    bytes: &[u8],
    data_folder: &Path,
    sync_folder: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), OfficeFileError> {
    let landing = landing_path(target).map_err(OfficeFileError::Write)?;
    refuse_inside_data_folder(target, &landing, data_folder)?;
    let (temp_path, file) = create_temp_beside(&landing).map_err(OfficeFileError::Write)?;
    if let Err(error) = write_and_replace(file, &temp_path, &landing, bytes) {
        // Only the temp file of this call is removed, never a file of the
        // person.
        let _ = fs::remove_file(&temp_path);
        return Err(OfficeFileError::Write(error));
    }
    let _ = sync_folder(&landing);
    Ok(())
}

/// Where the rename puts the file: the resolved folder of `target` with its
/// file name. A final symlink is replaced, not followed, so this and not the
/// link's target is where the bytes land.
fn landing_path(target: &Path) -> io::Result<PathBuf> {
    let name = target
        .file_name()
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "the path names no file"))?;
    Ok(resolved_folder_of(target)?.join(name))
}

/// Refuses when the file lands in the data folder, and also when `target` is
/// a link into it, so neither side of a symlink leads the file there.
fn refuse_inside_data_folder(
    target: &Path,
    landing: &Path,
    data_folder: &Path,
) -> Result<(), OfficeFileError> {
    let data_folder = fs::canonicalize(data_folder).unwrap_or_else(|_| data_folder.to_owned());
    let link_target = fs::canonicalize(target).ok();
    let is_inside = landing.starts_with(&data_folder)
        || link_target.is_some_and(|resolved| resolved.starts_with(&data_folder));
    if is_inside {
        return Err(OfficeFileError::InsideDataFolder);
    }
    Ok(())
}

fn resolved_folder_of(target: &Path) -> io::Result<PathBuf> {
    let folder = target
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::canonicalize(folder)
}

/// A new owner-only file with a random name beside `target`. A name that is
/// taken is tried again with another, so no file of the person is touched.
fn create_temp_beside(target: &Path) -> io::Result<(PathBuf, File)> {
    for _ in 0..TEMP_NAME_ATTEMPTS {
        let temp_path = temp_path_beside(target);
        match private_fs::create_new_private_file(&temp_path) {
            Ok(file) => return Ok((temp_path, file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        ErrorKind::AlreadyExists,
        "no free name for the temp file",
    ))
}

fn temp_path_beside(target: &Path) -> PathBuf {
    let count = TEMP_NAME_COUNTER.fetch_add(1, Ordering::Relaxed);
    let random = RandomState::new().hash_one(count);
    let name = format!(
        ".office-backup-{}-{random:016x}-{count}.tmp",
        std::process::id()
    );
    target.with_file_name(name)
}

fn write_and_replace(
    mut file: File,
    temp_path: &Path,
    target: &Path,
    bytes: &[u8],
) -> io::Result<()> {
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp_path, target)
}

#[cfg(test)]
#[path = "office_files.tests.rs"]
mod tests;
