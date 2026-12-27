// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::is_format_char;

const NON_JOINER: char = '\u{200C}';
const JOINER: char = '\u{200D}';
const KEYCAP: char = '\u{20E3}';

/// True when `text` holds a character that shows nothing (0100/FR-006). Two
/// kinds are allowed where they belong: a joiner between two letters of a
/// script that needs it, and a variation selector after an emoji.
#[must_use]
pub fn holds_invisible_character(text: &str) -> bool {
    let characters: Vec<char> = text.chars().collect();
    (0..characters.len()).any(|index| shows_nothing(&characters, index))
}

/// The text without the characters that show nothing.
pub fn without_invisible_characters(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    characters
        .iter()
        .enumerate()
        .filter(|&(index, _)| !shows_nothing(&characters, index))
        .map(|(_, character)| character)
        .collect()
}

fn shows_nothing(characters: &[char], index: usize) -> bool {
    let character = characters[index];
    let before = index.checked_sub(1).map(|before| characters[before]);
    let after = characters.get(index + 1).copied();
    if matches!(character, NON_JOINER | JOINER) {
        return !(before.is_some_and(joins) && after.is_some_and(joins));
    }
    if is_variation_selector(character) {
        return !before.is_some_and(|before| takes_selector(before, after));
    }
    is_format_char(character)
}

/// A letter or a mark of a script beyond Latin. A joiner stands after a mark
/// too: in Devanagari it follows the virama, which is no letter.
fn joins(character: char) -> bool {
    const FIRST_SCRIPT_WITH_JOINERS: char = '\u{0600}';
    const LAST_SCRIPT_WITH_JOINERS: char = '\u{1FFF}';
    (FIRST_SCRIPT_WITH_JOINERS..=LAST_SCRIPT_WITH_JOINERS).contains(&character)
        && !is_format_char(character)
        && !character.is_whitespace()
}

fn is_variation_selector(character: char) -> bool {
    matches!(character, '\u{FE00}'..='\u{FE0F}' | '\u{180B}'..='\u{180D}' | '\u{E0100}'..='\u{E01EF}')
}

/// Emoji and the signs that also have an emoji form; a digit only as the
/// start of a keycap.
fn takes_selector(before: char, after: Option<char>) -> bool {
    match before {
        '0'..='9' | '#' | '*' => after == Some(KEYCAP),
        '\u{00A9}' | '\u{00AE}' | '\u{203C}'..='\u{3299}' | '\u{1F000}'..='\u{1FAFF}' => {
            !is_format_char(before) && !before.is_alphabetic()
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "invisible_characters.tests.rs"]
mod tests;
