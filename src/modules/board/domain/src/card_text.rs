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
        note_text(text, NOTE_MAX_CHARS).map(Self)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The text with line feeds for line ends, when it has at most `max_chars`
/// characters and no control character except line feed and tab. A comment
/// follows the rules of a note with its own length.
pub(crate) fn note_text(text: &str, max_chars: usize) -> Result<String, TextRule> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    check_length(&normalized, max_chars)?;
    if normalized.chars().any(is_forbidden_in_note) {
        return Err(TextRule::ControlCharacter);
    }
    Ok(normalized)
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
    let rules = failed_rules(Some(&title), Some(&note));
    match (title, note) {
        (Ok(title), Ok(note)) => Ok((title, note)),
        _ => Err(rules),
    }
}

/// Checks the title and the note that a save sends; a text that is not sent
/// is not checked.
///
/// # Errors
/// Every failing field and its rule, title first.
pub fn validate_optional_card_text(
    title: Option<&str>,
    note: Option<&str>,
) -> Result<(Option<CardTitle>, Option<CardNote>), Vec<BoardRule>> {
    let title = title.map(CardTitle::parse);
    let note = note.map(CardNote::parse);
    let rules = failed_rules(title.as_ref(), note.as_ref());
    if !rules.is_empty() {
        return Err(rules);
    }
    Ok((title.and_then(Result::ok), note.and_then(Result::ok)))
}

fn failed_rules(
    title: Option<&Result<CardTitle, TextRule>>,
    note: Option<&Result<CardNote, TextRule>>,
) -> Vec<BoardRule> {
    let title = title.and_then(|parsed| failed_rule(TITLE_FIELD, parsed.as_ref().err()));
    let note = note.and_then(|parsed| failed_rule(NOTE_FIELD, parsed.as_ref().err()));
    [title, note].into_iter().flatten().collect()
}

fn failed_rule(field: &'static str, rule: Option<&TextRule>) -> Option<BoardRule> {
    rule.map(|rule| BoardRule { field, rule: *rule })
}

#[cfg(test)]
#[path = "card_text.tests.rs"]
mod tests;
