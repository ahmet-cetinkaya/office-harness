// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{AttachmentId, Changer};

use super::BoardLock;
use super::leftover_files::remove_leftover_files;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{AttachmentFiles, BoardStore};
use crate::common::models::AttachmentChange;

/// The removal of an attachment that the person asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteAttachmentInput {
    pub id: AttachmentId,
    pub remover: Changer,
}

/// Removes an attachment and its file.
#[derive(Clone)]
pub struct DeleteAttachment {
    store: Arc<dyn BoardStore>,
    files: Arc<dyn AttachmentFiles>,
    lock: BoardLock,
}

impl DeleteAttachment {
    #[must_use]
    pub fn new(
        store: Arc<dyn BoardStore>,
        files: Arc<dyn AttachmentFiles>,
        lock: BoardLock,
    ) -> Self {
        Self { store, files, lock }
    }

    /// Removes the row, and the file after that. A file that is already
    /// missing does not stop the removal of its row.
    ///
    /// # Errors
    /// `AttachmentGone`, `Storage`.
    pub fn run(
        &self,
        input: &DeleteAttachmentInput,
    ) -> Result<AttachmentChange, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let removed = self
            .store
            .delete_attachment(input.id, &input.remover)?
            .ok_or(BoardApplicationError::AttachmentGone)?;
        remove_leftover_files(&*self.files, &[input.id]);
        Ok(removed)
    }
}

#[cfg(test)]
#[path = "delete_attachment.tests.rs"]
mod tests;
