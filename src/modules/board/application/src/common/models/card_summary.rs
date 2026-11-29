// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{Card, CardId, CardStatus, CardTitle};

/// A card without its note: what the list, an answer, and an event carry, so
/// that a frame stays small however long the notes are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardSummary {
    pub id: CardId,
    pub title: CardTitle,
    pub status: CardStatus,
    pub seq: i64,
    pub version: i64,
}

impl From<Card> for CardSummary {
    fn from(card: Card) -> Self {
        Self {
            id: card.id,
            title: card.title,
            status: card.status,
            seq: card.seq,
            version: card.version,
        }
    }
}
