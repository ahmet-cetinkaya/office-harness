// SPDX-License-Identifier: AGPL-3.0-or-later

//! Stand-ins for the ports that the query tests give the handlers.

use std::collections::HashMap;
use std::sync::Arc;

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use usage_domain::{NoReading, PlanKey};

use crate::common::errors::UsageApplicationError;
use crate::common::interfaces::{
    AgentNames, ContextReading, ReadingState, SessionUsage, UsageListener, UsageReadings,
    UsageStore,
};
use crate::common::models::{
    AgentPeriodUsage, AppliedCalls, DayUsage, HourDelta, PlanId, ReasonRecord, RetentionReport,
    SessionStart,
};

type Stored<T> = Result<T, UsageApplicationError>;

#[derive(Default)]
pub(super) struct FakeStore {
    pub(super) period: Vec<AgentPeriodUsage>,
    pub(super) deleted: Vec<(AgentId, String)>,
    pub(super) days: Vec<DayUsage>,
    pub(super) reasons: HashMap<String, ReasonRecord>,
}

impl UsageStore for FakeStore {
    fn period_usage(&self, _: Timestamp) -> Stored<Vec<AgentPeriodUsage>> {
        Ok(self.period.clone())
    }

    fn deleted_agent_names(&self) -> Stored<Vec<(AgentId, String)>> {
        Ok(self.deleted.clone())
    }

    fn days_of_agent(&self, _: AgentId, _: Timestamp, _: &TimeZone) -> Stored<Vec<DayUsage>> {
        Ok(self.days.clone())
    }

    fn session_reason(&self, session_id: &str) -> Stored<Option<ReasonRecord>> {
        Ok(self.reasons.get(session_id).cloned())
    }

    fn get_or_create_plan(&self, _: &PlanKey) -> Stored<PlanId> {
        Ok(PlanId(1))
    }

    fn start_session(&self, _: &SessionStart) -> Stored<Option<PlanId>> {
        Ok(None)
    }

    fn set_had_reading(&self, _: &str) -> Stored<()> {
        Ok(())
    }

    fn update_last_at(&self, _: &str, _: Timestamp) -> Stored<()> {
        Ok(())
    }

    fn end_session(&self, _: &str, _: Timestamp, _: Option<&ReasonRecord>) -> Stored<()> {
        Ok(())
    }

    fn add_hour_delta(&self, _: AgentId, _: PlanId, _: &HourDelta) -> Stored<()> {
        Ok(())
    }

    fn apply_calls(&self, _: &AppliedCalls) -> Stored<()> {
        Ok(())
    }

    fn record_deleted_agent(&self, _: AgentId, _: &str, _: Timestamp) -> Stored<()> {
        Ok(())
    }

    fn run_retention(&self, _: Timestamp) -> Stored<RetentionReport> {
        Ok(RetentionReport::default())
    }

    fn close_open_sessions(&self) -> Stored<usize> {
        Ok(0)
    }

    fn agent_plans(&self) -> Stored<Vec<(AgentId, PlanKey)>> {
        Ok(Vec::new())
    }
}

#[derive(Default)]
pub(super) struct FakeNames(pub(super) HashMap<AgentId, String>);

impl AgentNames for FakeNames {
    fn name_of(&self, agent_id: AgentId) -> Option<String> {
        self.0.get(&agent_id).cloned()
    }
}

#[derive(Default)]
pub(super) struct FakeReadings(pub(super) HashMap<AgentId, SessionUsage>);

impl UsageReadings for FakeReadings {
    fn session_usage(&self, agent_id: AgentId) -> Option<SessionUsage> {
        self.0.get(&agent_id).cloned()
    }

    fn counted_since(&self, _: AgentId, _: Timestamp) -> Result<u64, NoReading> {
        Ok(0)
    }

    fn session_plans(&self) -> Vec<(AgentId, PlanKey)> {
        Vec::new()
    }

    fn agent_plans(&self) -> Vec<(AgentId, PlanKey)> {
        Vec::new()
    }

    fn subscribe(&self, _: Arc<dyn UsageListener>) {}
}

pub(super) fn agent(number: u128) -> AgentId {
    AgentId::from_u128(number)
}

pub(super) fn running_session(agent_id: AgentId, state: ReadingState) -> SessionUsage {
    SessionUsage {
        agent_id,
        session_id: format!("session-{agent_id}"),
        plan: None,
        started_at: Timestamp::from_unix_millis(1_000),
        counted: 0,
        cache_read: 0,
        state,
        read_at: None,
        context: ContextReading::None {
            reason: NoReading::NotYet,
        },
        context_reason: None,
    }
}
