// SPDX-License-Identifier: AGPL-3.0-or-later

use std::str::FromStr;

use crate::UnknownWord;

/// The two things that have a memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScopeKind {
    Project,
    Team,
}

impl ScopeKind {
    const ALL: [Self; 2] = [Self::Project, Self::Team];

    /// The word that is stored and sent.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Team => "team",
        }
    }
}

impl FromStr for ScopeKind {
    type Err = UnknownWord;

    fn from_str(word: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|known| known.as_str() == word)
            .ok_or_else(|| UnknownWord::new("scope kind", word))
    }
}

/// The one project or team that an entry belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Scope {
    pub kind: ScopeKind,
    pub id: String,
}

impl Scope {
    #[must_use]
    pub fn project(id: impl Into<String>) -> Self {
        Self {
            kind: ScopeKind::Project,
            id: id.into(),
        }
    }

    #[must_use]
    pub fn team(id: impl Into<String>) -> Self {
        Self {
            kind: ScopeKind::Team,
            id: id.into(),
        }
    }
}
