// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::services::{BriefingWay, CutPart};
use kernel::{AgentId, Timestamp};

/// What gave the agent its briefing (0068 D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BriefingSource {
    SessionStart,
    BriefingUpdate,
}

impl BriefingSource {
    /// The word that the given-briefing table keeps.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SessionStart => "session_start",
            Self::BriefingUpdate => "briefing_update",
        }
    }

    /// The source that a stored word names, or `None` for an unknown word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [Self::SessionStart, Self::BriefingUpdate]
            .into_iter()
            .find(|source| source.as_str() == word)
    }
}

/// The briefing that reached an agent last, and how (0068 D7). For the way
/// `None` the text is empty and `reason` says why no briefing was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenBriefing {
    pub agent_id: AgentId,
    pub text: String,
    pub given_at: Timestamp,
    pub way: BriefingWay,
    pub source: BriefingSource,
    /// Why a later way than the first of the kind was taken, or why none.
    pub reason: Option<String>,
    pub cut_parts: Vec<CutPart>,
}
