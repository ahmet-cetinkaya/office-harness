// SPDX-License-Identifier: AGPL-3.0-or-later

use std::str::FromStr;

use crate::UnknownWord;

/// What an entry holds (0100 Terms).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryKind {
    Fact,
    Decision,
    HowTo,
    Warning,
}

impl EntryKind {
    const ALL: [Self; 4] = [Self::Fact, Self::Decision, Self::HowTo, Self::Warning];

    /// The word that is stored and sent.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fact => "fact",
            Self::Decision => "decision",
            Self::HowTo => "how-to",
            Self::Warning => "warning",
        }
    }
}

impl FromStr for EntryKind {
    type Err = UnknownWord;

    fn from_str(word: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|known| known.as_str() == word)
            .ok_or_else(|| UnknownWord::new("entry kind", word))
    }
}
