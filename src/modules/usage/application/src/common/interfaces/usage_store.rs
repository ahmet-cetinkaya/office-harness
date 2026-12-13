// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use usage_domain::PlanKey;

use crate::common::errors::UsageApplicationError;
use crate::common::models::{
    AgentPeriodUsage, AppliedCalls, DayUsage, HourDelta, PlanId, ReasonRecord, RetentionReport,
    SessionStart,
};

type Stored<T> = Result<T, UsageApplicationError>;

/// The kept usage history: plans, sessions, and hours of counted tokens.
pub trait UsageStore: Send + Sync {
    /// The row of the plan, made when it is new.
    ///
    /// # Errors
    /// `Storage`.
    fn get_or_create_plan(&self, key: &PlanKey) -> Stored<PlanId>;

    /// In one transaction: the plan row when the session has a plan and it is
    /// new, the session row, and the agent's plan row. Returns the plan id.
    ///
    /// # Errors
    /// `Storage`, also for a session id that already exists.
    fn start_session(&self, start: &SessionStart) -> Stored<Option<PlanId>>;

    /// Marks the first good read of a session.
    ///
    /// # Errors
    /// `Storage`.
    fn set_had_reading(&self, session_id: &str) -> Stored<()>;

    /// # Errors
    /// `Storage`.
    fn update_last_at(&self, session_id: &str, last_at: Timestamp) -> Stored<()>;

    /// Ends the session. `reason` is stored for a session that had a source
    /// and no reading.
    ///
    /// # Errors
    /// `Storage`.
    fn end_session(
        &self,
        session_id: &str,
        ended_at: Timestamp,
        reason: Option<&ReasonRecord>,
    ) -> Stored<()>;

    /// Adds `delta` to the hour of the agent on the plan; the hour row is
    /// made when it is new.
    ///
    /// # Errors
    /// `Storage`.
    fn add_hour_delta(&self, agent_id: AgentId, plan_id: PlanId, delta: &HourDelta) -> Stored<()>;

    /// All hour changes of one read and the session's `last_at`, in one transaction.
    ///
    /// # Errors
    /// `Storage`.
    fn apply_calls(&self, applied: &AppliedCalls) -> Stored<()>;

    /// The agents with a session that overlaps the period that starts at
    /// `period_start`, oldest session first, with their sums.
    ///
    /// # Errors
    /// `Storage`.
    fn period_usage(&self, period_start: Timestamp) -> Stored<Vec<AgentPeriodUsage>>;

    /// The reason that is stored for the session, if any, with its fixed text.
    ///
    /// # Errors
    /// `Storage`.
    fn session_reason(&self, session_id: &str) -> Stored<Option<ReasonRecord>>;

    /// The last 30 local days of the agent that have use, newest first.
    ///
    /// # Errors
    /// `Storage`.
    fn days_of_agent(
        &self,
        agent_id: AgentId,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Stored<Vec<DayUsage>>;

    /// Keeps the agent's last name and removes its plan row, in one transaction.
    ///
    /// # Errors
    /// `Storage`.
    fn record_deleted_agent(
        &self,
        agent_id: AgentId,
        last_name: &str,
        deleted_at: Timestamp,
    ) -> Stored<()>;

    /// # Errors
    /// `Storage`.
    fn deleted_agent_names(&self) -> Stored<Vec<(AgentId, String)>>;

    /// Removes what is 30 days old and the names and plans nothing uses.
    ///
    /// # Errors
    /// `Storage`.
    fn run_retention(&self, now: Timestamp) -> Stored<RetentionReport>;

    /// At server start: open sessions end at their last time. Returns how many.
    ///
    /// # Errors
    /// `Storage`.
    fn close_open_sessions(&self) -> Stored<usize>;

    /// The plan of the last `claude` session of each existing agent.
    ///
    /// # Errors
    /// `Storage`.
    fn agent_plans(&self) -> Stored<Vec<(AgentId, PlanKey)>>;
}
