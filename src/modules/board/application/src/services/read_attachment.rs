// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{Attachment, AttachmentId, CardId};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{AttachmentFiles, BoardStore};

/// An attachment of a card, and whether its file is gone from the disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredAttachment {
    pub attachment: Attachment,
    pub is_missing: bool,
}

/// One part of the bytes of an attachment. `bytes` is empty when the file is
/// missing, and then `is_end` is true, so a reader never loops on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentPart {
    pub attachment: Attachment,
    pub bytes: Vec<u8>,
    pub is_missing: bool,
    pub is_end: bool,
}

/// Reads the attachments of a card and the bytes of one attachment.
#[derive(Clone)]
pub struct ReadAttachment {
    store: Arc<dyn BoardStore>,
    files: Arc<dyn AttachmentFiles>,
}

impl ReadAttachment {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>, files: Arc<dyn AttachmentFiles>) -> Self {
        Self { store, files }
    }

    /// The attachments of a card, oldest first, each with whether its file is
    /// missing. A missing file is not an error.
    ///
    /// # Errors
    /// `Storage`.
    pub fn list(&self, card_id: CardId) -> Result<Vec<StoredAttachment>, BoardApplicationError> {
        self.store
            .attachments(card_id)?
            .into_iter()
            .map(|attachment| {
                let is_missing = self.files.read(attachment.id, 0, 0)?.is_none();
                Ok(StoredAttachment {
                    attachment,
                    is_missing,
                })
            })
            .collect()
    }

    /// The row of an attachment; `None` when it is not there.
    ///
    /// # Errors
    /// `Storage`.
    pub fn find(&self, id: AttachmentId) -> Result<Option<Attachment>, BoardApplicationError> {
        self.store.attachment(id)
    }

    /// Up to `max_bytes` bytes of the file from `offset`.
    ///
    /// # Errors
    /// `AttachmentGone` when the row is not there, `Storage`.
    pub fn part(
        &self,
        id: AttachmentId,
        offset: u64,
        max_bytes: usize,
    ) -> Result<AttachmentPart, BoardApplicationError> {
        let attachment = self
            .store
            .attachment(id)?
            .ok_or(BoardApplicationError::AttachmentGone)?;
        let found = self.files.read(id, offset, max_bytes)?;
        let is_missing = found.is_none();
        let bytes = found.unwrap_or_default();
        let read_up_to = offset.saturating_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        Ok(AttachmentPart {
            is_end: bytes.is_empty() || read_up_to >= attachment.size,
            attachment,
            bytes,
            is_missing,
        })
    }
}

#[cfg(test)]
#[path = "read_attachment.tests.rs"]
mod tests;
