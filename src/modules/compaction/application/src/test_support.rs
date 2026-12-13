// SPDX-License-Identifier: AGPL-3.0-or-later

//! In-memory fakes of every port, for the service tests.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use compaction_domain::{DailyTime, RunActor, RunResult, ShareLevel};
use kernel::{Actor, AgentId, Timestamp};

use crate::common::errors::CompactionApplicationError;
use crate::common::interfaces::{
    ActionRecorder, AgentFacts, Clock, CompactingNote, CompactionEvents, CompactionQueue,
    CompactionStore, DailyDue, HoldFacts, ShareSource,
};
use crate::common::models::{AgentStatus, CompactionAction, NewRun, PushAnswer, Run, StoredRule};

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct StoreRows {
    rules: HashMap<AgentId, StoredRule>,
    runs: Vec<Run>,
    last_id: i64,
}

/// A store that keeps its rows in memory and follows the rules of the SQL
/// table: a result other than `done` and `sent` needs a reason.
#[derive(Default)]
pub struct MemoryStore(Mutex<StoreRows>);

impl MemoryStore {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }
}

impl CompactionStore for MemoryStore {
    fn rule(&self, agent: &AgentId) -> Result<Option<StoredRule>, CompactionApplicationError> {
        Ok(locked(&self.0).rules.get(agent).cloned())
    }

    fn save_rule(
        &self,
        agent: &AgentId,
        share_level: Option<ShareLevel>,
        daily_time: Option<DailyTime>,
        at: Timestamp,
    ) -> Result<(), CompactionApplicationError> {
        let mut rows = locked(&self.0);
        let stored = rows.rules.entry(*agent).or_insert_with(|| StoredRule {
            rule: compaction_domain::Rule::default(),
            share_blocked: None,
            updated_at: at,
        });
        stored.rule = compaction_domain::Rule {
            share_level,
            daily_time,
        };
        stored.updated_at = at;
        Ok(())
    }

    fn set_share_blocked(
        &self,
        agent: &AgentId,
        code: Option<&str>,
        at: Timestamp,
    ) -> Result<(), CompactionApplicationError> {
        let mut rows = locked(&self.0);
        let stored = rows.rules.entry(*agent).or_insert_with(|| StoredRule {
            rule: compaction_domain::Rule::default(),
            share_blocked: None,
            updated_at: at,
        });
        stored.share_blocked = code.map(str::to_owned);
        stored.updated_at = at;
        Ok(())
    }

    fn insert_run(&self, run: &NewRun) -> Result<i64, CompactionApplicationError> {
        let mut rows = locked(&self.0);
        rows.last_id += 1;
        let id = rows.last_id;
        rows.runs.push(Run {
            id,
            agent_id: run.agent_id,
            trigger: run.trigger,
            actor: run.actor,
            level: run.level,
            session_run: run.session_run.clone(),
            share_before: run.share_before,
            asked_at: run.asked_at,
            submitted_at: None,
            session_reports: None,
            result: None,
            reason: None,
            share_after: None,
            ended_at: None,
        });
        Ok(id)
    }

    fn submit_run(
        &self,
        id: i64,
        at: Timestamp,
        session_reports: bool,
    ) -> Result<(), CompactionApplicationError> {
        if let Some(run) = locked(&self.0).runs.iter_mut().find(|run| run.id == id) {
            run.submitted_at = Some(at);
            run.session_reports = Some(session_reports);
        }
        Ok(())
    }

    fn end_run(
        &self,
        id: i64,
        result: RunResult,
        reason: Option<&str>,
        at: Timestamp,
    ) -> Result<bool, CompactionApplicationError> {
        if result.requires_reason() && reason.is_none() {
            return Err(CompactionApplicationError::Storage {
                message: "a result needs a reason".to_owned(),
                is_disk_failure: false,
            });
        }
        let mut rows = locked(&self.0);
        let Some(run) = rows
            .runs
            .iter_mut()
            .find(|run| run.id == id && run.is_open())
        else {
            return Ok(false);
        };
        run.result = Some(result);
        run.reason = reason.map(str::to_owned);
        run.ended_at = Some(at);
        Ok(true)
    }

