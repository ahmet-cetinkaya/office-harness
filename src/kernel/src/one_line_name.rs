// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::is_forbidden_in_one_line_name;

/// The rule that a name on one line breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneLineNameFault {
    Empty,
    TooLong,
    ForbiddenCharacter,
    EdgeSpace,
}

/// The rule that a task name and the name of a session share (0052/FR-001,
/// 0102/FR-001): 1 to `max_chars` printable characters on one line, with no
/// space at either end. Nothing is trimmed.
///
/// # Errors
/// The first rule that `text` breaks.
pub fn check_one_line_name(text: &str, max_chars: usize) -> Result<(), OneLineNameFault> {
    if text.is_empty() {
        return Err(OneLineNameFault::Empty);
    }
    if text.chars().count() > max_chars {
        return Err(OneLineNameFault::TooLong);
    }
    if text.chars().any(is_forbidden_in_one_line_name) {
        return Err(OneLineNameFault::ForbiddenCharacter);
    }
    if text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace) {
        return Err(OneLineNameFault::EdgeSpace);
    }
    Ok(())
}
