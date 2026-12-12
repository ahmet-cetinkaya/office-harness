// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::errors::HierarchyError;

/// The longest task id, in characters (0052/FR-001).
pub const TASK_ID_MAX_CHARS: usize = 32;

/// The prefix of the ids `T-<number>` that the office gives (0052/FR-001).
const OFFICE_TASK_ID_PREFIX: &str = "T-";

/// The id of a task: 1 to 32 ASCII letters, digits, `.`, `_`, or `-`
/// (0052/FR-001). Ids compare ignoring case in the store, so `T-1` and `t-1`
/// name the same task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskId(String);

impl TaskId {
    /// # Errors
    /// `TaskIdRule` when the text is empty, too long, or holds any other
    /// character.
    pub fn parse(text: &str) -> Result<Self, HierarchyError> {
        let fits = !text.is_empty()
            && text.len() <= TASK_ID_MAX_CHARS
            && text.chars().all(is_task_id_char);
        if fits {
            Ok(Self(text.to_owned()))
        } else {
            Err(HierarchyError::TaskIdRule {
                max: TASK_ID_MAX_CHARS,
            })
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// True for the form `T-<digits>`, in either case, that the office
    /// gives. Only the office makes a task under such an id, so the next
    /// free number is always one more than the office's own largest.
    #[must_use]
    pub fn has_office_form(&self) -> bool {
        self.0
            .split_at_checked(OFFICE_TASK_ID_PREFIX.len())
            .is_some_and(|(prefix, digits)| {
                prefix.eq_ignore_ascii_case(OFFICE_TASK_ID_PREFIX)
                    && !digits.is_empty()
                    && digits.bytes().all(|byte| byte.is_ascii_digit())
            })
    }
}

fn is_task_id_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
}

#[cfg(test)]
#[path = "task_id.tests.rs"]
mod tests;