    fn set_share_after(&self, id: i64, share: u8) -> Result<(), CompactionApplicationError> {
        if let Some(run) = locked(&self.0).runs.iter_mut().find(|run| run.id == id) {
            run.share_after = Some(share);
        }
        Ok(())
    }

    fn runs(&self, agent: &AgentId, limit: usize) -> Result<Vec<Run>, CompactionApplicationError> {
        let rows = locked(&self.0);
        Ok(rows
            .runs
            .iter()
            .rev()
            .filter(|run| run.agent_id == *agent)
            .take(limit)
            .cloned()
            .collect())
    }

    fn open_runs(&self) -> Result<Vec<Run>, CompactionApplicationError> {
        let rows = locked(&self.0);
        Ok(rows
            .runs
            .iter()
            .filter(|run| run.is_open())
            .cloned()
            .collect())
    }

    fn prune(&self, agent: &AgentId, keep: usize) -> Result<(), CompactionApplicationError> {
        let mut rows = locked(&self.0);
        let ended = |run: &&Run| run.agent_id == *agent && !run.is_open();
        let kept: HashSet<i64> = rows
            .runs
            .iter()
            .rev()
            .filter(ended)
            .take(keep)
            .map(|run| run.id)
            .collect();
        let newest_worked = rows
            .runs
            .iter()
            .rev()
            .filter(ended)
            .find(|run| matches!(run.result, Some(RunResult::Done | RunResult::Sent)))
            .map(|run| run.id);
        rows.runs.retain(|run| {
            run.agent_id != *agent
                || run.is_open()
                || kept.contains(&run.id)
                || newest_worked == Some(run.id)
        });
        Ok(())
    }

    fn remove_agent(&self, agent: &AgentId) -> Result<(), CompactionApplicationError> {
        let mut rows = locked(&self.0);
        rows.rules.remove(agent);
        rows.runs.retain(|run| run.agent_id != *agent);
        Ok(())
    }
}

/// A queue whose answer a test sets, and that remembers every push.
pub struct FakeQueue {
    answer: Mutex<PushAnswer>,
    pushes: Mutex<Vec<(AgentId, i64, RunActor)>>,
    withdrawals: Mutex<Vec<(AgentId, String)>>,
}

impl FakeQueue {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self {
            answer: Mutex::new(PushAnswer::Waiting(1)),
            pushes: Mutex::default(),
            withdrawals: Mutex::default(),
        })
    }

    pub fn answer_with(&self, answer: PushAnswer) {
        *locked(&self.answer) = answer;
    }

    pub fn pushes(&self) -> Vec<(AgentId, i64, RunActor)> {
        locked(&self.pushes).clone()
    }

    pub fn withdrawals(&self) -> Vec<(AgentId, String)> {
        locked(&self.withdrawals).clone()
    }
}

impl CompactionQueue for FakeQueue {
    fn push(&self, agent: &AgentId, run_id: i64, by: RunActor) -> PushAnswer {
        locked(&self.pushes).push((*agent, run_id, by));
        locked(&self.answer).clone()
    }

    fn place(&self, agent: &AgentId, run_id: i64) -> Option<usize> {
        let pushes = locked(&self.pushes);
        let index = pushes.iter().position(|(pushed_agent, pushed_run, _)| {
            pushed_agent == agent && *pushed_run == run_id
        })?;
        Some(index + 1)
    }

    fn withdraw(&self, agent: &AgentId, reason: &str) {
        locked(&self.withdrawals).push((*agent, reason.to_owned()));
    }
}

#[derive(Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "a fake that mirrors the independent facts of the port"
)]
struct AgentState {
    is_running: bool,
    is_asleep: bool,
    status: Option<AgentStatus>,
    command: Option<&'static str>,
    sends_reports: bool,
    last_prompted_wait: Option<Instant>,
    holds_text: bool,
    session_run: Option<String>,
    name: Option<String>,
}

