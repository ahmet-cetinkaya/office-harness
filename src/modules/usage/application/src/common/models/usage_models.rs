// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::civil::Date;
use kernel::{AgentId, Timestamp};
use usage_domain::{NoReading, PlanKey};

/// The store's key of one plan row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlanId(pub i64);

/// A reason code with the fixed office text that goes with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasonRecord {
    pub code: NoReading,
    pub detail: Option<String>,
}

/// What the store writes when a session starts, in one transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStart {
    /// The office session id.
    pub session_id: String,
    pub agent_id: AgentId,
    /// The plan of a `claude` session, with or without a source; `None` for another CLI.
    pub plan: Option<PlanKey>,
    pub started_at: Timestamp,
    /// Set when the session has no source of usage readings.
    pub no_reading: Option<ReasonRecord>,
}

/// A change of one local hour of one agent on one plan. A later entry of an
/// already counted call gives a negative part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HourDelta {
    pub hour_start: Timestamp,
    pub counted_delta: i64,
    pub cache_read_delta: i64,
}

/// The hour changes of one read and the time of its last call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedCalls {
    pub session_id: String,
    pub agent_id: AgentId,
    pub plan_id: PlanId,
    pub deltas: Vec<HourDelta>,
    pub last_at: Timestamp,
    /// The read is the session's first good one.
    pub marks_reading: bool,
}

/// What the usage list needs of one agent that ran in a period.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentPeriodUsage {
    pub agent_id: AgentId,
    pub counted: u64,
    pub cache_read: u64,
    pub sessions_with_reading: u32,
    pub sessions_without_reading: u32,
    /// The latest session that overlaps the period.
    pub latest_session_id: String,
    /// A running session has no stored reason; its current state gives it.
    pub latest_session_is_open: bool,
    /// The plan of the latest session in the period that has one.
    pub latest_plan: Option<PlanKey>,
    pub latest_reason: Option<ReasonRecord>,
}

/// The tokens of one local day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayUsage {
    pub date: Date,
    pub counted: u64,
    pub cache_read: u64,
}

/// How many rows one retention run removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetentionReport {
    pub hours: usize,
    pub sessions: usize,
    pub deleted_names: usize,
    pub plans: usize,
}
