// SPDX-License-Identifier: AGPL-3.0-or-later

//! Texts in which a secret value was replaced by its placeholder. The
//! placeholder can be longer than the value, and it can make two titles
//! equal, so these texts are brought back into the rules (0100/D10).

use crate::invisible_characters::without_invisible_characters;
use crate::{Content, SOURCE_MAX_CHARS, TEXT_MAX_CHARS, TITLE_MAX_CHARS, title_key};

const PLACEHOLDER_START: &str = "[secret ";
const PLACEHOLDER_END: char = ']';
/// "[secret ", a name of 64 characters, and "]" (0026/FR-016).
const PLACEHOLDER_MAX_CHARS: usize = 8 + 64 + 1;
const FIRST_NUMBER: usize = 2;

/// The content with each text replaced and cut to its limit.
#[must_use]
pub fn replaced_content(content: &Content, replace: &dyn Fn(&str) -> String) -> Content {
    Content {
        title: cut_to(&replace(&content.title), TITLE_MAX_CHARS),
        text: cut_to(&replace(&content.text), TEXT_MAX_CHARS),
        kind: content.kind,
        source: content
            .source
            .as_deref()
            .map(|source| cut_to(&replace(source), SOURCE_MAX_CHARS)),
    }
}

/// The title itself, or with the first number at its end that makes it free.
/// `is_taken` gets the key of a title.
#[must_use]
pub fn free_title(title: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let numbered = (FIRST_NUMBER..).map(|number| numbered_title(title, number));
    std::iter::once(title.to_owned())
        .chain(numbered)
        .find(|candidate| !is_taken(&title_key(candidate)))
        .unwrap_or_else(|| title.to_owned())
}

/// The title with a number at its end, within the limit of a title.
fn numbered_title(title: &str, number: usize) -> String {
    let suffix = format!(" {number}");
    let room = TITLE_MAX_CHARS.saturating_sub(suffix.chars().count());
    cut_to(title, room) + &suffix
}

/// Cuts the end of a text that is too long, before a placeholder and never
/// inside one. What starts like a placeholder and is longer than any of them is
/// a word of the writer and stays. A joiner that lost its letter to a placeholder or to the cut
/// goes too, because an import refuses it.
#[must_use]
pub fn cut_to(text: &str, max: usize) -> String {
    let Some((end, _)) = text.char_indices().nth(max) else {
        return without_invisible_characters(text);
    };
    let kept = &text[..end];
    let kept = match kept.rfind(PLACEHOLDER_START) {
        Some(start) if may_be_cut_placeholder(&kept[start..]) => &kept[..start],
        // The cut can also stand inside the first letters of a placeholder.
        _ => (1..PLACEHOLDER_START.len())
            .filter_map(|length| end.checked_sub(length))
            .find(|&start| {
                text.is_char_boundary(start) && text[start..].starts_with(PLACEHOLDER_START)
            })
            .map_or(kept, |start| &text[..start]),
    };
    without_invisible_characters(kept.trim_end())
}

/// The end of a cut text that starts like a placeholder and has no end.
fn may_be_cut_placeholder(rest: &str) -> bool {
    !rest.contains(PLACEHOLDER_END) && rest.chars().count() < PLACEHOLDER_MAX_CHARS
}

#[cfg(test)]
#[path = "replaced_text.tests.rs"]
mod tests;
