// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::errors::AgentError;

use super::text_rules::typed_text;

/// The most characters a system prompt holds, counted as Unicode scalar values
/// after CRLF became LF.
pub const SYSTEM_PROMPT_MAX_CHARS: usize = 4000;

const LINE_FEED: char = '\n';

/// The custom text that the person gave one agent in Expert mode (0079 D3).
/// It comes first in the agent's briefing, so a control character other than a
/// line break could act on the agent's terminal. It is not a definition
/// field: a change takes no status lock and no definition version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemPrompt(String);

impl SystemPrompt {
    /// Reads a typed system prompt. CRLF becomes LF. Unlike a persona, a blank
    /// text is refused: clearing the custom text is a restore of the default.
    ///
    /// # Errors
    /// `SystemPromptControlCharacter` for a lone CR, any other C0, DEL, or C1
    /// character, `SystemPromptTooLong` past `SYSTEM_PROMPT_MAX_CHARS`
    /// characters, and `SystemPromptBlank` for a text that is blank after
    /// trimming.
    pub fn parse(text: &str) -> Result<Self, AgentError> {
        let text = text.replace("\r\n", "\n");
        if text
            .chars()
            .any(|character| character.is_control() && character != LINE_FEED)
        {
            return Err(AgentError::SystemPromptControlCharacter);
        }
        if text.chars().count() > SYSTEM_PROMPT_MAX_CHARS {
            return Err(AgentError::SystemPromptTooLong);
        }
        if text.trim().is_empty() {
            return Err(AgentError::SystemPromptBlank);
        }
        Ok(Self(text))
    }

    /// Reads a stored system prompt. It has no length limit, because a secret
    /// value that was replaced in a stored text can make it longer than a
    /// person may type (0096/FR-002). `None` for a blank text or a control
    /// character.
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
#[path = "system_prompt.tests.rs"]
mod tests;
