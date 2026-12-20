// SPDX-License-Identifier: AGPL-3.0-or-later

const LINE_FEED: char = '\n';

/// A text that a person typed, ready to keep: CRLF becomes LF. `None` when
/// the text holds a lone CR, any other C0, DEL, or C1 character, because a
/// control character other than a line break could act on the terminal of an
/// agent that is told the text.
pub(super) fn typed_text(text: &str) -> Option<String> {
    let text = text.replace("\r\n", "\n");
    let has_control = text
        .chars()
        .any(|character| character.is_control() && character != LINE_FEED);
    (!has_control).then_some(text)
}
