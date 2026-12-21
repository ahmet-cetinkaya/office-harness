// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use board_domain::AttachmentId;

use crate::common::errors::BoardApplicationError;

/// The bytes of the attachments, kept apart from their rows. A file is
/// written to a part file first and takes its final place only when `commit`
/// succeeds, so a reader sees the whole file or none. Every file is named by
/// its id alone.
pub trait AttachmentFiles: Send + Sync {
    /// Makes an empty part file for the id; it must not exist yet.
    ///
    /// # Errors
    /// `Storage`.
    fn start(&self, id: AttachmentId) -> Result<(), BoardApplicationError>;

    /// Adds the bytes at the end of the part file and answers its size.
    ///
    /// # Errors
    /// `Storage`.
    fn append(&self, id: AttachmentId, bytes: &[u8]) -> Result<u64, BoardApplicationError>;

    /// The size of the part file.
    ///
    /// # Errors
    /// `Storage`.
    fn part_size(&self, id: AttachmentId) -> Result<u64, BoardApplicationError>;

    /// The first `length` bytes of the part file, or all of it when shorter.
    ///
    /// # Errors
    /// `Storage`.
    fn part_start(&self, id: AttachmentId, length: usize)
    -> Result<Vec<u8>, BoardApplicationError>;

    /// Writes the part file to disk and gives it its final place.
    ///
    /// # Errors
    /// `Storage`.
    fn commit(&self, id: AttachmentId) -> Result<(), BoardApplicationError>;

    /// Up to `length` bytes of the kept file from `offset`; `None` when the
    /// file is missing.
    ///
    /// # Errors
    /// `Storage`.
    fn read(
        &self,
        id: AttachmentId,
        offset: u64,
        length: usize,
    ) -> Result<Option<Vec<u8>>, BoardApplicationError>;

    /// Removes only the part file of the id; a file that is not there is not
    /// an error. The kept file stays, so a late call for an upload that
    /// already took its place cannot remove it.
    ///
    /// # Errors
    /// `Storage`.
    fn discard_part(&self, id: AttachmentId) -> Result<(), BoardApplicationError>;

    /// Removes the part file and the kept file of the id; a file that is not
    /// there is not an error.
    ///
    /// # Errors
    /// `Storage`.
    fn remove(&self, id: AttachmentId) -> Result<(), BoardApplicationError>;

    /// Removes every file and part file whose id is not in `kept`, and
    /// answers how many it removed.
    ///
    /// # Errors
    /// `Storage`.
    fn sweep(&self, kept: &HashSet<AttachmentId>) -> Result<usize, BoardApplicationError>;
}
