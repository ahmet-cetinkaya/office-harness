// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::errors::AgentError;

/// The most characters a persona holds, counted as Unicode scalar values
/// after CRLF became LF.
pub const PERSONA_MAX_CHARS: usize = 2000;

const LINE_FEED: char = '\n';

/// What the person wrote about how an agent works (0068 D6). It goes into the
/// agent's briefing, so a control character other than a line break could
/// act on the agent's terminal. It is not a definition field: a change takes
/// no status lock and no definition version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Persona(String);

impl Persona {
    /// Reads a typed persona. CRLF becomes LF, and a text that is blank after
    /// trimming is no persona.
    ///
    /// # Errors
    /// `PersonaControlCharacter` for a lone CR, any other C0, DEL, or C1
    /// character, and `PersonaTooLong` past `PERSONA_MAX_CHARS` characters.
    pub fn parse(text: &str) -> Result<Option<Self>, AgentError> {
        let text = text.replace("\r\n", "\n");
        if text
            .chars()
            .any(|character| character.is_control() && character != LINE_FEED)
        {
            return Err(AgentError::PersonaControlCharacter);
        }
        if text.chars().count() > PERSONA_MAX_CHARS {
            return Err(AgentError::PersonaTooLong);
        }
        if text.trim().is_empty() {
            return Ok(None);
        }
        Ok(Some(Self(text)))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "persona.tests.rs"]
mod tests;
