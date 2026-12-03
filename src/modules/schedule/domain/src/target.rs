// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// The own worktree choice of a new temp when the person gives none.
pub const DEFAULT_OWN_WORKTREE: bool = true;

/// What a run of a new-temp schedule makes: a member temp of the parent's
/// team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TempTemplate {
    /// A team lead.
    pub parent: AgentId,
    pub cli_command: String,
    pub working_folder: String,
    pub own_worktree: bool,
}

/// Who gets the directive: an agent that exists, or a new temp that each run
/// makes. A schedule saved before new temps is an agent schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Agent(AgentId),
    NewTemp(TempTemplate),
}

/// A temp that a run made, as the history and the schedule name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastTemp {
    pub id: AgentId,
    pub name: String,
}
