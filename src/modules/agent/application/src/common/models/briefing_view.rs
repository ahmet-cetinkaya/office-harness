// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::services::{BriefingWay, CutPart};
use kernel::Timestamp;

use super::ChangeNote;

/// Which state the Briefing section of the desktop shows (0068 FR-005).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BriefingState {
    /// No briefing reached the agent yet; it gets the current one at its next
    /// start.
    NeverBriefed,
    /// The agent got the briefing that the office would give it now.
    Briefed,
    /// The briefing changed after the agent got it.
    Changed,
    /// The agent gets no briefing; `reason` says why.
    NoBriefing,
    /// The last build failed; `reason` says why. The office tries again.
    CouldNotBeGiven,
}

/// When a changed briefing reaches the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeDelivery {
    /// A running agent gets it as a briefing update in its queue.
    NextUpdate,
    /// A stopped or asleep agent gets it at its next start.
    NextStart,
}

/// The Briefing section of one agent, for `agent.briefing.get`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefingView {
    pub state: BriefingState,
    /// The text the agent got, or for `NeverBriefed` the one it will get.
    pub text: String,
    pub way: Option<BriefingWay>,
    pub given_at: Option<Timestamp>,
    pub reason: Option<String>,
    /// The parts cut from `text` to keep it within the limit.
    pub cut_parts: Vec<CutPart>,
    /// For `Changed`: the text the office would give now, and when.
    pub current_text: Option<String>,
    pub delivery: Option<ChangeDelivery>,
    /// The last change note of the session.
    pub note: Option<ChangeNote>,
}
