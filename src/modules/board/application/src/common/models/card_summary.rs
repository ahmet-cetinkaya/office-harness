// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{Card, CardId, CardStatus, CardTitle, Changer};

/// How many characters of a note the person's windows get with a card, so that
/// a card can show an excerpt without the frame carrying the whole note.
pub const BODY_START_CHARACTERS: usize = 300;

/// The first `BODY_START_CHARACTERS` characters of `note`. It cuts on a
/// character, never inside a UTF-8 sequence.
#[must_use]
pub fn body_start(note: &str) -> String {
    note.chars().take(BODY_START_CHARACTERS).collect()
}

/// A card without its note, but with the start of it: what the list, an
/// answer, and an event carry, so that a frame stays small however long the
/// notes are.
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
    pub comment_count: u32,
    pub attachment_count: u32,
    pub body_start: String,
}

impl From<Card> for CardSummary {
    fn from(card: Card) -> Self {
        Self {
            body_start: body_start(card.note.as_str()),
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
            comment_count: card.comment_count,
            attachment_count: card.attachment_count,
        }
    }
}
