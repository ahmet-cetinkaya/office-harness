// SPDX-License-Identifier: AGPL-3.0-or-later

//! The links in the text of an entry (0119/FR-001): a title between double
//! square brackets on one line.

use std::collections::HashSet;

use crate::title_key;

/// Of one entry only this many different links count.
pub const COUNTED_LINK_CAP: usize = 50;

const OPENING: &str = "[[";
const CLOSING: &str = "]]";
const LINE_FEED: char = '\n';

/// A link as the text has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenLink<'text> {
    /// Everything between the brackets, the spaces at the ends too.
    pub written: &'text str,
    /// Equal for two links that differ only in case or in those spaces.
    pub key: String,
}

/// The links that count, in the order of the text. Each written form stands
/// once, so more than `COUNTED_LINK_CAP` forms can share the keys that count.
#[must_use]
pub fn counted_links(text: &str) -> Vec<WrittenLink<'_>> {
    let mut forms = HashSet::new();
    let mut keys = HashSet::new();
    text.split(LINE_FEED)
        .flat_map(written_titles)
        .filter(|written| forms.insert(*written))
        .map(|written| WrittenLink {
            written,
            key: link_key(written.trim()),
        })
        .filter(|link| {
            if keys.len() < COUNTED_LINK_CAP {
                keys.insert(link.key.clone());
            }
            keys.contains(&link.key)
        })
        .collect()
}

/// What a link and a title are compared by. As `title_key`, and the four forms
/// of the letter i are one, because "I" is the capital of one in English and of
/// another in Turkish.
#[must_use]
pub(crate) fn link_key(title: &str) -> String {
    // The capital with a dot becomes an i with a dot of its own.
    title_key(title)
        .replace("i\u{307}", "i")
        .replace('\u{131}', "i")
}

fn written_titles(line: &str) -> Vec<&str> {
    let mut titles = Vec::new();
    let mut rest = line;
    while let Some(opening) = rest.find(OPENING) {
        let after_opening = &rest[opening + OPENING.len()..];
        rest = match title_length(after_opening) {
            Some(length) => {
                titles.push(&after_opening[..length]);
                &after_opening[length + CLOSING.len()..]
            }
            // The second bracket can open a link of its own.
            None => &rest[opening + 1..],
        };
    }
    titles
}

/// Where the title that starts here ends, in bytes: at the first `]]` that
/// leaves each bracket inside with its partner. `None` when no title that can
/// be linked starts here.
fn title_length(text: &str) -> Option<usize> {
    let mut open_brackets = 0_usize;
    for (position, character) in text.char_indices() {
        let from_here = &text[position..];
        match character {
            '[' if from_here.starts_with(OPENING) => return None,
            '[' => open_brackets += 1,
            ']' if open_brackets > 0 => open_brackets -= 1,
            ']' if from_here.starts_with(CLOSING) => {
                let title = &text[..position];
                let is_title = !title.trim().is_empty() && !title.contains(CLOSING);
                return is_title.then_some(position);
            }
            ']' => return None,
            _ => {}
        }
    }
    None
}

#[cfg(test)]
#[path = "links.tests.rs"]
mod tests;
