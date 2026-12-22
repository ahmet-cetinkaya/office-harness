// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

pub const TITLE_FIELD: &str = "title";
pub const NOTE_FIELD: &str = "note";
pub const PROJECT_FIELD: &str = "project_id";
pub const ASSIGNEE_FIELD: &str = "assignee_id";
pub const COMMENT_TEXT_FIELD: &str = "text";

/// The rule that a card field broke: a text rule, or a link that names
/// nothing in the office.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
pub enum TextRule {
    #[error("must not be blank")]
    Blank,
    #[error("must have at most {max} characters")]
    TooLong { max: usize },
    #[error("must not have control characters")]
    ControlCharacter,
    #[error("must not have invisible or direction-changing characters")]
    FormatCharacter,
    #[error("does not exist in the office")]
    DoesNotExist,
}

/// One failing field and the rule it broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardRule {
    pub field: &'static str,
    pub rule: TextRule,
}
