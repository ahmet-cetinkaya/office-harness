// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use agent_application::common::hook_options_gate::{HookCheckKey, OPTIONS_RETRY_WINDOW};
use agent_domain::value_objects::SessionId;
use kernel::AgentId;
use terminal_application::common::models::RunId;
use tokio::sync::mpsc::UnboundedSender;

/// A run that `codex` ends with an error inside this time after its spawn may
/// not have accepted an option of the office, and is started once more
/// without it (0057 D11; 0068, Deviation 6).
pub const RETRY_WINDOW: Duration = OPTIONS_RETRY_WINDOW;

/// The office's own request that starts such a run again.
pub const RETRY_START_REQUEST: &str = "agent.retry_start";

/// What a client is told when it sends the office's own retry.
pub const OFFICE_ONLY_RETRY: &str = "agent.retry_start is made by the office only";

/// A run from its spawn to its exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpawnedRun {
    pub run: RunId,
    pub session_id: SessionId,
    pub spawned_at: Instant,
    /// The run got the status options on its command line.
    pub has_status_options: bool,
}

/// The option of the office that the CLI refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusedOption {
    /// The status options, with what they were checked under.
    Status(HookCheckKey),
    /// The start instructions that carry the briefing.
    Briefing,
}

impl std::fmt::Display for RefusedOption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Status(_) => "status options",
            Self::Briefing => "start instructions",
        })
    }
}

/// A run that ended early because of an option of the office and waits for
/// its one start without it. While it waits, the agent keeps the running status
/// that it had at the exit, so no reader of the store sees it end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRetry {
    /// The session of the run that ended; a start that replaced it since
    /// leaves the retry nothing to do.
    pub expected_run: SessionId,
    /// The session that the run continued, or `None` for a new start.
    pub continued_from: Option<SessionId>,
    pub refused: RefusedOption,
    /// What the status detail says when the retry does not start.
    pub exit_detail: String,
}

#[derive(Default)]
struct Registry {
    spawned_runs: HashMap<AgentId, SpawnedRun>,
    entries: HashMap<AgentId, PendingRetry>,
    stop_marks: HashMap<AgentId, RunId>,
    /// The run that each agent's open task delivery waits for.
    task_waits: HashMap<AgentId, SessionId>,
}

/// The pending retries of D11 and what decides them: the spawned runs and
/// the stop marks. The status bridge writes the entries,
/// and each entry is taken once, under the status order, by the retry, a
/// start, a stop, a delete, or the server stop. Clones share one registry.
#[derive(Clone, Default)]
pub struct PendingRetries {
    registry: Arc<Mutex<Registry>>,
    retries: Arc<OnceLock<UnboundedSender<AgentId>>>,
}

impl PendingRetries {
    /// Connects the task that runs the retries. Until then, an early exit
    /// ends the run as before.
    pub fn connect(&self, retries: UnboundedSender<AgentId>) {
        // The server connects once; a second call has nothing to change.
        let _ = self.retries.set(retries);
    }

    pub fn run_started(&self, agent_id: AgentId, run: SpawnedRun) {
        self.registry().spawned_runs.insert(agent_id, run);
    }

    /// A task delivery waits for the run `session`, until it is submitted or
    /// abandoned. The run is never started again, because its id is what the
    /// delivery holds (0057 D11 part 4).
    pub fn task_waits_for(&self, agent_id: AgentId, session: SessionId) {
        self.registry().task_waits.insert(agent_id, session);
    }

    /// The task delivery of the agent no longer waits for `session`.
    pub fn task_stops_waiting(&self, agent_id: AgentId, session: SessionId) {
        let mut registry = self.registry();
        if registry.task_waits.get(&agent_id) == Some(&session) {
            registry.task_waits.remove(&agent_id);
        }
    }

    /// Whether a task delivery waits for the run `session` of the agent.
    #[must_use]
    pub fn is_awaited_by_task(&self, agent_id: AgentId, session: SessionId) -> bool {
        self.registry().task_waits.get(&agent_id) == Some(&session)
    }

