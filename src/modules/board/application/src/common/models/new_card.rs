// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{CardId, CardNote, CardStatus, CardTitle};

/// A card to keep. The store gives it the next `seq` and version 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCard {
    pub id: CardId,
    pub title: CardTitle,
    pub note: CardNote,
    pub status: CardStatus,
    /// Made by the window when its form opened; one key keeps one card.
    pub request_key: String,
}
