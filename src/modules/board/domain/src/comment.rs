// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use thiserror::Error;
use uuid::Uuid;

use crate::{CardId, CommentText};

/// How many comments one card may hold.
pub const COMMENT_CAP: u32 = 500;

const PERSON: &str = "person";
const AGENT: &str = "agent";

/// Identifier of a comment; the office makes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CommentId(Uuid);

#[derive(Debug, Error, PartialEq, Eq)]
#[error("comment id is not a valid UUID: {0}")]
pub struct CommentIdError(String);

impl CommentId {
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

impl fmt::Display for CommentId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for CommentId {
    type Err = CommentIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(text)
            .map(Self)
            .map_err(|_| CommentIdError(text.to_owned()))
    }
}

/// Who wrote a comment. An agent is kept by its id and by the name it had
/// then, so a later rename or delete of the agent changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommentAuthor {
    Person,
    Agent { agent_id: String, name: String },
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("stored comment author is invalid: {kind}")]
pub struct CommentAuthorError {
    kind: String,
}

impl CommentAuthor {
    /// The kind as it is stored and sent: `person` or `agent`.
    #[must_use]
    pub const fn kind_text(&self) -> &'static str {
        match self {
            Self::Person => PERSON,
            Self::Agent { .. } => AGENT,
        }
    }

    #[must_use]
    pub fn agent_id(&self) -> Option<&str> {
        match self {
            Self::Agent { agent_id, .. } => Some(agent_id),
            Self::Person => None,
        }
    }

    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Agent { name, .. } => Some(name),
            Self::Person => None,
        }
    }

    /// Reads an author from its stored kind, agent id, and name.
    ///
    /// # Errors
    /// The kind is unknown, or an agent has no id or no name.
    pub fn from_stored(
        kind: &str,
        agent_id: Option<&str>,
        name: Option<&str>,
    ) -> Result<Self, CommentAuthorError> {
        match (kind, agent_id, name) {
            (PERSON, _, _) => Ok(Self::Person),
            (AGENT, Some(agent_id), Some(name)) => Ok(Self::Agent {
                agent_id: agent_id.to_owned(),
                name: name.to_owned(),
            }),
            _ => Err(CommentAuthorError {
                kind: kind.to_owned(),
            }),
        }
    }
}

/// One comment of a card. `created_at` and `edited_at` are milliseconds since
/// the epoch. `mention_ids` are the ids of the agents that the text mentions
/// and that existed when it was kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub id: CommentId,
    pub card_id: CardId,
    pub text: CommentText,
    pub author: CommentAuthor,
    pub created_at: i64,
    pub edited_at: Option<i64>,
    pub mention_ids: Vec<String>,
}

#[cfg(test)]
#[path = "comment.tests.rs"]
mod tests;
