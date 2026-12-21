// SPDX-License-Identifier: AGPL-3.0-or-later

use board_application::common::errors::BoardApplicationError;
use serde_json::{Value, json};
use wire::ErrorCode;

use super::requester::Requester;
use crate::mappings::{card_summary_json, rules_json};

/// A failed request: the wire code and a message that names the field or
/// card at fault. `fields` is what an `invalid` answer lists (each failing
/// field with its rule, or the cap) or what a `conflict` answer carries (the
/// current card). `disk_failure` is the text for `storage.error` when the
/// disk, not the request, is at fault.
#[derive(Debug, PartialEq)]
pub struct HandlerError {
    pub code: ErrorCode,
    pub message: String,
    pub fields: Option<Value>,
    pub disk_failure: Option<String>,
}

impl HandlerError {
    #[must_use]
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::plain(ErrorCode::Invalid, message)
    }

    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::plain(ErrorCode::NotFound, message)
    }

    #[must_use]
    pub fn refused(message: impl Into<String>) -> Self {
        Self::plain(ErrorCode::Refused, message)
    }

    fn plain(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fields: None,
            disk_failure: None,
        }
    }
}

impl HandlerError {
    /// The wire answer to a use case failure, in the words that suit the
    /// requester.
    #[must_use]
    pub fn from_application(error: BoardApplicationError, requester: &Requester) -> Self {
        let message = error.to_string();
        match error {
            BoardApplicationError::Invalid(rules) => Self {
                fields: Some(rules_json(&rules)),
                message: rules
                    .iter()
                    .map(|entry| format!("{} {}", entry.field, entry.rule))
                    .collect::<Vec<_>>()
                    .join("; "),
                ..Self::plain(ErrorCode::Invalid, "")
            },
            BoardApplicationError::CapReached { cap }
            | BoardApplicationError::CommentCapReached { cap } => Self {
                fields: Some(json!([{ "cap": cap }])),
                ..Self::plain(ErrorCode::Invalid, message)
            },
            BoardApplicationError::NotOwnComment | BoardApplicationError::NotAssignee => {
                Self::plain(ErrorCode::Refused, message)
            }
            BoardApplicationError::AttachmentRefused(_) => Self::plain(ErrorCode::Invalid, message),
            BoardApplicationError::CommentGone | BoardApplicationError::AttachmentGone => {
                Self::not_found(message)
            }
            BoardApplicationError::Conflict { current } => Self {
                fields: Some(json!({ "current": card_summary_json(&current) })),
                ..Self::plain(ErrorCode::Conflict, requester.conflict_message())
            },
            BoardApplicationError::NotFound => Self::not_found(requester.gone_message()),
            BoardApplicationError::Storage {
                is_disk_failure, ..
            } => Self {
                disk_failure: is_disk_failure.then(|| message.clone()),
                ..Self::plain(ErrorCode::Internal, message)
            },
        }
    }
}
