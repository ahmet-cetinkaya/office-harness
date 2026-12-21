// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{AttachmentId, Changer};

use super::BoardLock;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;
use crate::common::models::AttachmentChange;

/// A copy of an attachment that an agent made in its working folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentCopyInput {
    pub id: AttachmentId,
    pub copier: Changer,
    /// The file name of the copy, as it was made.
    pub copy_name: String,
}

/// Keeps the entry that says an attachment was copied. The copy is a file
/// outside the office, so the row and the card do not change.
#[derive(Clone)]
pub struct RecordAttachmentCopy {
    store: Arc<dyn BoardStore>,
    lock: BoardLock,
}

impl RecordAttachmentCopy {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>, lock: BoardLock) -> Self {
        Self { store, lock }
    }

    /// # Errors
    /// `AttachmentGone` when the attachment was removed after the copy was
    /// made, `Storage`.
    pub fn run(
        &self,
        input: &AttachmentCopyInput,
    ) -> Result<AttachmentChange, BoardApplicationError> {
        let _guard = self.lock.acquire();
        self.store
            .record_attachment_copy(input.id, &input.copier, &input.copy_name)?
            .ok_or(BoardApplicationError::AttachmentGone)
    }
}

#[cfg(test)]
#[path = "record_attachment_copy.tests.rs"]
mod tests;
