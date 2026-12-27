// SPDX-License-Identifier: AGPL-3.0-or-later

//! In-memory fakes of the ports, for the use case tests.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::civil::time;
use jiff::tz::TimeZone;
use kernel::{AgentId, ScheduleId, Timestamp};
use schedule_domain::{
    Actor, ChangeKind, LastTemp, Repeat, ReviewedScope, Schedule, ScheduleCap, ScheduleChange,
    Target, ZoneSource,
};

use crate::common::errors::ConflictReason;
use crate::common::errors::ScheduleApplicationError;
use crate::common::interfaces::{
    AgentCapSource, CommandCheck, ParentCheck, ParentStanding, ReachView, ReviewedMemories,
    SaveLimits, ScheduleCapSource, ScheduleClock, ScheduleReach, ScheduleStore, TargetCheck,
};
use crate::common::models::{HISTORY_LIMIT, NewRun, RunId, RunOutcome, RunResult, ScheduleRun};
use crate::services::{ScheduleService, ScheduleServicePorts};

#[derive(Default)]
struct Rows {
    schedules: Vec<Schedule>,
    runs: Vec<ScheduleRun>,
    changes: Vec<ScheduleChange>,
    last_run_id: i64,
}

#[derive(Default)]
pub struct MemoryStore(Mutex<Rows>);

impl MemoryStore {
    fn rows(&self) -> MutexGuard<'_, Rows> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ScheduleStore for MemoryStore {
    fn list(&self) -> Result<Vec<Schedule>, ScheduleApplicationError> {
        Ok(self.rows().schedules.clone())
    }

    fn get(&self, id: ScheduleId) -> Result<Option<Schedule>, ScheduleApplicationError> {
        Ok(self
            .rows()
            .schedules
            .iter()
            .find(|row| row.id == id)
            .cloned())
    }

    fn save(&self, schedule: &Schedule, cap: ScheduleCap) -> Result<(), ScheduleApplicationError> {
        let mut rows = self.rows();
        let key = schedule.name.to_lowercase();
        if rows
            .schedules
            .iter()
            .any(|row| row.id != schedule.id && row.name.to_lowercase() == key)
        {
            return Err(ScheduleApplicationError::NameTaken {
                name: schedule.name.clone(),
            });
        }
        if let Some(row) = rows.schedules.iter_mut().find(|row| row.id == schedule.id) {
            let kept = (row.maker.clone(), row.last_changer.clone(), row.version);
            *row = schedule.clone();
            (row.maker, row.last_changer, row.version) = kept;
        } else {
            if rows.schedules.len() >= cap.get() as usize {
                return Err(ScheduleApplicationError::CapReached { cap: cap.get() });
            }
            rows.schedules.push(schedule.clone());
        }
        Ok(())
    }

    fn save_change(
        &self,
        schedule: &Schedule,
        change: &ScheduleChange,
        limits: SaveLimits,
    ) -> Result<(), ScheduleApplicationError> {
        let mut rows = self.rows();
        let key = schedule.name.to_lowercase();
        if rows
            .schedules
            .iter()
            .any(|row| row.id != schedule.id && row.name.to_lowercase() == key)
        {
            return Err(ScheduleApplicationError::NameTaken {
                name: schedule.name.clone(),
            });
        }
        if change.kind == ChangeKind::Made {
            let cap = limits.cap.get();
            if rows.schedules.len() >= cap as usize {
                return Err(ScheduleApplicationError::CapReached { cap });
            }
            let made = |row: &&Schedule| {
                schedule.maker.agent_id().is_some() && row.maker == schedule.maker
            };
            if rows.schedules.iter().filter(made).count() >= limits.per_agent_cap as usize {
                return Err(ScheduleApplicationError::PerAgentCapReached {
                    cap: limits.per_agent_cap,
                });
            }
            rows.schedules.push(schedule.clone());
        } else {
            let Some(row) = rows.schedules.iter_mut().find(|row| row.id == schedule.id) else {
                return Err(ScheduleApplicationError::Conflict(ConflictReason::Deleted));
            };
            if row.version + 1 != schedule.version {
                return Err(ScheduleApplicationError::Conflict(ConflictReason::Changed));
            }
            *row = schedule.clone();
        }
        rows.changes.push(change.clone());
        Ok(())
    }

    fn changes(&self, id: ScheduleId) -> Result<Vec<ScheduleChange>, ScheduleApplicationError> {
        let mut changes: Vec<ScheduleChange> = self
            .rows()
            .changes
            .iter()
            .filter(|change| change.schedule_id == id)
            .cloned()
            .collect();
        changes.reverse();
        Ok(changes)
    }

    fn delete(
        &self,
        id: ScheduleId,
        expected_version: Option<u32>,
    ) -> Result<bool, ScheduleApplicationError> {
        let mut rows = self.rows();
        let Some(row) = rows.schedules.iter().find(|row| row.id == id) else {
            return Ok(false);
        };
        if expected_version.is_some_and(|version| version != row.version) {
            return Err(ScheduleApplicationError::Conflict(ConflictReason::Changed));
        }
        rows.schedules.retain(|row| row.id != id);
        rows.runs.retain(|run| run.schedule_id != id);
        rows.changes.retain(|change| change.schedule_id != id);
        Ok(true)
    }

