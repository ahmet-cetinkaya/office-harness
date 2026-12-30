// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the daily check of a memory looks for (0101/FR-008).

use kernel::Timestamp;

use crate::{MemoryId, UnknownWord};

/// A scope is near its cap from this many active entries on (0101/A5).
pub const NEAR_CAP_ENTRIES: usize = 180;
/// The most similar titles that one entry is flagged for (0101/FR-008).
/// Numbered titles all match each other, so a full scope would have thousands.
pub const SIMILAR_TITLE_CAP: usize = 5;
const DAY_MS: i64 = 24 * 60 * 60 * 1_000;
const NOT_READ_LIMIT_MS: i64 = 90 * DAY_MS;
/// One character in so many may differ between two titles that nearly match
/// (0101/A3).
const CHARS_PER_DIFFERENCE: usize = 10;

/// Why an entry needs a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlagReason {
    SimilarTitle,
    NotRead,
    SourceGone,
}

impl FlagReason {
    const ALL: [Self; 3] = [Self::SimilarTitle, Self::NotRead, Self::SourceGone];

    /// The word that is stored and sent.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SimilarTitle => "similar_title",
            Self::NotRead => "not_read",
            Self::SourceGone => "source_gone",
        }
    }
}

impl std::str::FromStr for FlagReason {
    type Err = UnknownWord;

    fn from_str(word: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|known| known.as_str() == word)
            .ok_or_else(|| UnknownWord::new("flag reason", word))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag {
    pub entry_id: MemoryId,
    pub reason: FlagReason,
    /// The entry with the similar title.
    pub other_entry_id: Option<MemoryId>,
    pub found_at: Timestamp,
}

/// The setting of the daily check of a scope and what the last one found out
/// about itself. A new scope is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckState {
    pub is_on: bool,
    pub last_check_at: Option<Timestamp>,
    /// False when the last check did not find the folder of the project.
    pub has_checked_sources: bool,
}

impl Default for CheckState {
    fn default() -> Self {
        Self {
            is_on: true,
            last_check_at: None,
            has_checked_sources: true,
        }
    }
}

impl CheckState {
    /// True a day after the last check, and when the clock went back behind it.
    #[must_use]
    pub fn is_due(&self, now: Timestamp) -> bool {
        self.is_on
            && self.last_check_at.is_none_or(|last| {
                let passed = now.as_unix_millis() - last.as_unix_millis();
                !(0..DAY_MS).contains(&passed)
            })
    }
}

/// True when nobody read, wrote, confirmed, approved, or imported the entry
/// for 90 days (0101/A4); `touched_at` is the latest of these moments.
#[must_use]
pub fn is_unread_too_long(touched_at: Timestamp, now: Timestamp) -> bool {
    now.as_unix_millis() - touched_at.as_unix_millis() >= NOT_READ_LIMIT_MS
}

/// A title as the check compares it: without case, punctuation, and repeated
/// spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparedTitle(Vec<char>);

impl ComparedTitle {
    #[must_use]
    pub fn of(title: &str) -> Self {
        let kept: String = title
            .to_lowercase()
            .chars()
            .filter(|character| character.is_alphanumeric() || character.is_whitespace())
            .collect();
        let words: Vec<&str> = kept.split_whitespace().collect();
        Self(words.join(" ").chars().collect())
    }

    /// True for equal titles, and for two that differ in at most one tenth of
    /// the characters of the longer one. A title of punctuation alone matches
    /// none.
    #[must_use]
    pub fn nearly_matches(&self, other: &Self) -> bool {
        let longer = self.0.len().max(other.0.len());
        if self.0.is_empty() || other.0.is_empty() {
            return false;
        }
        differs_at_most(&self.0, &other.0, longer / CHARS_PER_DIFFERENCE)
    }
}

/// Whether at most `limit` characters must be added, removed, or replaced to
/// make one text the other. Only the cells near the diagonal can hold such a
/// number, so a full memory is compared in a short time.
fn differs_at_most(first: &[char], second: &[char], limit: usize) -> bool {
    if first.len().abs_diff(second.len()) > limit {
        return false;
    }
    // The table is needed only from the first difference on.
    let shared = first.iter().zip(second).take_while(|(a, b)| a == b).count();
    let (first, second) = (&first[shared..], &second[shared..]);
    let too_many = limit + 1;
    let mut above: Vec<usize> = (0..=second.len()).map(|cost| cost.min(too_many)).collect();
    for (row, character) in first.iter().enumerate() {
        let row = row + 1;
        let from = row.saturating_sub(limit).max(1);
        let to = (row + limit).min(second.len());
        let mut current = vec![too_many; second.len() + 1];
        if row <= limit {
            current[0] = row;
        }
        for column in from..=to {
            let replaced = above[column - 1] + usize::from(second[column - 1] != *character);
            let cost = replaced.min(above[column] + 1).min(current[column - 1] + 1);
            current[column] = cost.min(too_many);
        }
        if current.iter().all(|cost| *cost > limit) {
            return false;
        }
        above = current;
    }
    above[second.len()] <= limit
}

#[cfg(test)]
#[path = "check.tests.rs"]
mod tests;
