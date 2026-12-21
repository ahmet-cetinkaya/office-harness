// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{AttachmentId, CardId};

use super::BoardLock;
use super::leftover_files::remove_leftover_files;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{AttachmentFiles, BoardStore};
use crate::common::models::CardSummary;

/// A delete that the sender asks for, with the version it last saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeleteCardInput {
    pub id: CardId,
    pub expected_version: i64,
}

/// Removes a card.
#[derive(Clone)]
pub struct DeleteCard {
    store: Arc<dyn BoardStore>,
    files: Arc<dyn AttachmentFiles>,
    lock: BoardLock,
}

impl DeleteCard {
    #[must_use]
    pub fn new(
        store: Arc<dyn BoardStore>,
        files: Arc<dyn AttachmentFiles>,
        lock: BoardLock,
    ) -> Self {
        Self { store, files, lock }
    }

    /// Removes the card unless it changed after the sender saw it, and the
    /// files of its attachments once the removal is kept. Returns the card as
    /// it was, for the event that tells every window.
    ///
    /// # Errors
    /// `NotFound`, `Conflict`, `Storage`.
    pub fn run(&self, input: DeleteCardInput) -> Result<CardSummary, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let card = self
            .store
            .get(input.id)?
            .ok_or(BoardApplicationError::NotFound)?;
        if card.version != input.expected_version {
            return Err(BoardApplicationError::Conflict {
                current: Box::new(card.into()),
            });
        }
        let file_ids: Vec<AttachmentId> = self
            .store
            .attachments(input.id)?
            .iter()
            .map(|attachment| attachment.id)
            .collect();
        if !self.store.delete(input.id)? {
            return Err(BoardApplicationError::NotFound);
        }
        remove_leftover_files(&*self.files, &file_ids);
        Ok(card.into())
    }
}

#[cfg(test)]
#[path = "delete_card.tests.rs"]
mod tests;
