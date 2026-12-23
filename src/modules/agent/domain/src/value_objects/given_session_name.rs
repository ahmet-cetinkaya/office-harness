// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{OneLineNameFault, check_one_line_name};

use crate::errors::AgentError;

/// The longest name that a rename gives a session, in characters; the same as
/// for a task name (0102/FR-001).
pub const GIVEN_SESSION_NAME_MAX_CHARS: usize = 80;

const FIELD: &str = "session name";

/// The name that a person or an agent gives a session with a rename
/// (0102/FR-001). `SessionName` is the one that the office forms itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenSessionName(String);

impl GivenSessionName {
    /// # Errors
    /// The rule that the text breaks; the error does not hold the text.
    pub fn parse(text: &str) -> Result<Self, AgentError> {
        check_one_line_name(text, GIVEN_SESSION_NAME_MAX_CHARS).map_err(|fault| match fault {
            OneLineNameFault::Empty => AgentError::Empty { field: FIELD },
            OneLineNameFault::TooLong => AgentError::TooLong {
                field: FIELD,
                max: GIVEN_SESSION_NAME_MAX_CHARS,
            },
            OneLineNameFault::ForbiddenCharacter => AgentError::ForbiddenCharacter { field: FIELD },
            OneLineNameFault::EdgeSpace => AgentError::EdgeSpace { field: FIELD },
        })?;
        Ok(Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "given_session_name.tests.rs"]
mod tests;
