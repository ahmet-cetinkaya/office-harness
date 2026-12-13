// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::{AgentId, Timestamp};
use usage_domain::{NoReading, PlanKey};

/// One field of the status line data: absent, present, or present in a form
/// the office does not know, so one bad field never hides another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field<T> {
    Absent,
    Value(T),
    UnknownForm,
}

/// The parsed status line data of one session. 0054 reads `context_share`;
/// a later change adds its plan window fields here and to `read_status_line`,
/// and to nothing else.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusLineData {
    /// The CLI's session id, only when it is a lowercase UUID.
    pub cli_session_id: Option<String>,
    /// The share of the context window in use, 0 to 100.
    pub context_share: Field<f64>,
}

/// The reading state of one running session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingState {
    /// The session has a source and its last read was good.
    Counting,
    /// The last good numbers stay; the reason says why newer ones are missing.
    Stale { reason: NoReading },
    /// The session has no source of usage readings.
    NoSource { reason: NoReading },
}

/// The context share of a session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContextReading {
    /// The last good share and the time it arrived.
    Share {
        percent: f64,
        at: Timestamp,
    },
    None {
        reason: NoReading,
    },
}

/// What the office knows of one running session. The office session id is
/// text, because this module does not know the agent module's id type.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionUsage {
    pub agent_id: AgentId,
    pub session_id: String,
    pub plan: Option<PlanKey>,
    pub started_at: Timestamp,
    pub counted: u64,
    pub cache_read: u64,
    pub state: ReadingState,
    /// The time of the last good read.
    pub read_at: Option<Timestamp>,
    pub context: ContextReading,
    /// Set when the newest status line answer had a form the office does not
    /// know, so `context` still shows the last good share.
    pub context_reason: Option<NoReading>,
}

/// One counted model call, or the change of an already counted call by its
/// later entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CountedCall {
    pub at: Timestamp,
    pub counted_delta: i64,
    pub cache_read_delta: i64,
}

/// A change that was stored, in the order the usage worker made it.
#[derive(Debug, Clone, PartialEq)]
pub enum UsageChange {
    Calls {
        agent_id: AgentId,
        session_id: String,
        calls: Vec<CountedCall>,
    },
    State {
        agent_id: AgentId,
        session_id: String,
        state: ReadingState,
    },
    StatusLine {
        agent_id: AgentId,
        session_id: String,
        plan: Option<PlanKey>,
        data: StatusLineData,
        received_at: Timestamp,
    },
    SessionEnded {
        agent_id: AgentId,
        session_id: String,
    },
}

pub trait UsageListener: Send + Sync {
    /// Called on the usage worker thread, in order, after the change is stored.
    /// Must not block: a listener queues its own work.
    fn usage_changed(&self, change: &UsageChange);
}

/// The one way into usage data for the plan readings and the breaker.
pub trait UsageReadings: Send + Sync {
    /// The current session of the agent, or `None` when it has no running session.
    fn session_usage(&self, agent_id: AgentId) -> Option<SessionUsage>;

    /// The counted tokens of the agent timed in `[since, now]`, over all its
    /// sessions since the server started, from the in-memory calls of the last
    /// 2 hours. `Ok(0)` when it ran no session in that time.
    ///
    /// # Errors
    /// The reason, only while its current session runs and is not `Counting`.
    fn counted_since(&self, agent_id: AgentId, since: Timestamp) -> Result<u64, NoReading>;

    /// The plan of each running `claude` session, with or without a source.
    fn session_plans(&self) -> Vec<(AgentId, PlanKey)>;

    /// The plan of the last `claude` session of each existing agent.
    fn agent_plans(&self) -> Vec<(AgentId, PlanKey)>;

    /// Adds a listener; listeners are added at bootstrap only.
    fn subscribe(&self, listener: Arc<dyn UsageListener>);
}
