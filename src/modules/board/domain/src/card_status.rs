// SPDX-License-Identifier: AGPL-3.0-or-later

use std::str::FromStr;

use thiserror::Error;

/// The four columns of the board, in the order the board shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardStatus {
    Todo,
    Doing,
    Blocked,
    Done,
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("card status must be todo, doing, blocked, or done: {0}")]
pub struct CardStatusError(String);

impl CardStatus {
    /// Every status in column order.
    pub const ALL: [Self; 4] = [Self::Todo, Self::Doing, Self::Blocked, Self::Done];

    #[must_use]
    pub const fn as_text(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Blocked => "blocked",
            Self::Done => "done",
        }
    }
}

impl FromStr for CardStatus {
    type Err = CardStatusError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_text() == text)
            .ok_or_else(|| CardStatusError(text.to_owned()))
    }
}

#[cfg(test)]
#[path = "card_status.tests.rs"]
mod tests;
