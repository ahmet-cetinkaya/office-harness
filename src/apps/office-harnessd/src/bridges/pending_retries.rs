// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use agent_application::common::hook_options_gate::HookCheckKey;
use agent_domain::value_objects::SessionId;
use kernel::AgentId;
use terminal_application::common::models::RunId;
use tokio::sync::mpsc::UnboundedSender;

/// A run with the status options that `codex` ends with an error inside this
/// time after its spawn did not accept them, and is started once more without
/// them (0057 D11).
pub const RETRY_WINDOW: Duration = Duration::from_secs(5);

/// The office's own request that starts such a run again.
pub const RETRY_START_REQUEST: &str = "agent.retry_start";

/// What a client is told when it sends the office's own retry.
pub const OFFICE_ONLY_RETRY: &str = "agent.retry_start is made by the office only";

/// A run that got the status options, from its spawn to its exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptionsRun {
    pub run: RunId,
    pub session_id: SessionId,
    pub spawned_at: Instant,
}

/// A run that ended early with the status options and waits for its one
/// start without them. While it waits, the agent keeps the running status
/// that it had at the exit, so no reader of the store sees it end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRetry {
    /// The session of the run that ended; a start that replaced it since
    /// leaves the retry nothing to do.
    pub expected_run: SessionId,
    /// The session that the run continued, or `None` for a new start.
    pub continued_from: Option<SessionId>,
    pub check_key: HookCheckKey,
    /// What the status detail says when the retry does not start.
    pub exit_detail: String,
}

#[derive(Default)]
struct Registry {
    options_runs: HashMap<AgentId, OptionsRun>,
    entries: HashMap<AgentId, PendingRetry>,
    stop_marks: HashMap<AgentId, RunId>,
}

/// The pending retries of D11 and what decides them: the runs with the
/// status options and the stop marks. The status bridge writes the entries,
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

    /// Records the spawn of a run that got the status options.
    pub fn options_run_started(&self, agent_id: AgentId, run: OptionsRun) {
        self.registry().options_runs.insert(agent_id, run);
    }

    /// Takes the record of `run`, if it got the status options.
    #[must_use]
    pub fn take_options_run(&self, agent_id: AgentId, run: RunId) -> Option<OptionsRun> {
        let mut registry = self.registry();
        match registry.options_runs.get(&agent_id) {
            Some(options_run) if options_run.run == run => registry.options_runs.remove(&agent_id),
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

    /// The check key of the agent's pending retry, if it has one.
    #[must_use]
    pub fn check_key_of(&self, agent_id: AgentId) -> Option<HookCheckKey> {
        self.registry()
            .entries
            .get(&agent_id)
            .map(|retry| retry.check_key.clone())
    }

    /// Drops every entry and mark: the server stop interrupted the agents.
    pub fn clear(&self) {
        let mut registry = self.registry();
        registry.entries.clear();
        registry.stop_marks.clear();
        registry.options_runs.clear();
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
            .chain(registry.options_runs.keys())
            .copied()
            .filter(|agent_id| !exists(*agent_id))
            .collect();
        for agent_id in &deleted {
            registry.entries.remove(agent_id);
            registry.stop_marks.remove(agent_id);
            registry.options_runs.remove(agent_id);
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
