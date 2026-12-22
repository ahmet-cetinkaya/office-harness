// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{Activity, Changer, Comment, CommentId};

use super::BoardLock;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;

/// The comment to remove and who removes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteCommentInput {
    pub id: CommentId,
    pub remover: Changer,
}

/// The comment as it was, and the activity entry that its removal kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovedComment {
    pub comment: Comment,
    pub activity: Activity,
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

    /// Removes the comment, whoever wrote it, and returns it as it was with
    /// the entry that its removal kept, for the events that tell every window.
    ///
    /// # Errors
    /// `CommentGone`, `Storage`.
    pub fn run(&self, input: &DeleteCommentInput) -> Result<RemovedComment, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let comment = self
            .store
            .comment(input.id)?
            .ok_or(BoardApplicationError::CommentGone)?;
        let activity = self
            .store
            .delete_comment(input.id, &input.remover)?
            .ok_or(BoardApplicationError::CommentGone)?;
        Ok(RemovedComment { comment, activity })
    }
}

#[cfg(test)]
#[path = "delete_comment.tests.rs"]
mod tests;
