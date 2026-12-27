// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

/// Length of every rate window, in seconds (A3). The refusal text and the
/// windows both read this one value.
pub const RATE_WINDOW_SECONDS: u32 = 60;

pub const DEFAULT_DIRECTIVE_LIMIT: u32 = 10;
pub const DEFAULT_DIRECTIVE_TARGET_LIMIT: u32 = 3;
pub const DEFAULT_CREATE_LIMIT: u32 = 5;
pub const DEFAULT_LIFECYCLE_LIMIT: u32 = 10;
pub const DEFAULT_REPORT_LIMIT: u32 = 5;
pub const DEFAULT_SECRET_READ_LIMIT: u32 = 20;
/// A lead that sets up the cards of a plan for 5 members fits; a loop stops
/// (0030/A7).
pub const DEFAULT_BOARD_CHANGE_LIMIT: u32 = 20;
/// A schedule is set up once and left alone, so a loop stops sooner than on
/// the board (0035 D5).
pub const DEFAULT_SCHEDULE_CHANGE_LIMIT: u32 = 10;
/// A CEO that sets up a few teams fits; a loop stops (0074 D3).
pub const DEFAULT_STRUCTURE_CHANGE_LIMIT: u32 = 20;
/// An agent that writes down what it learned fits; a loop stops (0100/D6).
pub const DEFAULT_MEMORY_WRITE_LIMIT: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LimitKind {
    Directive,
    DirectiveTarget,
    Create,
    Lifecycle,
    Report,
    SecretRead,
    BoardChange,
    ScheduleChange,
    StructureChange,
    MemoryWrite,
}

impl LimitKind {
    /// The name a refusal shows to the agent.
    #[must_use]
    pub const fn human_name(self) -> &'static str {
        match self {
            Self::Directive => "directives sent by one agent",
            Self::DirectiveTarget => "directives sent to one target agent",
            Self::Create => "agents created by one agent",
            Self::Lifecycle => "starts, stops, new tasks, sleeps, and wakes by one agent",
            Self::Report => "reports sent by one agent",
            Self::SecretRead => "reads of secrets by one agent",
            Self::BoardChange => "board changes by one agent",
            Self::ScheduleChange => "schedule changes by one agent",
            Self::StructureChange => "structure changes by one agent",
            Self::MemoryWrite => "memory writes by one agent",
        }
    }
}

/// The allowed count of each kind per rolling window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimits {
    pub directive: u32,
    pub directive_target: u32,
    pub create: u32,
    pub lifecycle: u32,
    pub report: u32,
    pub secret_read: u32,
    pub board_change: u32,
    pub schedule_change: u32,
    pub structure_change: u32,
    pub memory_write: u32,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            directive: DEFAULT_DIRECTIVE_LIMIT,
            directive_target: DEFAULT_DIRECTIVE_TARGET_LIMIT,
            create: DEFAULT_CREATE_LIMIT,
            lifecycle: DEFAULT_LIFECYCLE_LIMIT,
            report: DEFAULT_REPORT_LIMIT,
            secret_read: DEFAULT_SECRET_READ_LIMIT,
            board_change: DEFAULT_BOARD_CHANGE_LIMIT,
            schedule_change: DEFAULT_SCHEDULE_CHANGE_LIMIT,
            structure_change: DEFAULT_STRUCTURE_CHANGE_LIMIT,
            memory_write: DEFAULT_MEMORY_WRITE_LIMIT,
        }
    }
}

impl RateLimits {
    #[must_use]
    pub const fn allowed(&self, kind: LimitKind) -> u32 {
        match kind {
            LimitKind::Directive => self.directive,
            LimitKind::DirectiveTarget => self.directive_target,
            LimitKind::Create => self.create,
            LimitKind::Lifecycle => self.lifecycle,
            LimitKind::Report => self.report,
            LimitKind::SecretRead => self.secret_read,
            LimitKind::BoardChange => self.board_change,
            LimitKind::ScheduleChange => self.schedule_change,
            LimitKind::StructureChange => self.structure_change,
            LimitKind::MemoryWrite => self.memory_write,
        }
    }
}

/// The reason a rate limit refuses an agent-made action (FR-007).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitRefusal {
    pub kind: LimitKind,
    pub allowed: u32,
}

impl fmt::Display for LimitRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the limit \"{}\" allows {} per {RATE_WINDOW_SECONDS} seconds",
            self.kind.human_name(),
            self.allowed
        )
    }
}

#[cfg(test)]
#[path = "rate_limits.tests.rs"]
mod tests;
