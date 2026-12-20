// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{Card, CardId, CardStatus, CardTitle, Changer};

/// A card without its note: what the list, an answer, and an event carry, so
/// that a frame stays small however long the notes are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardSummary {
    pub id: CardId,
    pub title: CardTitle,
    pub status: CardStatus,
    pub project_id: Option<String>,
    pub assignee_id: Option<String>,
    pub changer: Changer,
    pub seq: i64,
    pub version: i64,
    pub revision: i64,
    pub created_at: Option<i64>,
    pub changed_at: Option<i64>,
}

impl From<Card> for CardSummary {
    fn from(card: Card) -> Self {
        Self {
            id: card.id,
            title: card.title,
            status: card.status,
            project_id: card.project_id,
            assignee_id: card.assignee_id,
            changer: card.changer,
            seq: card.seq,
            version: card.version,
            revision: card.revision,
            created_at: card.created_at,
            changed_at: card.changed_at,
        }
    }
}
