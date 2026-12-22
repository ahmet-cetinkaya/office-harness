// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{Comment, CommentAuthor, CommentId};

use super::BoardLock;
use super::add_comment::parse_comment_text;
use super::kept_mentions::kept_mentions;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{BoardStore, OfficeDirectory};

/// The new text of a comment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditCommentInput {
    pub id: CommentId,
    pub text: String,
}

/// Edits the text of a comment of the person.
#[derive(Clone)]
pub struct EditComment {
    store: Arc<dyn BoardStore>,
    directory: Arc<dyn OfficeDirectory>,
    lock: BoardLock,
}

impl EditComment {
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

    /// Keeps the new text under the same rules as a new comment. Only a
    /// comment of the person can be edited, because only the person edits.
    ///
    /// # Errors
    /// `Invalid`, `CommentGone`, `NotOwnComment`, `Storage`.
    pub fn run(&self, input: &EditCommentInput) -> Result<Comment, BoardApplicationError> {
        let text = parse_comment_text(&input.text)?;
        let _guard = self.lock.acquire();
        let comment = self
            .store
            .comment(input.id)?
            .ok_or(BoardApplicationError::CommentGone)?;
        if comment.author != CommentAuthor::Person {
            return Err(BoardApplicationError::NotOwnComment);
        }
        let mention_ids = kept_mentions(&*self.directory, &text, &comment.mention_ids)?;
        self.store
            .edit_comment(input.id, &text, &mention_ids)?
            .ok_or(BoardApplicationError::CommentGone)
    }
}

#[cfg(test)]
#[path = "edit_comment.tests.rs"]
mod tests;
