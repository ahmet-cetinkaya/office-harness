// SPDX-License-Identifier: AGPL-3.0-or-later

//! The kept documents in one owner-only folder. A file is named by the id of
//! its document alone, so no name that an agent chooses can change where it
//! is kept.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use notification_application::common::errors::NotificationApplicationError;
use notification_application::common::interfaces::DocumentFiles;
use private_fs::{create_private_dir_all, replace_private_file};
use uuid::Uuid;

/// The end of the name that `replace_private_file` gives to a file which is
/// not whole yet.
const UNFINISHED_SUFFIX: &str = ".new";

fn storage_failure(error: &io::Error) -> NotificationApplicationError {
    NotificationApplicationError::Storage {
        message: error.to_string(),
        is_disk_failure: matches!(
            error.kind(),
            io::ErrorKind::StorageFull
                | io::ErrorKind::QuotaExceeded
                | io::ErrorKind::ReadOnlyFilesystem
        ),
    }
}

/// Whether `text` is an id in the one form that the office writes. Anything
/// else could name another file.
fn is_document_id(text: &str) -> bool {
    Uuid::parse_str(text).is_ok_and(|id| id.to_string() == text)
}

fn remove_if_present(path: PathBuf) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// The folder of the kept documents.
pub struct DocumentFolder {
    folder: PathBuf,
    report_no_file: Box<dyn Fn(&Path) + Send + Sync>,
}

impl DocumentFolder {
    /// Makes the folder, and its missing parents, readable by the owner only.
    /// `report_no_file` gets the path of a document that is no file.
    ///
    /// # Errors
    /// The I/O error of the folder creation or of the access change.
    pub fn open(
        folder: PathBuf,
        report_no_file: impl Fn(&Path) + Send + Sync + 'static,
    ) -> io::Result<Self> {
        create_private_dir_all(&folder)?;
        Ok(Self {
            folder,
            report_no_file: Box::new(report_no_file),
        })
    }

    /// The content of a regular file, or `None` for another entry: a folder
    /// has none, and a pipe would block the reader.
    fn read_regular_file(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        if !fs::symlink_metadata(path)?.is_file() {
            (self.report_no_file)(path);
            return Ok(None);
        }
        fs::read(path).map(Some)
    }

    fn path_of(&self, document_id: &str) -> io::Result<PathBuf> {
        if !is_document_id(document_id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the id of the document is no UUID",
            ));
        }
        Ok(self.folder.join(document_id))
    }

    fn unfinished_path_of(&self, document_id: &str) -> PathBuf {
        self.folder
            .join(format!("{document_id}{UNFINISHED_SUFFIX}"))
    }

    fn try_sweep(&self, kept: &HashSet<String>) -> io::Result<usize> {
        let mut removed = 0;
        for entry in fs::read_dir(&self.folder)? {
            let entry = entry?;
            let name = entry.file_name();
            // A file with a name that this folder never makes stays.
            let is_unnamed = name.to_str().is_some_and(|name| {
                name.strip_suffix(UNFINISHED_SUFFIX).map_or_else(
                    || is_document_id(name) && !kept.contains(name),
                    is_document_id,
                )
            });
            if is_unnamed && !entry.file_type()?.is_dir() {
                remove_if_present(entry.path())?;
                removed += 1;
            }
        }
        Ok(removed)
    }
}

impl DocumentFiles for DocumentFolder {
    fn write(&self, document_id: &str, content: &[u8]) -> Result<(), NotificationApplicationError> {
        self.path_of(document_id)
            .and_then(|path| replace_private_file(&path, content))
            .map_err(|error| {
                if is_document_id(document_id) {
                    // The next sweep takes a part that stays.
                    let _unremoved = remove_if_present(self.unfinished_path_of(document_id));
                }
                storage_failure(&error)
            })
    }

    fn read(&self, document_id: &str) -> Result<Option<Vec<u8>>, NotificationApplicationError> {
        let read = self
            .path_of(document_id)
            .and_then(|path| self.read_regular_file(&path));
        match read {
            Ok(content) => Ok(content),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(storage_failure(&error)),
        }
    }

    fn remove(&self, document_id: &str) -> Result<(), NotificationApplicationError> {
        self.path_of(document_id)
            .and_then(remove_if_present)
            .map_err(|error| storage_failure(&error))
    }

    fn sweep(&self, kept: &HashSet<String>) -> Result<usize, NotificationApplicationError> {
        self.try_sweep(kept)
            .map_err(|error| storage_failure(&error))
    }
}

#[cfg(test)]
#[path = "document_folder.tests.rs"]
mod tests;
