// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::errors::AgentError;

use super::text_rules::typed_text;

/// The most characters a persona holds, counted as Unicode scalar values
/// after CRLF became LF.
pub const PERSONA_MAX_CHARS: usize = 2000;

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
        let text = typed_text(text).ok_or(AgentError::PersonaControlCharacter)?;
        if text.chars().count() > PERSONA_MAX_CHARS {
            return Err(AgentError::PersonaTooLong);
        }
        if text.trim().is_empty() {
            return Ok(None);
        }
        Ok(Some(Self(text)))
    }

    /// Reads a stored persona. It has no length limit, because a secret value
    /// that was replaced in a stored text can make it longer than a person may
    /// type (0096/FR-002). `None` for a blank text or a control character.
    #[must_use]
    pub fn stored(text: &str) -> Option<Self> {
        typed_text(text)
            .filter(|text| !text.trim().is_empty())
            .map(Self)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "persona.tests.rs"]
mod tests;
