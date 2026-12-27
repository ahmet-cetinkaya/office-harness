// SPDX-License-Identifier: AGPL-3.0-or-later

mod agent_creator_ports;
mod answer_ports;
mod archive_ports;
mod directive_ports;
mod hold_ports;
#[cfg(test)]
pub(crate) mod kept_entry_fake;
mod kept_entry_ports;
mod person_message_ports;
mod place_change_ports;
mod rename_ports;
mod report_ports;
mod subtree_ports;
mod task_ports;
mod team_ports;

pub use agent_creator_ports::{
    AgentCreator, AgentSeed, CreatorError, CreatorErrorKind, SeedAdditions, SeedWorktree, TempSeed,
};
pub use answer_ports::{AnswerOutcomes, AnswerSessions};
pub use archive_ports::{ArchiveAgents, ArchiveJournal, ArchivePorts};
pub use directive_ports::{
    BriefingText, BriefingTexts, Delivery, DirectiveClock, DirectiveJournal, DirectiveReceipt,
    DirectiveTarget, DirectiveWriter, EntryWakeCause, HeldLine, KeptChange, PersonChange,
    Readiness, ReceiverWakes, Receiving, ScheduledOutcome, ScheduledOutcomes, SettleScope,
    StartBriefing, StartHolds, SweepEnd, TempObjectives, UnreadableBriefing, WaitCause, WakeActor,
    WakeMarks, WakeStage,
};
pub use hold_ports::{HoldClock, HoldJournal, HoldNotifier, RateLimitSource};
pub use kept_entry_ports::{
    KeptEntryStore, KeptLoad, KeptRow, KeptRowKey, KeptStoreAlerts, LostRow,
};
pub use person_message_ports::PersonMessageOutcomes;
pub use place_change_ports::{KnownProjects, PlaceChangeJournal, PlaceChangePorts, TempAgents};
pub use rename_ports::{NameCommandEnd, NameCommands, NameTyping};
pub use report_ports::{DeliveredReport, KeptDocument, PersonReport, PersonReports, ReportJournal};
pub use subtree_ports::{
    SubtreeActionError, SubtreeAgentEnder, SubtreeAgentRemover, SubtreeWorktrees, WorktreeReport,
};
pub use task_ports::{
    OpenRequest, OpenedTaskSession, Opening, RegisteredTask, TaskRegistry, TaskSessionOpener,
};
pub use team_ports::TeamClock;
