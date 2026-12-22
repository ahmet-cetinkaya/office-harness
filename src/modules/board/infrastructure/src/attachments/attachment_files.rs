// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bytes of the attachments in one owner-only folder. A file is named by
//! its id alone, so no name, path part, or link that a sender chooses can
//! change where it is kept.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use board_application::common::errors::BoardApplicationError;
use board_application::common::interfaces::AttachmentFiles;
use board_domain::AttachmentId;
use private_fs::{create_new_private_file, create_private_dir_all, sync_parent_folder};

const PART_SUFFIX: &str = ".part";

fn storage_failure(error: &io::Error) -> BoardApplicationError {
    BoardApplicationError::Storage {
        message: error.to_string(),
        is_disk_failure: matches!(
            error.kind(),
            io::ErrorKind::StorageFull
                | io::ErrorKind::QuotaExceeded
                | io::ErrorKind::ReadOnlyFilesystem
        ),
    }
}

/// The id that a file name stands for, with or without the part suffix;
/// `None` for a name that this folder never makes. Only the form that
/// `AttachmentId` prints counts, so a file named with another form of the
/// same uuid is a foreign file and stays.
fn id_of_file_name(name: &str) -> Option<AttachmentId> {
    let stem = name.strip_suffix(PART_SUFFIX).unwrap_or(name);
    let id: AttachmentId = stem.parse().ok()?;
    (stem == id.to_string()).then_some(id)
}

/// The folder of the attachment files.
pub struct AttachmentFolder {
    folder: PathBuf,
}

impl AttachmentFolder {
    /// Makes the folder, and its missing parents, readable by the owner only.
    ///
    /// # Errors
    /// The I/O error of the folder creation or of the access change.
    pub fn open(folder: PathBuf) -> io::Result<Self> {
        create_private_dir_all(&folder)?;
        Ok(Self { folder })
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.folder
    }

    fn kept_path(&self, id: AttachmentId) -> PathBuf {
        self.folder.join(id.to_string())
    }

    fn part_path(&self, id: AttachmentId) -> PathBuf {
        self.folder.join(format!("{id}{PART_SUFFIX}"))
    }

    /// Opens a part file that `start` made. It never makes one: a late write
    /// to an upload that failed and was removed must not bring it back.
    fn open_part(&self, id: AttachmentId) -> Result<File, BoardApplicationError> {
        OpenOptions::new()
            .append(true)
            .open(self.part_path(id))
            .map_err(|error| storage_failure(&error))
    }
}

fn read_up_to(file: File, length: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(u64::try_from(length).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

impl AttachmentFiles for AttachmentFolder {
    fn start(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        create_new_private_file(&self.part_path(id))
            .map(drop)
            .map_err(|error| storage_failure(&error))
    }

    fn append(&self, id: AttachmentId, bytes: &[u8]) -> Result<u64, BoardApplicationError> {
        let mut part = self.open_part(id)?;
        part.write_all(bytes)
            .and_then(|()| part.metadata())
            .map(|metadata| metadata.len())
            .map_err(|error| storage_failure(&error))
    }

    fn part_size(&self, id: AttachmentId) -> Result<u64, BoardApplicationError> {
        fs::metadata(self.part_path(id))
            .map(|metadata| metadata.len())
            .map_err(|error| storage_failure(&error))
    }

    fn part_start(
        &self,
        id: AttachmentId,
        length: usize,
    ) -> Result<Vec<u8>, BoardApplicationError> {
        File::open(self.part_path(id))
            .and_then(|part| read_up_to(part, length))
            .map_err(|error| storage_failure(&error))
    }

    fn commit(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        let kept = self.kept_path(id);
        self.open_part(id)?
            .sync_all()
            .and_then(|()| fs::rename(self.part_path(id), &kept))
            .and_then(|()| {
                sync_parent_folder(&kept).inspect_err(|_| {
                    // No row names the file yet, and the caller removes only
                    // a part file after a failed commit. The sweep at the
                    // next start removes a file that stays.
                    let _unremoved = fs::remove_file(&kept);
                })
            })
            .map_err(|error| storage_failure(&error))
    }

    fn read(
        &self,
        id: AttachmentId,
        offset: u64,
        length: usize,
    ) -> Result<Option<Vec<u8>>, BoardApplicationError> {
        let mut file = match File::open(self.kept_path(id)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(storage_failure(&error)),
        };
        file.seek(SeekFrom::Start(offset))
            .and_then(|_| read_up_to(file, length))
            .map(Some)
            .map_err(|error| storage_failure(&error))
    }

    fn discard_part(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        remove_if_present(&self.part_path(id)).map_err(|error| storage_failure(&error))
    }

    fn remove(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        remove_if_present(&self.part_path(id))
            .and_then(|()| remove_if_present(&self.kept_path(id)))
            .map_err(|error| storage_failure(&error))
    }

    fn sweep(&self, kept: &HashSet<AttachmentId>) -> Result<usize, BoardApplicationError> {
        let entries = fs::read_dir(&self.folder).map_err(|error| storage_failure(&error))?;
        let mut removed = 0;
        for entry in entries {
            let entry = entry.map_err(|error| storage_failure(&error))?;
            let is_orphan = entry
                .file_name()
                .to_str()
                .and_then(id_of_file_name)
                .is_some_and(|id| !kept.contains(&id));
            let is_directory = entry.file_type().is_ok_and(|kind| kind.is_dir());
            if is_orphan && !is_directory {
                remove_if_present(&entry.path()).map_err(|error| storage_failure(&error))?;
                removed += 1;
            }
        }
        Ok(removed)
    }
}

#[cfg(test)]
#[path = "attachment_files.tests.rs"]
mod tests;