    fn record_run(&self, run: &NewRun) -> Result<RunId, ScheduleApplicationError> {
        let mut rows = self.rows();
        rows.last_run_id += 1;
        let id = RunId(rows.last_run_id);
        rows.runs.push(ScheduleRun {
            id,
            schedule_id: run.schedule_id,
            due: run.due,
            started: run.started,
            via: run.via,
            outcome: run.outcome.clone(),
            temp: None,
        });
        Ok(id)
    }

    fn get_run(&self, id: RunId) -> Result<Option<ScheduleRun>, ScheduleApplicationError> {
        Ok(self.rows().runs.iter().find(|run| run.id == id).cloned())
    }

    fn settle_run(
        &self,
        id: RunId,
        outcome: &RunOutcome,
    ) -> Result<bool, ScheduleApplicationError> {
        let mut rows = self.rows();
        let Some(run) = rows.runs.iter_mut().find(|run| run.id == id) else {
            return Ok(false);
        };
        let current = run.outcome.as_ref().map(|current| current.result);
        if !outcome.result.can_follow(current) {
            return Ok(false);
        }
        run.outcome = Some(outcome.clone());
        Ok(true)
    }

    fn record_run_temp(
        &self,
        id: RunId,
        temp: &LastTemp,
    ) -> Result<bool, ScheduleApplicationError> {
        let mut rows = self.rows();
        let Some(run) = rows.runs.iter_mut().find(|run| run.id == id) else {
            return Ok(false);
        };
        run.temp = Some(temp.clone());
        Ok(true)
    }

    fn history(&self, id: ScheduleId) -> Result<Vec<ScheduleRun>, ScheduleApplicationError> {
        let mut runs: Vec<ScheduleRun> = self
            .rows()
            .runs
            .iter()
            .filter(|run| run.schedule_id == id)
            .cloned()
            .collect();
        runs.reverse();
        runs.truncate(HISTORY_LIMIT);
        Ok(runs)
    }

    fn fail_open_runs(
        &self,
        reason: &str,
        keep: &[RunId],
    ) -> Result<usize, ScheduleApplicationError> {
        let mut rows = self.rows();
        let mut count = 0;
        let is_unsettled = |run: &ScheduleRun| {
            run.outcome
                .as_ref()
                .is_none_or(|outcome| outcome.result == RunResult::Waiting)
        };
        for run in rows
            .runs
            .iter_mut()
            .filter(|run| is_unsettled(run) && !keep.contains(&run.id))
        {
            run.outcome = Some(RunOutcome {
                result: RunResult::Failed,
                reason: Some(reason.to_owned()),
                queue_entry: None,
            });
            count += 1;
        }
        Ok(count)
    }

    fn waiting_run_ids(&self) -> Result<Vec<RunId>, ScheduleApplicationError> {
        Ok(self
            .rows()
            .runs
            .iter()
            .filter(|run| {
                run.outcome
                    .as_ref()
                    .is_some_and(|outcome| outcome.result == RunResult::Waiting)
            })
            .map(|run| run.id)
            .collect())
    }
}

/// A clock that tests move.
pub struct SetClock(pub Mutex<i64>);

impl SetClock {
    pub fn set(&self, millis: i64) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = millis;
    }
}

impl ScheduleClock for SetClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(*self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

pub struct FixedCap(pub u32);

pub struct FixedAgentCap(pub u32);

impl AgentCapSource for FixedAgentCap {
    fn per_agent_cap(&self) -> u32 {
        self.0
    }
}

/// One agent reaches the schedules whose target, or new-temp parent, is in the
/// set, and whose maker is the person or that agent; every other agent reaches
/// nothing.
pub struct ReachSet {
    pub agent: AgentId,
    pub destinations: HashSet<AgentId>,
}

impl ScheduleReach for ReachSet {
    fn view(&self) -> Box<dyn ReachView + '_> {
        Box::new(self)
    }
}

impl ReachView for &ReachSet {
    fn reaches(&self, agent: AgentId, target: &Target, maker: &Actor) -> bool {
        let destination = match target {
            Target::Agent(id) => *id,
            Target::NewTemp(template) => template.parent,
        };
        let maker_in_reach = maker.agent_id().is_none_or(|id| id == agent);
        agent == self.agent && maker_in_reach && self.destinations.contains(&destination)
    }
}

impl ScheduleCapSource for FixedCap {
    fn cap(&self) -> ScheduleCap {
        ScheduleCap::new(i64::from(self.0)).unwrap_or_default()
    }
}

/// The agents that exist, and the ones among them that are archived.
pub struct KnownAgents {
    pub existing: HashSet<AgentId>,
    pub archived: HashSet<AgentId>,
}

/// A memory that every agent can read.
pub struct AnyMemory;

