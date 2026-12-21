// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{AttachmentRule, BoardRule};
use thiserror::Error;

use crate::common::models::CardSummary;

/// What a board use case can fail with, mapped to the wire error codes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum BoardApplicationError {
    /// Each failing field and its rule; nothing was kept.
    #[error("{} field(s) break a rule", .0.len())]
    Invalid(Vec<BoardRule>),
    #[error("the board already has {cap} cards, the card cap")]
    CapReached { cap: u32 },
    /// The card changed after the window last saw it; `current` is the card
    /// as the office keeps it now.
    #[error("the card changed in another window")]
    Conflict { current: Box<CardSummary> },
    #[error("the card is gone")]
    NotFound,
    #[error("the card already has {cap} comments, the comment cap")]
    CommentCapReached { cap: u32 },
    #[error("the board is for CEO and team lead agents; this agent is a member")]
    NotAssignee,
    /// The file broke a rule; nothing of it was kept.
    #[error("the file cannot be kept: {0}")]
    AttachmentRefused(AttachmentRule),
    #[error("the attachment is gone")]
    AttachmentGone,
    #[error("the comment is gone")]
    CommentGone,
    #[error("only the person's own comment can be edited")]
    NotOwnComment,
    #[error("storage failure: {message}")]
    Storage {
        message: String,
        /// True when the disk, not the request, is at fault.
        is_disk_failure: bool,
    },
}

impl BoardApplicationError {
    #[must_use]
    pub const fn is_disk_failure(&self) -> bool {
        matches!(
            self,
            Self::Storage {
                is_disk_failure: true,
                ..
            }
        )
    }
}
