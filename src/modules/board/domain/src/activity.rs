// SPDX-License-Identifier: AGPL-3.0-or-later

use std::str::FromStr;

use thiserror::Error;

use crate::Changer;

/// How many entries of one card the board keeps.
pub const ACTIVITY_CAP: u32 = 500;

/// What happened to a card. The first entry of every card is
/// `HistoryNotKept` or `Created`, so a different oldest entry means that
/// older ones were removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityKind {
    HistoryNotKept,
    Created,
    Title,
    Body,
    Status,
    Project,
    Assignee,
    AttachmentAdded,
    AttachmentRemoved,
    AttachmentCopied,
    CommentRemoved,
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("activity kind is not known: {0}")]
pub struct ActivityKindError(String);

impl ActivityKind {
    pub const ALL: [Self; 11] = [
        Self::HistoryNotKept,
        Self::Created,
        Self::Title,
        Self::Body,
        Self::Status,
        Self::Project,
        Self::Assignee,
        Self::AttachmentAdded,
        Self::AttachmentRemoved,
        Self::AttachmentCopied,
        Self::CommentRemoved,
    ];

    #[must_use]
    pub const fn as_text(self) -> &'static str {
        match self {
            Self::HistoryNotKept => "history_not_kept",
            Self::Created => "created",
            Self::Title => "title",
            Self::Body => "body",
            Self::Status => "status",
            Self::Project => "project",
            Self::Assignee => "assignee",
            Self::AttachmentAdded => "attachment_added",
            Self::AttachmentRemoved => "attachment_removed",
            Self::AttachmentCopied => "attachment_copied",
            Self::CommentRemoved => "comment_removed",
        }
    }

    /// True for the two kinds that open the history of a card.
    #[must_use]
    pub const fn starts_history(self) -> bool {
        matches!(self, Self::HistoryNotKept | Self::Created)
    }
}

impl FromStr for ActivityKind {
    type Err = ActivityKindError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_text() == text)
            .ok_or_else(|| ActivityKindError(text.to_owned()))
    }
}

/// One entry of a card's activity. `at` is milliseconds since the epoch. The
/// values are the old and the new text of a field, the columns of a move, or
/// the ids of a link; the body keeps neither.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub id: i64,
    pub kind: ActivityKind,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub actor: Changer,
    pub at: i64,
}

/// The kept entries of a card, newest first, and whether older ones were
/// removed to stay within `ACTIVITY_CAP`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardActivity {
    pub entries: Vec<Activity>,
    pub trimmed: bool,
}

#[cfg(test)]
#[path = "activity.tests.rs"]
mod tests;
