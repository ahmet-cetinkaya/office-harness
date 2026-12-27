// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::services::{Briefing, BriefingPart, BriefingWay, CutPart, Holding};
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
    /// `Briefing::compared_text` of the given briefing; `None` for a row kept
    /// before the office knew it.
    pub compared_text: Option<String>,
    pub given_at: Timestamp,
    pub way: BriefingWay,
    pub source: BriefingSource,
    /// Why a later way than the first of the kind was taken, or why none.
    pub reason: Option<String>,
    pub cut_parts: Vec<CutPart>,
    /// The parts of `text`; empty for a row kept before the office knew them.
    pub parts: Vec<BriefingPart>,
    /// The last change note of the session, since its last whole briefing.
    pub note: Option<ChangeNote>,
    /// The session also holds a text of the office that was typed or passed
    /// as its prompt, which new start instructions would contradict.
    pub has_typed_text: bool,
}

/// A change note that reached an agent (0106/FR-001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeNote {
    pub text: String,
    pub noted_at: Timestamp,
}

/// What the session that a briefing goes to already holds (0106/FR-001).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SessionHolds {
    /// Nothing that the office told it.
    #[default]
    Nothing,
    /// The given briefing.
    Given,
    /// A briefing that the office does not know.
    Other,
}

impl SessionHolds {
    /// What a change note is compared with, given the row of the agent.
    #[must_use]
    pub fn holding(self, given: Option<&GivenBriefing>) -> Holding<'_> {
        match (self, given) {
            (Self::Given, Some(given)) if given.way != BriefingWay::None => Holding::Given {
                text: &given.text,
                parts: &given.parts,
            },
            (Self::Nothing | Self::Given, _) => Holding::Nothing,
            (Self::Other, _) => Holding::Other,
        }
    }
}

impl GivenBriefing {
    /// Whether a running agent needs no update to a briefing with this text
    /// and this compared text: they say the same, apart from pinned titles
    /// (0100/FR-009).
    #[must_use]
    pub fn needs_no_update_to(&self, text: &str, compared_text: &str) -> bool {
        self.compared_text
            .as_deref()
            .map_or(self.text == text, |given| given == compared_text)
    }

    /// The row after a change note: it holds what holds now, and keeps the
    /// way and the time of the last whole text (0068/FR-005).
    #[must_use]
    pub fn noted(self, current: Briefing, note: ChangeNote) -> Self {
        Self {
            text: current.text,
            compared_text: Some(current.compared_text),
            cut_parts: current.cut_parts,
            parts: current.parts,
            note: Some(note),
            has_typed_text: true,
            ..self
        }
    }

    /// When the session of the agent last got something of this row.
    #[must_use]
    pub fn last_told_at(&self) -> Timestamp {
        self.note
            .as_ref()
            .map_or(self.given_at, |note| note.noted_at.max(self.given_at))
    }
}
