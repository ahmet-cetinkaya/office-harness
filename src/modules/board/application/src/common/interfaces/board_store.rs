// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{Card, CardId, CardStatus};

use crate::common::errors::BoardApplicationError;
use crate::common::models::{CardSummary, NewCard};

/// The kept cards of the board.
pub trait BoardStore: Send + Sync {
    /// Every card without its note, in `seq` order.
    ///
    /// # Errors
    /// `Storage`.
    fn list(&self) -> Result<Vec<CardSummary>, BoardApplicationError>;

    /// # Errors
    /// `Storage`.
    fn get(&self, id: CardId) -> Result<Option<Card>, BoardApplicationError>;

    /// The card kept under the request key, if any.
    ///
    /// # Errors
    /// `Storage`.
    fn find_by_key(&self, request_key: &str) -> Result<Option<Card>, BoardApplicationError>;

    /// Keeps a new card at version 1 with the next `seq`, the highest kept
    /// `seq` plus 1, and returns it as kept.
    ///
    /// # Errors
    /// `Storage`.
    fn insert(&self, card: &NewCard) -> Result<Card, BoardApplicationError>;

    /// Gives the card its new status and the next `seq`, and raises its
    /// version by 1, in one step; `None` when the card is not there.
    ///
    /// # Errors
    /// `Storage`.
    fn update_status(
        &self,
        id: CardId,
        status: CardStatus,
    ) -> Result<Option<Card>, BoardApplicationError>;

    /// # Errors
    /// `Storage`.
    fn count(&self) -> Result<u32, BoardApplicationError>;
}