impl Default for AgentState {
    fn default() -> Self {
        Self {
            is_running: true,
            is_asleep: false,
            status: Some(AgentStatus::WaitingForInput),
            command: Some("/compact"),
            sends_reports: true,
            last_prompted_wait: None,
            holds_text: false,
            session_run: Some("session-1".to_owned()),
            name: Some("Ada".to_owned()),
        }
    }
}

/// Facts of agents; an agent that a test did not set has the defaults of a
/// running agent that waits and reports.
#[derive(Default)]
pub struct FakeAgentFacts(Mutex<HashMap<AgentId, AgentState>>);

impl FakeAgentFacts {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn change(&self, agent: &AgentId, change: impl FnOnce(&mut AgentState)) {
        change(locked(&self.0).entry(*agent).or_default());
    }

    fn read<T>(&self, agent: &AgentId, read: impl FnOnce(&AgentState) -> T) -> T {
        read(locked(&self.0).entry(*agent).or_default())
    }

    pub fn set_running(&self, agent: &AgentId, is_running: bool) {
        self.change(agent, |state| state.is_running = is_running);
    }

    pub fn set_asleep(&self, agent: &AgentId, is_asleep: bool) {
        self.change(agent, |state| state.is_asleep = is_asleep);
    }

    pub fn set_status(&self, agent: &AgentId, status: Option<AgentStatus>) {
        self.change(agent, |state| state.status = status);
    }

    pub fn set_command(&self, agent: &AgentId, command: Option<&'static str>) {
        self.change(agent, |state| state.command = command);
    }

    pub fn set_sends_reports(&self, agent: &AgentId, sends_reports: bool) {
        self.change(agent, |state| state.sends_reports = sends_reports);
    }

    pub fn set_last_prompted_wait(&self, agent: &AgentId, at: Option<Instant>) {
        self.change(agent, |state| state.last_prompted_wait = at);
    }

    pub fn set_holds_text(&self, agent: &AgentId, holds_text: bool) {
        self.change(agent, |state| state.holds_text = holds_text);
    }

    pub fn set_session_run(&self, agent: &AgentId, session_run: Option<&str>) {
        self.change(agent, |state| {
            state.session_run = session_run.map(str::to_owned);
        });
    }
}

impl AgentFacts for FakeAgentFacts {
    fn is_running(&self, agent: &AgentId) -> bool {
        self.read(agent, |state| state.is_running)
    }

    fn is_asleep(&self, agent: &AgentId) -> bool {
        self.read(agent, |state| state.is_asleep)
    }

    fn status(&self, agent: &AgentId) -> Option<AgentStatus> {
        self.read(agent, |state| state.status)
    }

    fn compaction_command(&self, agent: &AgentId) -> Option<&'static str> {
        self.read(agent, |state| state.command)
    }

    fn sends_compaction_reports(&self, agent: &AgentId) -> bool {
        self.read(agent, |state| state.sends_reports)
    }

    fn last_prompted_wait(&self, agent: &AgentId) -> Option<Instant> {
        self.read(agent, |state| state.last_prompted_wait)
    }

    fn holds_office_text(&self, agent: &AgentId) -> bool {
        self.read(agent, |state| state.holds_text)
    }

    fn session_run(&self, agent: &AgentId) -> Option<String> {
        self.read(agent, |state| state.session_run.clone())
    }

    fn name(&self, agent: &AgentId) -> Option<String> {
        self.read(agent, |state| state.name.clone())
    }
}

/// A hold that covers the agents that a test names, with a reason.
#[derive(Default)]
pub struct FakeHoldFacts(Mutex<HashMap<AgentId, String>>);

impl FakeHoldFacts {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn cover(&self, agent: &AgentId, reason: &str) {
        locked(&self.0).insert(*agent, reason.to_owned());
    }

