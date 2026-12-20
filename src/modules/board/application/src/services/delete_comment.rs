// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{Changer, Comment, CommentId};

use super::BoardLock;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;

/// The comment to remove and who removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteCommentInput {
    pub id: CommentId,
    pub remover: Changer,
}

/// Removes a comment.
#[derive(Clone)]
pub struct DeleteComment {
    store: Arc<dyn BoardStore>,
    lock: BoardLock,
}

impl DeleteComment {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>, lock: BoardLock) -> Self {
        Self { store, lock }
    }

    /// Removes the comment, whoever wrote it, and returns it as it was, for
    /// the event that tells every window.
    ///
    /// # Errors
    /// `CommentGone`, `Storage`.
    pub fn run(&self, input: &DeleteCommentInput) -> Result<Comment, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let comment = self
            .store
            .comment(input.id)?
            .ok_or(BoardApplicationError::CommentGone)?;
        if !self.store.delete_comment(input.id, &input.remover)? {
            return Err(BoardApplicationError::CommentGone);
        }
        Ok(comment)
    }
}

#[cfg(test)]
#[path = "delete_comment.tests.rs"]
mod tests;
