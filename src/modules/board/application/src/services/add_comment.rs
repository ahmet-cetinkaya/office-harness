// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{
    BoardRule, COMMENT_CAP, COMMENT_TEXT_FIELD, CardId, Comment, CommentAuthor, CommentId,
    CommentText,
};

use super::BoardLock;
use super::create_card::request_key_rule;
use super::kept_mentions::kept_mentions;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{BoardStore, OfficeDirectory};
use crate::common::models::NewComment;

/// A comment that the person or an agent adds to a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddCommentInput {
    pub card_id: CardId,
    pub text: String,
    pub author: CommentAuthor,
    /// The agent that must hold the card as its assignee when the comment is
    /// kept, checked under the board lock; `None` binds no one.
    pub required_assignee: Option<String>,
    /// Made by the sender for one comment; a repeat of the key on the same
    /// card keeps one comment. `None` keeps every request as a new comment.
    pub request_key: Option<String>,
}

/// The comment that the add kept, or that an earlier add with the same key
/// kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    pub comment: Comment,
    pub repeated: bool,
}

/// Adds a comment to a card. A comment is not a change of the card, so it
/// needs no version.
#[derive(Clone)]
pub struct AddComment {
    store: Arc<dyn BoardStore>,
    directory: Arc<dyn OfficeDirectory>,
    lock: BoardLock,
}

impl AddComment {
    #[must_use]
    pub fn new(
        store: Arc<dyn BoardStore>,
        directory: Arc<dyn OfficeDirectory>,
        lock: BoardLock,
    ) -> Self {
        Self {
            store,
            directory,
            lock,
        }
    }

    /// A key that the card already holds answers with that comment and keeps
    /// nothing again, so a repeated add keeps one comment. Otherwise the
    /// comment is kept when its text meets the rules and the card holds fewer
    /// than `COMMENT_CAP` comments.
    ///
    /// # Errors
    /// `Invalid`, `NotFound`, `NotAssignee`, `CommentCapReached`, `Storage`.
    pub fn run(&self, input: &AddCommentInput) -> Result<Added, BoardApplicationError> {
        if let Some(rule) = input.request_key.as_deref().and_then(request_key_rule) {
            return Err(BoardApplicationError::Invalid(vec![rule]));
        }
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
        if let Some(earlier) = self.earlier_comment(input)? {
            return Ok(Added {
                comment: earlier,
                repeated: true,
            });
        }
        if card.comment_count >= COMMENT_CAP {
            return Err(BoardApplicationError::CommentCapReached { cap: COMMENT_CAP });
        }
        let mention_ids = kept_mentions(&*self.directory, &text, &[])?;
        let comment = self.store.add_comment(&NewComment {
            id: CommentId::generate(),
            card_id: input.card_id,
            text,
            author: input.author.clone(),
            mention_ids,
            request_key: input.request_key.clone(),
        })?;
        Ok(Added {
            comment,
            repeated: false,
        })
    }

    fn earlier_comment(
        &self,
        input: &AddCommentInput,
    ) -> Result<Option<Comment>, BoardApplicationError> {
        input.request_key.as_deref().map_or(Ok(None), |key| {
            self.store.find_comment_by_key(input.card_id, key)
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
