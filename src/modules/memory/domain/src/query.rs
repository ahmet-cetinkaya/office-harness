// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Content, MemoryField, MemoryRule};

pub const QUERY_MAX_CHARS: usize = 200;

/// The different words of a search (0100/FR-003). An entry matches when each
/// word is in its title or its text, ignoring case, also inside a longer word. A query
/// with no word matches every entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    text: String,
    words: Vec<String>,
}

/// How many words of a query an entry has. The greater one is the nearer one:
/// it has more words or, with as many, more of them in its title.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WordMatch {
    pub words: usize,
    pub in_title: usize,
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
        let mut words: Vec<String> = Vec::new();
        for word in text.split_whitespace().map(str::to_lowercase) {
            if !words.contains(&word) {
                words.push(word);
            }
        }
        Ok(Self {
            text: text.to_owned(),
            words,
        })
    }

    /// The query as the agent wrote it.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub const fn has_words(&self) -> bool {
        !self.words.is_empty()
    }

    #[must_use]
    pub fn count_in(&self, content: &Content) -> WordMatch {
        let title = content.title.to_lowercase();
        let text = content.text.to_lowercase();
        let in_title = self.words.iter().filter(|word| title.contains(*word));
        let words = self
            .words
            .iter()
            .filter(|word| title.contains(*word) || text.contains(*word));
        WordMatch {
            words: words.count(),
            in_title: in_title.count(),
        }
    }

    #[must_use]
    pub fn matches(&self, content: &Content) -> bool {
        self.count_in(content).words == self.words.len()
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
