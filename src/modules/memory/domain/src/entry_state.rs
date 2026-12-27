// SPDX-License-Identifier: AGPL-3.0-or-later

use std::str::FromStr;

use crate::UnknownWord;

/// `Active` entries are found by agents, `Proposed` ones wait for the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryState {
    Active,
    Proposed,
    Rejected,
    Archived,
}

impl EntryState {
    const ALL: [Self; 4] = [Self::Active, Self::Proposed, Self::Rejected, Self::Archived];

    /// The word that is stored and sent.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Proposed => "proposed",
            Self::Rejected => "rejected",
            Self::Archived => "archived",
        }
    }
}

impl FromStr for EntryState {
    type Err = UnknownWord;

    fn from_str(word: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|known| known.as_str() == word)
            .ok_or_else(|| UnknownWord::new("entry state", word))
    }
}
