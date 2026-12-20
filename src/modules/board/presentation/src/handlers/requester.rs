// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{Changer, CommentAuthor};

const WINDOW_CONFLICT: &str = "the card changed in another window";
const AGENT_CONFLICT: &str = "the card changed after you read it";
const WINDOW_GONE: &str = "the card was deleted in another window";
const AGENT_GONE: &str = "the card was deleted";

/// Who sends a board request: a window of the person, or an agent that the
/// host named from its connection, never from the request. It decides the
/// changer of a change and the words of a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Requester {
    Window,
    Agent {
        id: String,
        name: String,
        /// True for an agent that may touch only the cards assigned to it.
        is_assignee_only: bool,
    },
}

impl Requester {
    #[must_use]
    pub fn changer(&self) -> Changer {
        match self {
            Self::Window => Changer::Person,
            Self::Agent { name, .. } => Changer::Agent { name: name.clone() },
        }
    }

    /// The agent that must hold a card for this requester to comment on it.
    #[must_use]
    pub fn required_assignee(&self) -> Option<String> {
        match self {
            Self::Agent {
                id,
                is_assignee_only: true,
                ..
            } => Some(id.clone()),
            _ => None,
        }
    }

    /// The author of a comment that this requester posts.
    #[must_use]
    pub fn comment_author(&self) -> CommentAuthor {
        match self {
            Self::Window => CommentAuthor::Person,
            Self::Agent { id, name, .. } => CommentAuthor::Agent {
                agent_id: id.clone(),
                name: name.clone(),
            },
        }
    }

    pub(crate) const fn conflict_message(&self) -> &'static str {
        match self {
            Self::Window => WINDOW_CONFLICT,
            Self::Agent { .. } => AGENT_CONFLICT,
        }
    }

    pub(crate) const fn gone_message(&self) -> &'static str {
        match self {
            Self::Window => WINDOW_GONE,
            Self::Agent { .. } => AGENT_GONE,
        }
    }
}
