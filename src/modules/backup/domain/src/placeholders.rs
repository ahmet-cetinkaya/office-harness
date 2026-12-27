// SPDX-License-Identifier: AGPL-3.0-or-later

//! The secret placeholder rules. A placeholder `[secret NAME]` names a secret,
//! and a name must not leave the office, so an export writes `[secret]` and an
//! import refuses a file that still names one.

use std::ops::Range;

use crate::records::OfficeDocument;
use crate::refusal::Refusal;
use crate::string_walk::{first_string_where, for_each_string_mut};

const PLACEHOLDER_OPENING: &str = "[secret ";
const PLACEHOLDER_CLOSING: u8 = b']';
const NAMELESS_PLACEHOLDER: &str = "[secret]";

/// The secret name rule: 1 to 64 characters, the first A-Z, then A-Z, 0-9, or
/// `_`. A host test fails when the secret module's rule differs.
pub const SECRET_NAME_MAX_CHARS: usize = 64;

/// Whether `name` follows the secret name rule.
#[must_use]
pub fn is_secret_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    (1..=SECRET_NAME_MAX_CHARS).contains(&bytes.len())
        && bytes[0].is_ascii_uppercase()
        && bytes.iter().all(|byte| is_name_byte(*byte))
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'
}

/// Whether `text` holds a placeholder that names a secret. `[secret]` and
/// `[secret two words]` are not named.
#[must_use]
pub fn is_named_placeholder(text: &str) -> bool {
    !named_placeholder_spans(text).is_empty()
}

fn named_placeholder_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans: Vec<Range<usize>> = Vec::new();
    for (start, _) in text.match_indices(PLACEHOLDER_OPENING) {
        if spans.last().is_some_and(|span| start < span.end) {
            continue;
        }
        let name_start = start + PLACEHOLDER_OPENING.len();
        let rest = &text.as_bytes()[name_start..];
        let name_length = rest.iter().take_while(|byte| is_name_byte(**byte)).count();
        let closed = rest.get(name_length) == Some(&PLACEHOLDER_CLOSING);
        if closed && is_secret_name(&text[name_start..name_start + name_length]) {
            spans.push(start..name_start + name_length + 1);
        }
    }
    spans
}

/// Replaces every named placeholder of `text` by `[secret]` and counts them.
fn make_text_nameless(text: &mut String) -> usize {
    let spans = named_placeholder_spans(text);
    for span in spans.iter().rev() {
        text.replace_range(span.clone(), NAMELESS_PLACEHOLDER);
    }
    spans.len()
}

/// The text with every named placeholder replaced by `[secret]`.
#[must_use]
pub fn nameless_text(mut text: String) -> String {
    make_text_nameless(&mut text);
    text
}

/// Makes every string of the document nameless and returns the number of
/// placeholders replaced.
///
/// # Errors
/// A `Refusal` when the document cannot be rebuilt after the pass, which a
/// document made of this crate's own types never causes.
pub fn make_nameless(document: &mut OfficeDocument) -> Result<usize, Refusal> {
    let rebuild_failure = |_| Refusal::new("document", "-", "the document could not be rebuilt");
    let mut tree = serde_json::to_value(&*document).map_err(rebuild_failure)?;
    let mut replaced = 0;
    for_each_string_mut(&mut tree, &mut |text| {
        replaced += make_text_nameless(text);
    });
    if replaced > 0 {
        *document = serde_json::from_value(tree).map_err(rebuild_failure)?;
    }
    Ok(replaced)
}

/// How many nameless placeholders (`[secret]`) the strings of the document
/// hold, for the result of an import (FR-008).
///
/// # Errors
/// A `Refusal` when the document cannot be walked, which a document made of
/// this crate's own types never causes.
pub fn count_nameless(document: &OfficeDocument) -> Result<usize, Refusal> {
    let mut counted = 0;
    first_string_where(document, &mut |text| {
        counted += text.matches(NAMELESS_PLACEHOLDER).count();
        false
    })?;
    Ok(counted)
}

#[cfg(test)]
#[path = "placeholders.tests.rs"]
mod tests;
