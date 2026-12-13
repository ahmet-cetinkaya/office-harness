// SPDX-License-Identifier: AGPL-3.0-or-later

mod agent_creator_ports;
mod directive_ports;
mod hold_ports;
mod place_change_ports;
mod report_ports;
mod subtree_ports;
mod task_ports;
mod team_ports;

pub use agent_creator_ports::{
    AgentCreator, AgentSeed, CreatorError, CreatorErrorKind, SeedAdditions, SeedWorktree, TempSeed,
};
pub use directive_ports::{
    CompactionGate, CompactionOutcome, CompactionOutcomes, Delivery, DirectiveClock,
    DirectiveJournal, DirectiveReceipt, DirectiveTarget, DirectiveWriter, GateAnswer, Readiness,
    ScheduledOutcome, ScheduledOutcomes,
};
pub use hold_ports::{HoldClock, HoldJournal, HoldNotifier, RateLimitSource};
pub use place_change_ports::{KnownProjects, PlaceChangeJournal, PlaceChangePorts, TempAgents};
pub use report_ports::{PersonReports, ReportJournal};
pub use subtree_ports::{
    SubtreeActionError, SubtreeAgentEnder, SubtreeAgentRemover, SubtreeWorktrees, WorktreeReport,
};
pub use task_ports::{
    OpenRequest, OpenedTaskSession, Opening, RegisteredTask, TaskRegistry, TaskSessionOpener,
};
pub use team_ports::TeamClock;
