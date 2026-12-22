// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::TextRule;
use crate::card_text::note_text;

pub const COMMENT_MAX_CHARS: usize = 4000;

/// A comment text that meets the text rules of a note with at most 4,000
/// characters, and is not blank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentText(String);

impl CommentText {
    /// # Errors
    /// The first `TextRule` that the text breaks.
    pub fn parse(text: &str) -> Result<Self, TextRule> {
        let comment = note_text(text, COMMENT_MAX_CHARS)?;
        if comment.trim().is_empty() {
            return Err(TextRule::Blank);
        }
        Ok(Self(comment))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "comment_text.tests.rs"]
mod tests;
