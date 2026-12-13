// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the readers of the usage service see: a copy of the running sessions
//! and of the recent calls, behind a short lock. The worker writes it; no one
//! holds the lock across a database call, a read, or a listener.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use kernel::{AgentId, Timestamp};
use usage_application::common::interfaces::{CountedCall, ReadingState, SessionUsage};
use usage_domain::{NoReading, PlanKey};

/// How long the counted calls of an agent are kept for `counted_since`.
const CALL_MEMORY_MILLIS: i64 = 2 * 60 * 60 * 1000;

/// A counted call or the change of one, timed by the first entry of the call.
#[derive(Debug, Clone, Copy)]
struct TimedCall {
    at: Timestamp,
    counted: i64,
}

#[derive(Debug, Default)]
pub(super) struct Snapshot {
    sessions: HashMap<AgentId, SessionUsage>,
    calls: HashMap<AgentId, VecDeque<TimedCall>>,
    agent_plans: HashMap<AgentId, PlanKey>,
    known_folders: BTreeSet<PathBuf>,
}

/// The snapshot shared by the worker (writer) and every reader.
#[derive(Debug, Clone, Default)]
pub(super) struct SharedSnapshot(Arc<RwLock<Snapshot>>);

impl SharedSnapshot {
    pub(super) fn read(&self) -> RwLockReadGuard<'_, Snapshot> {
        self.0
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn write(&self) -> RwLockWriteGuard<'_, Snapshot> {
        self.0
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Snapshot {
    pub(super) fn with_agent_plans(plans: Vec<(AgentId, PlanKey)>) -> Self {
        let mut snapshot = Self::default();
        for (agent_id, plan) in plans {
            snapshot.set_agent_plan(agent_id, plan);
        }
        snapshot
    }

    pub(super) fn set_agent_plan(&mut self, agent_id: AgentId, plan: PlanKey) {
        self.known_folders.insert(plan.folder.clone());
        self.agent_plans.insert(agent_id, plan);
    }

    pub(super) fn forget_agent_plan(&mut self, agent_id: AgentId) {
        self.agent_plans.remove(&agent_id);
    }

    pub(super) fn set_session(&mut self, usage: SessionUsage) {
        if let Some(plan) = &usage.plan {
            self.known_folders.insert(plan.folder.clone());
        }
        self.sessions.insert(usage.agent_id, usage);
    }

    /// Removes the agent's session only when it is the one named, so a late
    /// end never removes a newer session.
    pub(super) fn remove_session(&mut self, agent_id: AgentId, session_id: &str) {
        if self
            .sessions
            .get(&agent_id)
            .is_some_and(|usage| usage.session_id == session_id)
        {
            self.sessions.remove(&agent_id);
        }
    }

    pub(super) fn record_calls(
        &mut self,
        agent_id: AgentId,
        calls: &[CountedCall],
        now: Timestamp,
    ) {
        let cutoff = now.as_unix_millis().saturating_sub(CALL_MEMORY_MILLIS);
        let memory = self.calls.entry(agent_id).or_default();
        memory.retain(|call| call.at.as_unix_millis() >= cutoff);
        memory.extend(
            calls
                .iter()
                .filter(|call| call.at.as_unix_millis() >= cutoff)
                .map(|call| TimedCall {
                    at: call.at,
                    counted: call.counted_delta,
                }),
        );
    }

    pub(super) fn session_usage(&self, agent_id: AgentId) -> Option<SessionUsage> {
        self.sessions.get(&agent_id).cloned()
    }

    pub(super) fn counted_since(
        &self,
        agent_id: AgentId,
        since: Timestamp,
        now: Timestamp,
    ) -> Result<u64, NoReading> {
        let blocked = self
            .sessions
            .get(&agent_id)
            .and_then(|usage| match usage.state {
                ReadingState::Counting => None,
                ReadingState::Stale { reason } | ReadingState::NoSource { reason } => Some(reason),
            });
        if let Some(reason) = blocked {
            return Err(reason);
        }
        let from = since
            .as_unix_millis()
            .max(now.as_unix_millis().saturating_sub(CALL_MEMORY_MILLIS));
        let sum = self
            .calls
            .get(&agent_id)
            .into_iter()
            .flatten()
            .filter(|call| (from..=now.as_unix_millis()).contains(&call.at.as_unix_millis()))
            .fold(0_i64, |sum, call| sum.saturating_add(call.counted));
        Ok(u64::try_from(sum).unwrap_or(0))
    }

    pub(super) fn session_plans(&self) -> Vec<(AgentId, PlanKey)> {
        self.sessions
            .values()
            .filter_map(|usage| Some((usage.agent_id, usage.plan.clone()?)))
            .collect()
    }

    pub(super) fn agent_plans(&self) -> Vec<(AgentId, PlanKey)> {
        self.agent_plans
            .iter()
            .map(|(agent_id, plan)| (*agent_id, plan.clone()))
            .collect()
    }

    pub(super) fn known_folders(&self) -> Vec<PathBuf> {
        self.known_folders.iter().cloned().collect()
    }
}
