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
    /// The agent that must hold the card as its assignee, checked under the
    /// board lock; `None` binds no one.
    pub required_assignee: Option<String>,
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

    /// Checks, before any byte is copied, that the attachment is there and
    /// that the required agent still holds its card.
    ///
    /// # Errors
    /// `AttachmentGone`, `NotAssignee`, `Storage`.
    pub fn check(
        &self,
        id: AttachmentId,
        required_assignee: Option<&str>,
    ) -> Result<(), BoardApplicationError> {
        let _guard = self.lock.acquire();
        self.ensure_assignee(id, required_assignee)
    }

    fn ensure_assignee(
        &self,
        id: AttachmentId,
        required_assignee: Option<&str>,
    ) -> Result<(), BoardApplicationError> {
        let attachment = self
            .store
            .attachment(id)?
            .ok_or(BoardApplicationError::AttachmentGone)?;
        let Some(required) = required_assignee else {
            return Ok(());
        };
        let card = self
            .store
            .get(attachment.card_id)?
            .ok_or(BoardApplicationError::NotFound)?;
        if card.assignee_id.as_deref() == Some(required) {
            Ok(())
        } else {
            Err(BoardApplicationError::NotAssignee)
        }
    }

    /// # Errors
    /// `AttachmentGone` when the attachment was removed after the copy was
    /// made, `NotAssignee` when the card was reassigned meanwhile, `Storage`.
    pub fn run(
        &self,
        input: &AttachmentCopyInput,
    ) -> Result<AttachmentChange, BoardApplicationError> {
        let _guard = self.lock.acquire();
        self.ensure_assignee(input.id, input.required_assignee.as_deref())?;
        self.store
            .record_attachment_copy(input.id, &input.copier, &input.copy_name)?
            .ok_or(BoardApplicationError::AttachmentGone)
    }
}

#[cfg(test)]
#[path = "record_attachment_copy.tests.rs"]
mod tests;
