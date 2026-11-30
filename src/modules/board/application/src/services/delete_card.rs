// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::CardId;

use super::BoardLock;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;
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
    lock: BoardLock,
}

impl DeleteCard {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>, lock: BoardLock) -> Self {
        Self { store, lock }
    }

    /// Removes the card unless it changed after the sender saw it. Returns
    /// the card as it was, for the event that tells every window.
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
        if !self.store.delete(input.id)? {
            return Err(BoardApplicationError::NotFound);
        }
        Ok(card.into())
    }
}

#[cfg(test)]
#[path = "delete_card.tests.rs"]
mod tests;
