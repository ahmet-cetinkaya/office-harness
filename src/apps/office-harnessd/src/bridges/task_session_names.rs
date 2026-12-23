// SPDX-License-Identifier: AGPL-3.0-or-later

//! Whether the CLI shows a task session's name (0052 D11): the `claude`
//! hook check of the session title after the task submit, and the result of
//! a title command, each with its record (D12).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{
    AgentStore, Clock, Presence, SessionPresence, SessionStore, TaskStore,
};
use agent_application::common::models::{AgentAction, TitlePlace};
use agent_domain::entities::TaskSession;
use agent_domain::value_objects::{SessionId, TaskSessionId};
use kernel::{Actor, AgentId};

use super::take_recorded_events;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;

const NAMED_AFTER_SUBMIT: &str = "named after the submit";
pub(super) const NAMED_IN_CLI: &str = "named in the CLI";
pub(super) const KEPT_IN_OFFICE: &str = "name kept in the office";
/// The check never writes what the CLI shows: a title that the CLI made
/// itself can come from the prompt.
pub(super) const OTHER_TITLE: &str = "the CLI shows another title";
pub(super) const NO_TITLE: &str = "the CLI shows no title";
const NOT_SHOWN_IN_TIME: &str = "the CLI did not show the name within the time limit";
/// How long the CLI has to show the name after the submit (FR-007).
const DEFAULT_TIME_LIMIT: Duration = Duration::from_secs(10);

/// The stores, the records, and the events of the task session steps.
#[derive(Clone)]
pub struct TaskSessionStores {
    pub agents: Arc<dyn AgentStore>,
    pub sessions: Arc<dyn SessionStore>,
    pub tasks: Arc<dyn TaskStore>,
    pub clock: Arc<dyn Clock>,
    pub journal: ActionJournal,
    pub events: EventHub,
    pub alerts: StorageAlerts,
}

impl TaskSessionStores {
    /// The scope that names the sender of the task directive as the actor
    /// of the records (D12).
    pub(super) fn sender_scope(sender: AgentId) -> ActorScope {
        ActorScope::enter(Actor::Agent(sender))
    }

    pub(super) fn report(&self, error: &str) {
        self.alerts
            .report_disk_failure(&format!("a task session step failed: {error}"));
    }

    /// The changed task session, or `None` when it is gone or the write
    /// failed (a failure is reported).
    pub(super) fn change_task_session(
        &self,
        id: TaskSessionId,
        change: impl FnOnce(&mut TaskSession),
    ) -> Option<TaskSession> {
        let mut change = Some(change);
        let result = self.tasks.change_task_session(id, &mut |row| {
            if let Some(change) = change.take() {
                change(row);
            }
        });
        match result {
            Ok(task_session) => Some(task_session),
            Err(PortError::NotFound { .. }) => None,
            Err(error) => {
                self.report(&error.to_string());
                None
            }
        }
    }

    /// Writes one entry into the record of each of `agents`, with `sender`
    /// as the actor, and tells every client. It runs on a thread of its own
    /// or after a request, so it publishes its own recorded events.
    pub(super) fn record(
        &self,
        sender: AgentId,
        agents: &[AgentId],
        action: AgentAction,
        failure: Option<&str>,
        detail: &str,
    ) {
        self.record_as(Actor::Agent(sender), agents, action, failure, detail);
    }

    /// As `record`, for any actor.
    pub(super) fn record_as(
        &self,
        actor: Actor,
        agents: &[AgentId],
        action: AgentAction,
        failure: Option<&str>,
        detail: &str,
    ) {
        let _actor = ActorScope::enter(actor);
        drop(take_recorded_events());
        for agent_id in agents {
            if let Err(error) =
                self.journal
                    .record_detailed(*agent_id, action, failure, Some(detail))
            {
                self.report(&error.to_string());
            }
        }
        for event in take_recorded_events() {
            self.events.publish(&event);
        }
    }

    /// Stores and records whether the CLI shows the name: `kept_in_office`
    /// says why it does not.
    pub(super) fn settle_name(
        &self,
        target: AgentId,
        check: &NameCheck,
        kept_in_office: Option<&str>,
    ) {
        self.settle_name_shown_as(target, check, kept_in_office, NAMED_AFTER_SUBMIT);
    }

    /// As `settle_name`, with the words of the record when the CLI shows the
    /// name.
    pub(super) fn settle_name_shown_as(
        &self,
        target: AgentId,
        check: &NameCheck,
        kept_in_office: Option<&str>,
        shown_text: &str,
    ) {
        let shown = kept_in_office.is_none();
        let settled = self.change_task_session(check.task_session_id, |task_session| {
            if task_session.session_name == check.expected {
                task_session.name_in_cli = shown;
            }
        });
        // Renamed since the check began (0102): the check is about the first
        // name, so it says nothing about the new one.
        if settled.is_some_and(|task_session| task_session.session_name != check.expected) {
            return;
        }
        let (action, outcome) = if shown {
            (AgentAction::TaskSessionNamed, shown_text)
        } else {
            (AgentAction::TaskNameInOffice, KEPT_IN_OFFICE)
        };
        let detail = format!(
            "task {}: session \"{}\", {outcome}",
            check.task_id, check.expected
        );
        self.record(check.sender, &[target], action, kept_in_office, &detail);
    }
}

/// A task session whose name the CLI should show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameCheck {
    pub task_session_id: TaskSessionId,
    /// The run that holds the task session: only its prompt report counts.
    pub run_id: SessionId,
    pub sender: AgentId,
    pub task_id: String,
    pub expected: String,
}

