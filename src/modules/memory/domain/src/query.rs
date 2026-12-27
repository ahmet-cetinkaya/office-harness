// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Content, MemoryField, MemoryRule};

pub const QUERY_MAX_CHARS: usize = 200;

/// The words of a search (0100/FR-003). An entry matches when each word is in
/// its title or its text, ignoring case, also inside a longer word. A query
/// with no word matches every entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    words: Vec<String>,
}

impl Query {
    /// # Errors
    /// The query is too long.
    pub fn parse(text: &str) -> Result<Self, MemoryRule> {
        if text.chars().count() > QUERY_MAX_CHARS {
            return Err(MemoryRule::TooLong {
                field: MemoryField::Query,
                max: QUERY_MAX_CHARS,
            });
        }
        Ok(Self {
            words: text.split_whitespace().map(str::to_lowercase).collect(),
        })
    }

    #[must_use]
    pub fn matches(&self, content: &Content) -> bool {
        let title = content.title.to_lowercase();
        let text = content.text.to_lowercase();
        self.words
            .iter()
            .all(|word| title.contains(word) || text.contains(word))
    }

    /// True when the title alone holds every word; these entries come first.
    #[must_use]
    pub fn is_in_title(&self, content: &Content) -> bool {
        let title = content.title.to_lowercase();
        self.words.iter().all(|word| title.contains(word))
    }
}

#[cfg(test)]
#[path = "query.tests.rs"]
mod tests;
