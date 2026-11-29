// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{CardId, CardPatch, CardStatus, Changer};

use super::BoardLock;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;
use crate::common::models::CardSummary;

/// A move that the window asks for, with the version it last saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveCardInput {
    pub id: CardId,
    pub status: CardStatus,
    pub expected_version: i64,
    pub changer: Changer,
}

/// The card after the move, and whether the move changed anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub card: CardSummary,
    pub changed: bool,
}

/// Moves a card to the last place of another column.
#[derive(Clone)]
pub struct MoveCard {
    store: Arc<dyn BoardStore>,
    lock: BoardLock,
}

impl MoveCard {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>, lock: BoardLock) -> Self {
        Self { store, lock }
    }

    /// A move to the card's own column keeps nothing and skips the version
    /// check, because the card is already where the person wants it. Any other
    /// move is refused when the kept version is higher than the one the window
    /// saw, so a change made in another window is never lost without a word.
    ///
    /// # Errors
    /// `NotFound`, `Conflict`, `Storage`.
    pub fn run(&self, input: &MoveCardInput) -> Result<Moved, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let card = self
            .store
            .get(input.id)?
            .ok_or(BoardApplicationError::NotFound)?;
        if card.status == input.status {
            return Ok(Moved {
                card: card.into(),
                changed: false,
            });
        }
        if card.version > input.expected_version {
            return Err(BoardApplicationError::Conflict {
                current: Box::new(card.into()),
            });
        }
        let patch = CardPatch {
            status: Some(input.status),
            ..CardPatch::default()
        };
        let moved = self
            .store
            .update(input.id, &patch, &input.changer)?
            .ok_or(BoardApplicationError::NotFound)?;
        Ok(Moved {
            card: moved.into(),
            changed: true,
        })
    }
}

#[cfg(test)]
#[path = "move_card.tests.rs"]
mod tests;
