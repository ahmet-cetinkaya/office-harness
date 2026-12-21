// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::AttachmentRule;

use super::BoardLock;
use super::attachment_room::refused;
use super::begin_upload::PendingUpload;
use super::leftover_files::discard_part_file;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::AttachmentFiles;

/// Adds one part of the bytes to the part file of an upload.
#[derive(Clone)]
pub struct WriteUploadPart {
    files: Arc<dyn AttachmentFiles>,
    lock: BoardLock,
}

impl WriteUploadPart {
    #[must_use]
    pub fn new(files: Arc<dyn AttachmentFiles>, lock: BoardLock) -> Self {
        Self { files, lock }
    }

    /// Adds the bytes. A write that fails, or that takes the file past the
    /// size that was announced, removes the part file, so nothing of the
    /// upload stays; a file that already took its place is never touched.
    /// Answers the bytes written so far.
    ///
    /// # Errors
    /// `AttachmentRefused` (`SizeMismatch`), `Storage`.
    pub fn run(&self, upload: &PendingUpload, bytes: &[u8]) -> Result<u64, BoardApplicationError> {
        // The same lock as the finish, which renames the part file: a write
        // is one part of at most 512 KiB, so the wait is short.
        let _guard = self.lock.acquire();
        let written = match self.files.append(upload.id, bytes) {
            Ok(written) => written,
            Err(error) => {
                discard_part_file(&*self.files, upload.id);
                return Err(error);
            }
        };
        if written > upload.size {
            discard_part_file(&*self.files, upload.id);
            return Err(refused(AttachmentRule::SizeMismatch));
        }
        Ok(written)
    }
}

#[cfg(test)]
#[path = "write_upload_part.tests.rs"]
mod tests;
