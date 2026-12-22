// SPDX-License-Identifier: AGPL-3.0-or-later

const ADDRESS_START: &str = "](mention:";
const ADDRESS_END: char = ')';
const LABEL_START: char = '[';
const NAME_SIGN: char = '@';
const ESCAPE: char = '\\';

/// The agent ids that a comment text mentions, each once, in the order of the
/// text. A mention is a markdown link `[@Name](mention:<agent id>)` (0090/D15).
/// The text is not parsed as markdown, so a mention that is written inside
/// code counts too: it only adds an id, and an id gives no access.
#[must_use]
pub fn mentioned_agent_ids(text: &str) -> Vec<&str> {
    let mut ids = Vec::new();
    for (label_end, _) in text.match_indices(ADDRESS_START) {
        let address = &text[label_end + ADDRESS_START.len()..];
        let Some((id, _)) = address.split_once(ADDRESS_END) else {
            break;
        };
        if !id.is_empty() && ends_with_mention_label(&text[..label_end]) && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// Whether the text ends with an open label that starts with `@`.
fn ends_with_mention_label(before: &str) -> bool {
    if is_escaped(before) {
        return false;
    }
    before
        .rmatch_indices(LABEL_START)
        .find(|(start, _)| !is_escaped(&before[..*start]))
        .is_some_and(|(start, _)| before[start + LABEL_START.len_utf8()..].starts_with(NAME_SIGN))
}

/// Whether the character after `before` is escaped: an odd run of backslashes
/// stands before it.
fn is_escaped(before: &str) -> bool {
    let run = before.chars().rev().take_while(|sign| *sign == ESCAPE);
    run.count() % 2 == 1
}

#[cfg(test)]
#[path = "mention.tests.rs"]
mod tests;
