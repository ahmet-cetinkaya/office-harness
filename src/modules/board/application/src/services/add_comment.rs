// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{
    BoardRule, COMMENT_CAP, COMMENT_TEXT_FIELD, CardId, Comment, CommentAuthor, CommentId,
    CommentText,
};

use super::BoardLock;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;
use crate::common::models::NewComment;

/// A comment that the person or an agent adds to a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddCommentInput {
    pub card_id: CardId,
    pub text: String,
    pub author: CommentAuthor,
    pub mention_ids: Vec<String>,
    /// The agent that must hold the card as its assignee when the comment is
    /// kept, checked under the board lock; `None` binds no one.
    pub required_assignee: Option<String>,
}

/// Adds a comment to a card. A comment is not a change of the card, so it
/// needs no version.
#[derive(Clone)]
pub struct AddComment {
    store: Arc<dyn BoardStore>,
    lock: BoardLock,
}

impl AddComment {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>, lock: BoardLock) -> Self {
        Self { store, lock }
    }

    /// Keeps the comment when its text meets the rules and the card holds
    /// fewer than `COMMENT_CAP` comments.
    ///
    /// # Errors
    /// `Invalid`, `NotFound`, `NotAssignee`, `CommentCapReached`, `Storage`.
    pub fn run(&self, input: &AddCommentInput) -> Result<Comment, BoardApplicationError> {
        let text = parse_comment_text(&input.text)?;
        let _guard = self.lock.acquire();
        let card = self
            .store
            .get(input.card_id)?
            .ok_or(BoardApplicationError::NotFound)?;
        if input
            .required_assignee
            .as_ref()
            .is_some_and(|required| card.assignee_id.as_ref() != Some(required))
        {
            return Err(BoardApplicationError::NotAssignee);
        }
        if card.comment_count >= COMMENT_CAP {
            return Err(BoardApplicationError::CommentCapReached { cap: COMMENT_CAP });
        }
        self.store.add_comment(&NewComment {
            id: CommentId::generate(),
            card_id: input.card_id,
            text,
            author: input.author.clone(),
            mention_ids: input.mention_ids.clone(),
        })
    }
}

/// The text as kept, or the rule that it broke.
pub(super) fn parse_comment_text(text: &str) -> Result<CommentText, BoardApplicationError> {
    CommentText::parse(text).map_err(|rule| {
        BoardApplicationError::Invalid(vec![BoardRule {
            field: COMMENT_TEXT_FIELD,
            rule,
        }])
    })
}

#[cfg(test)]
#[path = "add_comment.tests.rs"]
mod tests;