    /// Takes the record of `run`, if it is the agent's latest.
    #[must_use]
    pub fn take_spawned_run(&self, agent_id: AgentId, run: RunId) -> Option<SpawnedRun> {
        let mut registry = self.registry();
        match registry.spawned_runs.get(&agent_id) {
            Some(spawned) if spawned.run == run => registry.spawned_runs.remove(&agent_id),
            _ => None,
        }
    }

    /// Marks `run` as stopped by the office or the person, so its exit is
    /// never retried. An agent whose exit already waits for its retry keeps
    /// no mark: that exit was applied, so nothing would clear it.
    pub fn mark_stop(&self, agent_id: AgentId, run: RunId) {
        let mut registry = self.registry();
        if !registry.entries.contains_key(&agent_id) {
            registry.stop_marks.insert(agent_id, run);
        }
    }

    /// Takes the stop mark of `run`: true when a stop named it.
    #[must_use]
    pub fn take_stop_mark(&self, agent_id: AgentId, run: RunId) -> bool {
        let mut registry = self.registry();
        let is_marked = registry.stop_marks.get(&agent_id) == Some(&run);
        if is_marked {
            registry.stop_marks.remove(&agent_id);
        }
        is_marked
    }

    /// Writes the pending retry and asks the retry task for it. False, with
    /// nothing written, when no task is connected.
    #[must_use]
    pub fn hold(&self, agent_id: AgentId, retry: PendingRetry) -> bool {
        let Some(retries) = self.retries.get() else {
            return false;
        };
        self.registry().entries.insert(agent_id, retry);
        if retries.send(agent_id).is_ok() {
            return true;
        }
        self.registry().entries.remove(&agent_id);
        false
    }

    /// Takes the agent's pending retry: its owner is the caller from now on.
    #[must_use]
    pub fn take(&self, agent_id: AgentId) -> Option<PendingRetry> {
        self.registry().entries.remove(&agent_id)
    }

    /// Whether the agent's pending retry still belongs to the agent's latest
    /// run, which still shows a running status. A retry that does not is
    /// dropped, so it never ends or replaces a run that another start made.
    #[must_use]
    pub fn keep_if_current(
        &self,
        agent_id: AgentId,
        latest_run: Option<SessionId>,
        is_running: bool,
    ) -> bool {
        let mut registry = self.registry();
        let is_current = registry
            .entries
            .get(&agent_id)
            .is_some_and(|retry| is_running && latest_run == Some(retry.expected_run));
        if !is_current {
            registry.entries.remove(&agent_id);
        }
        is_current
    }

    /// The check key of the status options that the agent's pending retry
    /// leaves out, if it does.
    #[must_use]
    pub fn check_key_of(&self, agent_id: AgentId) -> Option<HookCheckKey> {
        match &self.registry().entries.get(&agent_id)?.refused {
            RefusedOption::Status(check_key) => Some(check_key.clone()),
            RefusedOption::Briefing => None,
        }
    }

    /// Drops every entry and mark: the server stop interrupted the agents.
    pub fn clear(&self) {
        let mut registry = self.registry();
        registry.entries.clear();
        registry.stop_marks.clear();
        registry.spawned_runs.clear();
        registry.task_waits.clear();
    }

    /// Drops what the agents that `exists` no longer knows left behind, and
    /// names them.
    #[must_use]
    pub fn forget_deleted_agents(&self, exists: impl Fn(AgentId) -> bool) -> Vec<AgentId> {
        let mut registry = self.registry();
        let deleted: Vec<AgentId> = registry
            .entries
            .keys()
            .chain(registry.stop_marks.keys())
            .chain(registry.spawned_runs.keys())
            .chain(registry.task_waits.keys())
            .copied()
            .filter(|agent_id| !exists(*agent_id))
            .collect();
        for agent_id in &deleted {
            registry.entries.remove(agent_id);
            registry.stop_marks.remove(agent_id);
            registry.spawned_runs.remove(agent_id);
            registry.task_waits.remove(agent_id);
        }
        deleted
    }

    fn registry(&self) -> MutexGuard<'_, Registry> {
        self.registry.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "pending_retries.tests.rs"]
mod tests;
