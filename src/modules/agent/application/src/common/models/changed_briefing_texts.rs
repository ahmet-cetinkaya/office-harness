// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// The stored briefing texts that a change of a secret rewrote (0096/FR-002).
/// It names the agents and never a text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangedBriefingTexts {
    pub has_guide: bool,
    pub personas: Vec<AgentId>,
    pub system_prompts: Vec<AgentId>,
    /// The agents with a session whose name changed (0102/FR-008).
    pub session_names: Vec<AgentId>,
}

impl ChangedBriefingTexts {
    /// How many texts changed; one agent can have two.
    #[must_use]
    pub fn count(&self) -> usize {
        usize::from(self.has_guide)
            + self.personas.len()
            + self.system_prompts.len()
            + self.session_names.len()
    }
}