impl ReviewedMemories for AnyMemory {
    fn name(&self, _scope: &ReviewedScope) -> Option<String> {
        Some("Web".to_owned())
    }

    fn is_read_by(&self, _scope: &ReviewedScope, _agent: AgentId) -> bool {
        true
    }

    fn request_text(&self, _scope: &ReviewedScope) -> String {
        "review it".to_owned()
    }
}

impl TargetCheck for KnownAgents {
    fn exists(&self, agent_id: AgentId) -> bool {
        self.existing.contains(&agent_id)
    }

    fn is_archived(&self, agent_id: AgentId) -> bool {
        self.archived.contains(&agent_id)
    }
}

/// The team leads and the other agents that exist.
pub struct KnownParents {
    pub team_leads: HashSet<AgentId>,
    pub members: HashSet<AgentId>,
    pub archived: HashSet<AgentId>,
}

impl ParentCheck for KnownParents {
    fn standing(&self, agent_id: AgentId) -> ParentStanding {
        if self.archived.contains(&agent_id) {
            ParentStanding::Archived
        } else if self.team_leads.contains(&agent_id) {
            ParentStanding::TeamLead
        } else if self.members.contains(&agent_id) {
            ParentStanding::NotTeamLead
        } else {
            ParentStanding::Missing
        }
    }
}

pub const REFUSED_COMMAND: &str = "rm";
pub const COMMAND_REFUSAL: &str = "is not a CLI the office starts";

/// Refuses one command, as the person's create rules would.
pub struct RefusesOneCommand;

impl CommandCheck for RefusesOneCommand {
    fn check(&self, command: &str) -> Result<(), &'static str> {
        if command == REFUSED_COMMAND {
            Err(COMMAND_REFUSAL)
        } else {
            Ok(())
        }
    }
}

pub struct FixedZone(pub TimeZone);

impl ZoneSource for FixedZone {
    fn current(&self) -> TimeZone {
        self.0.clone()
    }
}

/// 2026-06-01 12:00 UTC.
pub const NOW: i64 = 1_780_315_200_000;
pub const HOUR: i64 = 3_600_000;

pub fn target() -> Target {
    Target::Agent(AgentId::from_u128(42))
}

pub fn target_agent_id() -> AgentId {
    AgentId::from_u128(42)
}

pub fn team_lead() -> AgentId {
    AgentId::from_u128(70)
}

pub fn other_team_lead() -> AgentId {
    AgentId::from_u128(72)
}

/// An agent that exists and is archived.
pub fn archived_agent() -> AgentId {
    AgentId::from_u128(43)
}

/// A team lead that exists and is archived.
pub fn archived_team_lead() -> AgentId {
    AgentId::from_u128(73)
}

pub fn member() -> AgentId {
    AgentId::from_u128(71)
}

/// An agent whose reach is the target and the team lead of the fixtures.
pub fn lead_agent() -> AgentId {
    AgentId::from_u128(80)
}

/// A lead that reaches nothing.
pub fn other_agent() -> AgentId {
    AgentId::from_u128(81)
}

pub fn agent_requester(id: AgentId) -> Actor {
    Actor::Agent {
        id,
        name: "Lead".to_owned(),
    }
}

pub fn utc() -> TimeZone {
    TimeZone::UTC
}

pub struct Fixture {
    pub service: ScheduleService,
    pub store: Arc<MemoryStore>,
    pub clock: Arc<SetClock>,
}

pub const PER_AGENT_CAP: u32 = 3;

pub fn fixture_with_caps(cap: u32, per_agent_cap: u32) -> Fixture {
    let store = Arc::new(MemoryStore::default());
    let clock = Arc::new(SetClock(Mutex::new(NOW)));
    let service = ScheduleService::new(ScheduleServicePorts {
        store: store.clone(),
        clock: clock.clone(),
        cap: Arc::new(FixedCap(cap)),
        agent_cap: Arc::new(FixedAgentCap(per_agent_cap)),
        reach: Arc::new(ReachSet {
            agent: lead_agent(),
            destinations: HashSet::from([target_agent_id(), team_lead(), other_team_lead()]),
        }),
        targets: Arc::new(KnownAgents {
            existing: HashSet::from([target_agent_id(), archived_agent()]),
            archived: HashSet::from([archived_agent()]),
        }),
        parents: Arc::new(KnownParents {
            team_leads: HashSet::from([team_lead(), other_team_lead()]),
            members: HashSet::from([member()]),
            archived: HashSet::from([archived_team_lead()]),
        }),
        commands: Arc::new(RefusesOneCommand),
        zone: Arc::new(FixedZone(utc())),
        memories: Arc::new(AnyMemory),
    });
    Fixture {
        service,
        store,
        clock,
    }
}

pub fn fixture_with_cap(cap: u32) -> Fixture {
    fixture_with_caps(cap, PER_AGENT_CAP)
}

pub fn fixture() -> Fixture {
    fixture_with_cap(50)
}

pub fn daily_at_eight() -> Repeat {
    Repeat::Daily {
        time: time(8, 0, 0, 0),
    }
}
