// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{CardId, CommentAuthor, CommentId, CommentText};

/// A comment to keep. The store gives it the time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewComment {
    pub id: CommentId,
    pub card_id: CardId,
    pub text: CommentText,
    pub author: CommentAuthor,
    pub mention_ids: Vec<String>,
    /// Made by the sender; one key keeps one comment on a card.
    pub request_key: Option<String>,
}
