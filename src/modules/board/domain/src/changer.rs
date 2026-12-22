// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

use crate::CommentAuthor;

const PERSON: &str = "person";
const AGENT: &str = "agent";
const OFFICE: &str = "office";

/// Who made the last change of a card. An agent is named by the name it had
/// at the change, so a later rename or delete of the agent changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Changer {
    Person,
    Agent { name: String },
    Office,
}

impl From<&CommentAuthor> for Changer {
    /// The changer that a comment or an attachment of this author stands for.
    fn from(author: &CommentAuthor) -> Self {
        match author {
            CommentAuthor::Person => Self::Person,
            CommentAuthor::Agent { name, .. } => Self::Agent { name: name.clone() },
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("stored changer is invalid: {kind}")]
pub struct ChangerError {
    kind: String,
}

impl Changer {
    /// The kind as it is stored and sent: `person`, `agent`, or `office`.
    #[must_use]
    pub const fn kind_text(&self) -> &'static str {
        match self {
            Self::Person => PERSON,
            Self::Agent { .. } => AGENT,
            Self::Office => OFFICE,
        }
    }

    /// The agent's name; only an agent has one.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Agent { name } => Some(name),
            Self::Person | Self::Office => None,
        }
    }

    /// Reads a changer from its stored kind and name.
    ///
    /// # Errors
    /// The kind is unknown, or an agent has no name.
    pub fn from_stored(kind: &str, name: Option<&str>) -> Result<Self, ChangerError> {
        match (kind, name) {
            (PERSON, _) => Ok(Self::Person),
            (OFFICE, _) => Ok(Self::Office),
            (AGENT, Some(name)) => Ok(Self::Agent {
                name: name.to_owned(),
            }),
            _ => Err(ChangerError {
                kind: kind.to_owned(),
            }),
        }
    }
}

#[cfg(test)]
#[path = "changer.tests.rs"]
mod tests;
