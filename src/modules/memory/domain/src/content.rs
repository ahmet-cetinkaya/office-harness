// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::invisible_characters::holds_invisible_character;
use crate::{EntryKind, MemoryField, MemoryRule};

pub const TITLE_MAX_CHARS: usize = 120;
pub const TEXT_MAX_CHARS: usize = 2_000;
pub const SOURCE_MAX_CHARS: usize = 300;
pub const REASON_MAX_CHARS: usize = 300;

const LINE_FEED: char = '\n';
const LINE_SEPARATOR: char = '\u{2028}';
const PARAGRAPH_SEPARATOR: char = '\u{2029}';

/// What a writer sends, before any rule was looked at. Stored secret values
/// are replaced in it already, so that the lengths count what is kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContentDraft {
    pub title: String,
    pub text: String,
    pub kind: String,
    pub source: Option<String>,
}

/// The words of one version of an entry (0100/FR-001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    pub title: String,
    pub text: String,
    pub kind: EntryKind,
    pub source: Option<String>,
}

impl Content {
    /// Removes the spaces at the ends and checks every rule of a content.
    ///
    /// # Errors
    /// The first rule that a field broke.
    pub fn parse(draft: &ContentDraft) -> Result<Self, MemoryRule> {
        let title = one_line(MemoryField::Title, &draft.title, TITLE_MAX_CHARS)?;
        let text = draft.text.trim();
        check(MemoryField::Text, text, TEXT_MAX_CHARS, |character| {
            character == LINE_FEED
        })?;
        let kind = draft.kind.parse().map_err(|_| MemoryRule::UnknownKind)?;
        let source = draft
            .source
            .as_deref()
            .filter(|source| !source.trim().is_empty())
            .map(|source| one_line(MemoryField::Source, source, SOURCE_MAX_CHARS))
            .transpose()?;
        Ok(Self {
            title,
            text: text.to_owned(),
            kind,
            source,
        })
    }
}

fn one_line(field: MemoryField, text: &str, max: usize) -> Result<String, MemoryRule> {
    let text = text.trim();
    check(field, text, max, |_| false)?;
    if text.contains([LINE_SEPARATOR, PARAGRAPH_SEPARATOR]) {
        return Err(MemoryRule::ControlCharacter(field));
    }
    Ok(text.to_owned())
}

fn check(
    field: MemoryField,
    text: &str,
    max: usize,
    is_allowed_control: impl Fn(char) -> bool,
) -> Result<(), MemoryRule> {
    if text.is_empty() {
        return Err(MemoryRule::Empty(field));
    }
    if text.chars().count() > max {
        return Err(MemoryRule::TooLong { field, max });
    }
    let is_forbidden_control =
        |character: char| character.is_control() && !is_allowed_control(character);
    if text.chars().any(is_forbidden_control) {
        return Err(MemoryRule::ControlCharacter(field));
    }
    if holds_invisible_character(text) {
        return Err(MemoryRule::InvisibleCharacter(field));
    }
    Ok(())
}

/// Checks why an agent wants an entry removed (0101/FR-007) and removes the
/// spaces at its ends.
///
/// # Errors
/// The rule that the reason broke.
pub fn parse_reason(reason: &str) -> Result<String, MemoryRule> {
    one_line(MemoryField::Reason, reason, REASON_MAX_CHARS)
}

/// Two titles with the same key are equal, ignoring case.
#[must_use]
pub fn title_key(title: &str) -> String {
    title.to_lowercase()
}

#[cfg(test)]
#[path = "content.tests.rs"]
mod tests;
