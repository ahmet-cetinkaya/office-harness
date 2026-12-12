// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::errors::HierarchyError;

/// The longest task id, in characters (0052/FR-001).
pub const TASK_ID_MAX_CHARS: usize = 32;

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
}

fn is_task_id_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
}

#[cfg(test)]
#[path = "task_id.tests.rs"]
mod tests;