    pub fn uncover(&self, agent: &AgentId) {
        locked(&self.0).remove(agent);
    }
}

impl HoldFacts for FakeHoldFacts {
    fn rule_run_delay(&self, agent: &AgentId) -> Option<String> {
        locked(&self.0).get(agent).cloned()
    }
}

/// A share source that offers the share unless a test names a reason.
#[derive(Default)]
pub struct FakeShareSource(Mutex<HashMap<AgentId, String>>);

impl FakeShareSource {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn refuse(&self, agent: &AgentId, reason: &str) {
        locked(&self.0).insert(*agent, reason.to_owned());
    }
}

impl ShareSource for FakeShareSource {
    fn share_offer(&self, agent: &AgentId) -> Result<(), String> {
        locked(&self.0)
            .get(agent)
            .map_or(Ok(()), |reason| Err(reason.clone()))
    }
}

/// Daily due times from a table that a test fills, as the host answers with
/// the schedule rules.
#[derive(Default)]
pub struct FakeDailyDue(Mutex<HashMap<(u16, i64), Timestamp>>);

impl FakeDailyDue {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn set(&self, time: DailyTime, after: Timestamp, due: Timestamp) {
        locked(&self.0).insert((time.minutes(), after.as_unix_millis()), due);
    }
}

impl DailyDue for FakeDailyDue {
    fn next_due_after(&self, time: DailyTime, after: Timestamp) -> Option<Timestamp> {
        locked(&self.0)
            .get(&(time.minutes(), after.as_unix_millis()))
            .copied()
    }
}

/// An action record that keeps what was written.
#[derive(Default)]
pub struct RecordingActions(Mutex<Vec<(AgentId, Actor, CompactionAction, String)>>);

impl RecordingActions {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn entries(&self) -> Vec<(AgentId, Actor, CompactionAction, String)> {
        locked(&self.0).clone()
    }
}

impl ActionRecorder for RecordingActions {
    fn record(&self, agent: &AgentId, actor: Actor, kind: CompactionAction, detail: &str) {
        locked(&self.0).push((*agent, actor, kind, detail.to_owned()));
    }
}

/// Events that count the changes of each agent.
#[derive(Default)]
pub struct RecordingEvents(Mutex<Vec<AgentId>>);

impl RecordingEvents {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn changes(&self) -> Vec<AgentId> {
        locked(&self.0).clone()
    }
}

impl CompactionEvents for RecordingEvents {
    fn changed(&self, agent: &AgentId) {
        locked(&self.0).push(*agent);
    }
}

/// A note that keeps the latest value for each agent.
#[derive(Default)]
pub struct RecordingNote(Mutex<HashMap<AgentId, bool>>);

impl RecordingNote {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn is_compacting(&self, agent: &AgentId) -> bool {
        locked(&self.0).get(agent).copied().unwrap_or(false)
    }
}

impl CompactingNote for RecordingNote {
    fn set(&self, agent: &AgentId, is_compacting: bool) {
        locked(&self.0).insert(*agent, is_compacting);
    }
}

/// A clock that a test moves.
pub struct FakeClock {
    wall: Mutex<Timestamp>,
    steady_start: Instant,
    elapsed: Mutex<Duration>,
}

impl FakeClock {
    pub fn shared(start: Timestamp) -> Arc<Self> {
        Arc::new(Self {
            wall: Mutex::new(start),
            steady_start: Instant::now(),
            elapsed: Mutex::default(),
        })
    }

    pub fn advance(&self, by: Duration) {
        let millis = i64::try_from(by.as_millis()).unwrap_or(i64::MAX);
        let mut wall = locked(&self.wall);
        *wall = Timestamp::from_unix_millis(wall.as_unix_millis().saturating_add(millis));
        *locked(&self.elapsed) += by;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        *locked(&self.wall)
    }

    fn instant(&self) -> Instant {
        self.steady_start + *locked(&self.elapsed)
    }
}

#[cfg(test)]
#[path = "test_support.tests.rs"]
mod tests;
