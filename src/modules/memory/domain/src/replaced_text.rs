// SPDX-License-Identifier: AGPL-3.0-or-later

//! Texts in which a secret value was replaced by its placeholder. The
//! placeholder can be longer than the value, and it can make two titles
//! equal, so these texts are brought back into the rules (0100/D10).

use crate::{Content, SOURCE_MAX_CHARS, TEXT_MAX_CHARS, TITLE_MAX_CHARS};

const PLACEHOLDER_START: &str = "[secret ";
const PLACEHOLDER_END: char = ']';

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

/// The title with a number at its end, within the limit of a title.
#[must_use]
pub fn numbered_title(title: &str, number: usize) -> String {
    let suffix = format!(" {number}");
    let room = TITLE_MAX_CHARS.saturating_sub(suffix.chars().count());
    cut_to(title, room) + &suffix
}

/// Cuts the end of a text that is too long, before a placeholder and never
/// inside one.
fn cut_to(text: &str, max: usize) -> String {
    let Some((end, _)) = text.char_indices().nth(max) else {
        return text.to_owned();
    };
    let kept = &text[..end];
    let kept = match kept.rfind(PLACEHOLDER_START) {
        Some(start) if !kept[start..].contains(PLACEHOLDER_END) => &kept[..start],
        // The cut can also stand inside the first letters of a placeholder.
        _ => (1..PLACEHOLDER_START.len())
            .filter_map(|length| end.checked_sub(length))
            .find(|&start| {
                text.is_char_boundary(start) && text[start..].starts_with(PLACEHOLDER_START)
            })
            .map_or(kept, |start| &text[..start]),
    };
    kept.trim_end().to_owned()
}

#[cfg(test)]
#[path = "replaced_text.tests.rs"]
mod tests;