/// The name step of a task session that is checked after its first input:
/// a title command names it once the task is submitted (`opencode`, A2), or
/// the office looks for the stored session of the CLI that took the name at
/// its start (`pi`, 0053 D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleStep {
    pub check: NameCheck,
    pub place: TitlePlace,
    pub cli_session_id: String,
    /// The step looks for the stored session instead of running a title
    /// command.
    pub checks_stored_session: bool,
}

/// How often the office looks for the stored session after the submit
/// (0053 D10).
pub const STORED_SESSION_POLL: Duration = Duration::from_millis(500);

/// How long the office looks for the stored session after the submit.
pub const STORED_SESSION_LIMIT: Duration = Duration::from_secs(10);

impl TaskSessionStores {
    /// `check` with the name that the task session has now: a rename that came
    /// before the submit counts (0102).
    pub(super) fn with_current_name(&self, mut check: NameCheck) -> NameCheck {
        match self.tasks.find_task_session(check.task_session_id) {
            Ok(Some(task_session)) => check.expected = task_session.session_name,
            Ok(None) => {}
            Err(error) => self.report(&error.to_string()),
        }
        check
    }

    /// Settles the name of a task session by the stored session of its CLI:
    /// the name counts as shown when the CLI stores the session within the
    /// limit (0053 D10).
    pub(super) fn settle_name_by_stored_session(
        &self,
        target: AgentId,
        step: &TitleStep,
        presence: &dyn SessionPresence,
    ) {
        let query = step.place.presence_query(&step.cli_session_id);
        let deadline = Instant::now() + STORED_SESSION_LIMIT;
        let not_stored = loop {
            match presence.check(&query) {
                Presence::Present => {
                    return self.settle_name_shown_as(target, &step.check, None, NAMED_IN_CLI);
                }
                Presence::Missing(reason) | Presence::Unchecked(reason) => {
                    // A check that starts after this one would end past the
                    // limit, so the last answer stands.
                    if Instant::now() + STORED_SESSION_POLL >= deadline {
                        break reason;
                    }
                }
            }
            std::thread::sleep(STORED_SESSION_POLL);
        };
        self.settle_name(target, &step.check, Some(&not_stored));
    }
}

/// The hook checks that wait for the first prompt report of the run that
/// holds a task session named at its start, one per agent. A check waits
/// from the open, so a report that comes before the submit returns is not
/// missed. A name that the CLI does not show within the time limit after
/// the submit stays in the office only (FR-007).
#[derive(Clone)]
pub struct TaskNameChecks {
    stores: TaskSessionStores,
    waiting: Arc<Mutex<HashMap<AgentId, NameCheck>>>,
    time_limit: Duration,
}

impl TaskNameChecks {
    #[must_use]
    pub fn new(stores: TaskSessionStores) -> Self {
        Self::with_time_limit(stores, DEFAULT_TIME_LIMIT)
    }

    #[must_use]
    pub fn with_time_limit(stores: TaskSessionStores, time_limit: Duration) -> Self {
        Self {
            stores,
            waiting: Arc::default(),
            time_limit,
        }
    }

    pub(super) fn expect(&self, agent_id: AgentId, check: NameCheck) {
        self.waiting().insert(agent_id, check);
    }

    /// Starts the time limit of the check of a task session whose task was
    /// submitted: when no report settled it by then, the name stays in the
    /// office only (FR-007). The wait does not hold the caller.
    pub(super) fn start_time_limit(&self, agent_id: AgentId, task_session_id: TaskSessionId) {
        let checks = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(checks.time_limit);
            checks.expire(agent_id, task_session_id);
        });
    }

    fn expire(&self, agent_id: AgentId, task_session_id: TaskSessionId) {
        let check = {
            let mut waiting = self.waiting();
            let is_waiting = waiting
                .get(&agent_id)
                .is_some_and(|check| check.task_session_id == task_session_id);
            if !is_waiting {
                return;
            }
            waiting.remove(&agent_id)
        };
        if let Some(check) = check {
            self.stores
                .settle_name(agent_id, &check, Some(NOT_SHOWN_IN_TIME));
        }
    }

    /// Drops the check of a task session that will get no submit, or that was
    /// renamed since (0102).
    pub(super) fn forget(&self, agent_id: AgentId, task_session_id: TaskSessionId) {
        let mut waiting = self.waiting();
        if waiting
            .get(&agent_id)
            .is_some_and(|check| check.task_session_id == task_session_id)
        {
            waiting.remove(&agent_id);
        }
    }

    /// The first prompt report of the run that holds the task session
    /// carries the session title that the CLI shows. A title that differs,
    /// or none, keeps the name in the office (D11). A report of another run
    /// of the agent, which `session` names, is not about this name; later
    /// reports find no check.
    pub fn prompt_submitted(&self, agent_id: AgentId, session: &str, session_title: Option<&str>) {
        let check = {
            let mut waiting = self.waiting();
            let is_its_run = waiting
                .get(&agent_id)
                .is_some_and(|check| check.run_id.to_string() == session);
            if !is_its_run {
                return;
            }
            waiting.remove(&agent_id)
        };
        let Some(check) = check else {
            return;
        };
        let why_not = match session_title {
            Some(title) if title == check.expected => return,
            Some(_) => OTHER_TITLE,
            None => NO_TITLE,
        };
        self.stores.settle_name(agent_id, &check, Some(why_not));
    }

    fn waiting(&self) -> MutexGuard<'_, HashMap<AgentId, NameCheck>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "task_session_names.tests.rs"]
mod tests;
