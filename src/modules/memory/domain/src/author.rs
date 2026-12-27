// SPDX-License-Identifier: AGPL-3.0-or-later

use std::str::FromStr;

use crate::UnknownWord;

/// Who wrote a version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuthorKind {
    Person,
    Agent,
    Temp,
}

impl AuthorKind {
    const ALL: [Self; 3] = [Self::Person, Self::Agent, Self::Temp];

    /// The word that is stored and sent.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Agent => "agent",
            Self::Temp => "temp",
        }
    }
}

impl FromStr for AuthorKind {
    type Err = UnknownWord;

    fn from_str(word: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|known| known.as_str() == word)
            .ok_or_else(|| UnknownWord::new("author kind", word))
    }
}

/// The author as it was at the write, so a later rename, archive, or delete
/// of the agent changes nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Author {
    pub kind: AuthorKind,
    /// The id of the agent; the person has none, nor has an imported author.
    pub agent_id: Option<String>,
    pub name: String,
}

impl Author {
    /// The person who owns the office.
    #[must_use]
    pub fn person() -> Self {
        Self {
            kind: AuthorKind::Person,
            agent_id: None,
            name: "You".to_owned(),
        }
    }

    #[must_use]
    pub fn is_person(&self) -> bool {
        self.kind == AuthorKind::Person
    }

    #[must_use]
    pub fn is_agent(&self, agent_id: &str) -> bool {
        self.agent_id.as_deref() == Some(agent_id)
    }
}
