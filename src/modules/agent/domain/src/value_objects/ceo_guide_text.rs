// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::errors::AgentError;

use super::text_rules::typed_text;

/// The most characters a custom CEO guide holds, counted as Unicode scalar
/// values after CRLF became LF (0073/FR-005).
pub const CEO_GUIDE_MAX_CHARS: usize = 4000;

/// The text that the person saved as the CEO guide of the office. It goes
/// into the briefing of every CEO, so a control character other than a line
/// break could act on a terminal, and a blank guide would tell a CEO nothing:
/// the person resets to the default instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CeoGuideText(String);

impl CeoGuideText {
    /// Reads a typed guide. CRLF becomes LF.
    ///
    /// # Errors
    /// `GuideControlCharacter` for a lone CR, any other C0, DEL, or C1
    /// character, `GuideTooLong` past `CEO_GUIDE_MAX_CHARS` characters, and
    /// `GuideBlank` for a text that is blank after trimming.
    pub fn parse(text: &str) -> Result<Self, AgentError> {
        let text = typed_text(text).ok_or(AgentError::GuideControlCharacter)?;
        if text.chars().count() > CEO_GUIDE_MAX_CHARS {
            return Err(AgentError::GuideTooLong);
        }
        if text.trim().is_empty() {
            return Err(AgentError::GuideBlank);
        }
        Ok(Self(text))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "ceo_guide_text.tests.rs"]
mod tests;
