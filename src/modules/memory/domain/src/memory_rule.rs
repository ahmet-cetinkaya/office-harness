// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

/// A stored or sent word that none of the known ones equals.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
#[error("{word:?} is no {what}")]
pub struct UnknownWord {
    what: &'static str,
    word: String,
}

impl UnknownWord {
    #[must_use]
    pub fn new(what: &'static str, word: &str) -> Self {
        Self {
            what,
            word: word.to_owned(),
        }
    }
}

/// The field of an entry that broke a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryField {
    Title,
    Text,
    Kind,
    Source,
    Query,
    Reason,
}

impl MemoryField {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Text => "text",
            Self::Kind => "kind",
            Self::Source => "source",
            Self::Query => "query",
            Self::Reason => "reason",
        }
    }
}

impl std::fmt::Display for MemoryField {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A rule of 0100/FR-001, FR-003, or FR-006 that a field broke. The message
/// names the rule and its value, never the text of the field.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum MemoryRule {
    #[error("the {0} is empty")]
    Empty(MemoryField),
    #[error("the {field} has more than {max} characters")]
    TooLong { field: MemoryField, max: usize },
    #[error("the {0} holds a control character")]
    ControlCharacter(MemoryField),
    #[error("the {0} holds an invisible character")]
    InvisibleCharacter(MemoryField),
    #[error("the kind is none of fact, decision, how-to, and warning")]
    UnknownKind,
}

impl MemoryRule {
    /// The word that names the rule in an answer.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Empty(_) => "blank",
            Self::TooLong { .. } => "too_long",
            Self::ControlCharacter(_) => "control_character",
            Self::InvisibleCharacter(_) => "invisible_character",
            Self::UnknownKind => "unknown_kind",
        }
    }

    #[must_use]
    pub const fn field(&self) -> MemoryField {
        match self {
            Self::Empty(field)
            | Self::ControlCharacter(field)
            | Self::InvisibleCharacter(field)
            | Self::TooLong { field, .. } => *field,
            Self::UnknownKind => MemoryField::Kind,
        }
    }
}
