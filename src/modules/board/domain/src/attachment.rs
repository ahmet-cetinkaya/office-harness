// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use thiserror::Error;
use uuid::Uuid;

use crate::{AttachmentKind, AttachmentName, CardId, CommentAuthor};

/// The largest file of one attachment: 10 MB.
pub const ATTACHMENT_MAX_BYTES: u64 = 10 * 1024 * 1024;
/// How many attachments one card may hold.
pub const ATTACHMENT_CAP: u32 = 20;
/// The most that the attachments of the whole office may hold: 1 GB.
pub const OFFICE_ATTACHMENT_MAX_BYTES: u64 = 1024 * 1024 * 1024;

/// Who added an attachment; the same person or agent as for a comment.
pub type AttachmentAuthor = CommentAuthor;

/// Identifier of an attachment; the office makes it. The file of an
/// attachment is kept under this id, so no name can change where it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttachmentId(Uuid);

#[derive(Debug, Error, PartialEq, Eq)]
#[error("attachment id is not a valid UUID: {0}")]
pub struct AttachmentIdError(String);

impl AttachmentId {
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Builds an id from its raw value. Tests use this for fixed ids.
    #[must_use]
    pub fn from_u128(value: u128) -> Self {
        Self(Uuid::from_u128(value))
    }
}

impl fmt::Display for AttachmentId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for AttachmentId {
    type Err = AttachmentIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(text)
            .map(Self)
            .map_err(|_| AttachmentIdError(text.to_owned()))
    }
}

/// One file kept for a card. `created_at` is milliseconds since the epoch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub id: AttachmentId,
    pub card_id: CardId,
    pub name: AttachmentName,
    pub kind: AttachmentKind,
    pub size: u64,
    pub author: AttachmentAuthor,
    pub created_at: i64,
}
