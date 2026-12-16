// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// Whether an agent can be the parent of a scheduled new temp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentStanding {
    Missing,
    /// The agent is archived (0044/FR-002).
    Archived,
    NotTeamLead,
    TeamLead,
}

/// The agent that a scheduled new temp goes under. The agent module is not a
/// dependency of this one, so the host answers.
pub trait ParentCheck: Send + Sync {
    fn standing(&self, agent_id: AgentId) -> ParentStanding;
}
