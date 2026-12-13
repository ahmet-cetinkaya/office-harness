// SPDX-License-Identifier: AGPL-3.0-or-later

/// Length of a UUID in its 8-4-4-4-12 text form.
const UUID_TEXT_LEN: usize = 36;
/// Where the hyphens of that form stand.
const HYPHEN_POSITIONS: [usize; 4] = [8, 13, 18, 23];

/// Whether `text` is a CLI session id in the one form the office takes: a
/// lowercase UUID in the 8-4-4-4-12 form. Such an id is also a safe file name,
/// with no separator, dot, or upper case, so a forged id cannot name a path.
#[must_use]
pub fn is_cli_session_id(text: &str) -> bool {
    text.len() == UUID_TEXT_LEN
        && text.bytes().enumerate().all(|(index, byte)| {
            if HYPHEN_POSITIONS.contains(&index) {
                byte == b'-'
            } else {
                matches!(byte, b'0'..=b'9' | b'a'..=b'f')
            }
        })
}

#[cfg(test)]
#[path = "cli_session_id.tests.rs"]
mod tests;
