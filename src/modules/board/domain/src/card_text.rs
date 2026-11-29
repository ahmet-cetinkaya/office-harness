// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::is_format_char;

use crate::{BoardRule, NOTE_FIELD, TITLE_FIELD, TextRule};

pub const TITLE_MAX_CHARS: usize = 200;
pub const NOTE_MAX_CHARS: usize = 8192;

const LINE_FEED: char = '\n';
const TAB: char = '\t';

/// A card title that meets the text rules: no white space at its ends, not
/// blank, at most 200 characters, no control and no invisible characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardTitle(String);

/// A card note that meets the text rules: line ends are line feeds, at most
/// 8,192 characters, no control character except line feed and tab. It may be
/// empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardNote(String);

impl CardTitle {
    /// # Errors
    /// The first `TextRule` that the title breaks.
    pub fn parse(text: &str) -> Result<Self, TextRule> {
        let title = text.trim();
        if title.is_empty() {
            return Err(TextRule::Blank);
        }
        check_length(title, TITLE_MAX_CHARS)?;
        if title.chars().any(char::is_control) {
            return Err(TextRule::ControlCharacter);
        }
        if title.chars().any(is_format_char) {
            return Err(TextRule::FormatCharacter);
        }
        Ok(Self(title.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl CardNote {
    /// # Errors
    /// The first `TextRule` that the note breaks.
    pub fn parse(text: &str) -> Result<Self, TextRule> {
        let note = text.replace("\r\n", "\n").replace('\r', "\n");
        check_length(&note, NOTE_MAX_CHARS)?;
        if note.chars().any(is_forbidden_in_note) {
            return Err(TextRule::ControlCharacter);
        }
        Ok(Self(note))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn check_length(text: &str, max: usize) -> Result<(), TextRule> {
    if text.chars().count() > max {
        return Err(TextRule::TooLong { max });
    }
    Ok(())
}

fn is_forbidden_in_note(character: char) -> bool {
    character.is_control() && character != LINE_FEED && character != TAB
}

/// Checks the title and the note of a card that the person saves.
///
/// # Errors
/// Every failing field and its rule, title first.
pub fn validate_card_text(
    title: &str,
    note: &str,
) -> Result<(CardTitle, CardNote), Vec<BoardRule>> {
    let title = CardTitle::parse(title);
    let note = CardNote::parse(note);
    match (title, note) {
        (Ok(title), Ok(note)) => Ok((title, note)),
        (title, note) => Err([
            title.err().map(|rule| BoardRule {
                field: TITLE_FIELD,
                rule,
            }),
            note.err().map(|rule| BoardRule {
                field: NOTE_FIELD,
                rule,
            }),
        ]
        .into_iter()
        .flatten()
        .collect()),
    }
}

#[cfg(test)]
#[path = "card_text.tests.rs"]
mod tests;
