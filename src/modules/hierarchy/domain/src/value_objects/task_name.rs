// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::is_forbidden_in_one_line_name;

use crate::errors::HierarchyError;

/// The longest task name, in characters (0052/FR-001).
pub const TASK_NAME_MAX_CHARS: usize = 80;

const FIELD: &str = "task name";

/// The name of a task: 1 to 80 printable characters on one line, with no
/// space at either end (0052/FR-001). The text is kept as given; nothing is
/// trimmed, so the name the sender wrote is the name the office compares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskName(String);

impl TaskName {
    /// # Errors
    /// `Empty`, `TooLong`, `ForbiddenCharacter`, or `EdgeSpace`, each naming
    /// the rule the text breaks.
    pub fn parse(text: &str) -> Result<Self, HierarchyError> {
        if text.is_empty() {
            return Err(HierarchyError::Empty { field: FIELD });
        }
        if text.chars().count() > TASK_NAME_MAX_CHARS {
            return Err(HierarchyError::TooLong {
                field: FIELD,
                max: TASK_NAME_MAX_CHARS,
            });
        }
        if text.chars().any(is_forbidden_in_one_line_name) {
            return Err(HierarchyError::ForbiddenCharacter { field: FIELD });
        }
        if text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace) {
            return Err(HierarchyError::EdgeSpace { field: FIELD });
        }
        Ok(Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "task_name.tests.rs"]
mod tests;
