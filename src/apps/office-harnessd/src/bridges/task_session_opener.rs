// SPDX-License-Identifier: AGPL-3.0-or-later

//! The open and submit steps of a task directive (0052 D5, D8, D10) between
//! the hierarchy's delivery and the agent module's `start_task_session`
//! command. A start here takes the status order like `agent.new_task`, and
//! the records name the sender as the actor (D12).

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use agent_application::commands::start_task_session::{
    NameStep, OpenedIn, OpenedTaskSession as AgentOpened, StartTaskSessionHandler,
    TaskSessionOpening, TaskSessionRequest,
};
use agent_application::common::errors::ApplicationError;
use agent_application::common::interfaces::{SessionPresence, SessionTitler};
use agent_application::common::models::{AgentAction, TrackedSession};
use agent_domain::value_objects::{SessionId, TaskDeliveryId, TaskSessionId};
use agent_presentation::agent_status_event;
use hierarchy_application::common::ports::{
    OpenRequest, OpenedTaskSession, Opening, TaskSessionOpener,
};
use kernel::AgentId;

use super::task_session_names::{NameCheck, TaskNameChecks, TaskSessionStores, TitleStep};
use super::{PendingRetries, PersonInput, StatusOrder, StoppingFlag, take_recorded_events};

const STOPPING: &str = "the server is stopping and opens no task session";
/// The empty line between the startup prompt and the task (0052 D7).
const PROMPT_SEPARATOR: &str = "\n\n";
const ID_NOT_FOUND: &str = "the CLI's session id was not found after the submit";

/// Why a task's directive goes back when its run ended early because
/// `codex` did not accept the status options (0057 D11 part 4).
const OPTIONS_REFUSED_TASK: &str =
    "codex did not accept the status options, so send the task again";

/// What the host runs before a start, with the agent it starts: applies the
/// own change that waited for the agent to stop (0074 D11). The server
/// connects it once its state exists, so every start point shares one
/// connection.
#[derive(Clone, Default)]
pub struct PendingApplyHook(Arc<OnceLock<PendingApplyStep>>);

type PendingApplyStep = Arc<dyn Fn(AgentId) + Send + Sync>;

impl PendingApplyHook {
    /// Connects what runs before a start; the first call counts.
    pub fn connect(&self, apply: PendingApplyStep) {
        let _ = self.0.set(apply);
    }

    /// Runs the connected step for `agent`, if any.
    pub fn apply(&self, agent: AgentId) {
        if let Some(apply) = self.0.get() {
            apply(agent);
        }
    }
}

/// What the host adds to the opener: the order of starts, the stop flag,
/// the person's input, and the name steps after the submit.
pub struct OpenerServices {
    pub person_input: PersonInput,
    pub status_order: StatusOrder,
    pub stopping: StoppingFlag,
    pub titler: Arc<dyn SessionTitler>,
    /// Asks whether `pi` stores the session of a task run after the submit,
    /// which decides whether its name counts as shown (0053 D10).
    pub presence: Arc<dyn SessionPresence>,
    pub name_checks: TaskNameChecks,
    /// Tells the status bridge which run a task delivery waits for.
    pub pending_retries: PendingRetries,
    /// Applies a waiting own change of the target before its task run
    /// starts (0074 D11).
    pub pending_apply: PendingApplyHook,
}

/// The hierarchy's `TaskSessionOpener` over the agent module.
pub struct TaskSessionOpenerBridge {
    handler: StartTaskSessionHandler,
    stores: TaskSessionStores,
    services: OpenerServices,
    /// The title step of each target's opened task session, which runs
    /// once the task is submitted (D11, A2).
    titles_after_submit: Mutex<HashMap<AgentId, TitleStep>>,
}

impl TaskSessionOpenerBridge {
    #[must_use]
    pub fn new(
        handler: StartTaskSessionHandler,
        stores: TaskSessionStores,
        services: OpenerServices,
    ) -> Self {
        Self {
            handler,
            stores,
            services,
            titles_after_submit: Mutex::default(),
        }
    }

    /// The status of a target whose run may have changed, and the records
    /// that the open wrote, to every client.
    fn publish_open(&self, target: AgentId, failure: Option<&str>) {
        match self.stores.agents.find(target) {
            Ok(Some(agent)) => {
                let event = agent_status_event(agent.id, agent.status, failure);
                self.stores.events.publish(&event);
            }
            Ok(None) => {}
            Err(error) => self.stores.report(&error.to_string()),
        }
        for event in take_recorded_events() {
            self.stores.events.publish(&event);
        }
    }

    /// Arms the name check of a new task run: the hook check of a name
    /// given at the start waits from now, the title step until the submit.
    /// A reopened or current session already has its name. With hooks off
    /// no report comes, and a start with the name option counts as shown.
    fn keep_name_step(&self, target: AgentId, opened: &AgentOpened, sender: AgentId) {
        let mut titles = self.titles_after_submit();
        titles.remove(&target);
        if opened.opened_in != OpenedIn::NewRun {
            return;
        }
        let check = NameCheck {
            task_session_id: opened.task_session.id,
            run_id: opened.run.id,
            sender,
            task_id: opened.task_session.task_id.clone(),
            expected: opened.task_session.session_name.clone(),
        };
        let (place, checks_stored_session) = match &opened.name_step {
            NameStep::Title(place) => (Some(place), false),
            NameStep::StoredSession(place) => (Some(place), true),
            NameStep::None => (None, false),
        };
        match (place, &opened.task_session.cli_session_id) {
            (Some(place), Some(cli_session_id)) => {
                let step = TitleStep {
                    check,
                    place: place.clone(),
                    cli_session_id: cli_session_id.clone(),
                    checks_stored_session,
                };
                titles.insert(target, step);
            }
            _ if opened.task_session.name_in_cli && opened.has_hook_arguments => {
                self.services.name_checks.expect(target, check);
            }
            _ => {}
        }
    }

    fn titles_after_submit(&self) -> MutexGuard<'_, HashMap<AgentId, TitleStep>> {
        self.titles_after_submit
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The title step kept for the task session, if any.
    fn take_title_step(
        &self,
        target: AgentId,
        task_session_id: TaskSessionId,
    ) -> Option<TitleStep> {
        let mut titles = self.titles_after_submit();
        let matches = titles
            .get(&target)
            .is_some_and(|step| step.check.task_session_id == task_session_id);
        matches.then(|| titles.remove(&target)).flatten()
    }

    fn run_title_step(&self, target: AgentId, mut step: TitleStep) {
        let stores = self.stores.clone();
        if step.checks_stored_session {
            let presence = Arc::clone(&self.services.presence);
            // The look waits up to 10 seconds; the delivery of other
            // directives does not wait for it.
            std::thread::spawn(move || {
                stores.settle_name_by_stored_session(target, &step, &*presence);
            });
            return;
        }
        step.check = stores.with_current_name(step.check);
        let titler = Arc::clone(&self.services.titler);
        // The title command waits up to 10 seconds; the delivery of other
        // directives does not wait for it.
        std::thread::spawn(move || {
            let query = step.place.query(&step.cli_session_id, &step.check.expected);
            let title_set = titler.set_title(&query);
            stores.settle_name(target, &step.check, title_set.err().as_deref());
        });
    }

    fn stop_waiting(&self, target: AgentId, opened: &OpenedTaskSession) {
        if let Some(run_id) = SessionId::from_uuid_text(&opened.run_id) {
            self.services
                .pending_retries
                .task_stops_waiting(target, run_id);
        }
    }

    /// What waited for the submit of a task session that will get none:
    /// its name steps, and the tracking of a `codex` task run, which would
    /// otherwise keep its folder from matching other starts (A1).
    fn release_waits(&self, target: AgentId, opened: &OpenedTaskSession) {
        let (Some(task_session_id), Some(run_id)) = (
            TaskSessionId::from_uuid_text(&opened.task_session_id),
            SessionId::from_uuid_text(&opened.run_id),
        ) else {
            return;
        };
        drop(self.take_title_step(target, task_session_id));
        self.services.name_checks.forget(target, task_session_id);
        self.handler.launcher().release_held(target, run_id);
    }
}

impl TaskSessionOpener for TaskSessionOpenerBridge {
    fn open(&self, request: &OpenRequest<'_>, may_still_open: &dyn Fn() -> bool) -> Opening {
        let Some(delivery_id) = TaskDeliveryId::from_uuid_text(request.delivery_id) else {
            return Opening::Refused(format!("unknown task delivery {}", request.delivery_id));
        };
        // Before the status order, as a request does (0019 D13): a status
        // command or a version check may take seconds, and the order holds
        // every agent's status.
        let _checks = self
            .handler
            .check_starts_ahead(request.target, request.task_id);
        let _turn = self
            .services
            .status_order
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.services.stopping.load(Ordering::SeqCst) {
            return Opening::Refused(STOPPING.to_owned());
        }
        // The checks and the wait for the order may have taken seconds, and
        // the start below ends the target's run.
        if !may_still_open() {
            return Opening::NotNow;
        }
        let _actor = TaskSessionStores::sender_scope(request.sender);
        self.services.pending_apply.apply(request.target);
        drop(take_recorded_events());
        let opening = self.handler.handle(&TaskSessionRequest {
            target: request.target,
            sender: request.sender,
            task_id: request.task_id,
            task_name: request.task_name,
            delivery_id,
            run_had_no_input: self.services.person_input.had_no_typing(request.target),
            retry_after: request.retry_after,
        });
        match opening {
            Ok(TaskSessionOpening::Opened(opened)) => {
                // Under the status order, so no exit of the run is judged before.
                self.services
                    .pending_retries
                    .task_waits_for(request.target, opened.run.id);
                self.publish_open(request.target, None);
                self.keep_name_step(request.target, &opened, request.sender);
                Opening::Opened(opened_for_delivery(&opened, request.sender))
            }
            Ok(TaskSessionOpening::StartFailed(reason)) => {
                self.publish_open(request.target, Some(&reason));
                Opening::StartFailed(reason)
            }
            Err(error) => {
                if matches!(error, ApplicationError::Storage { .. }) {
                    self.stores.report(&error.to_string());
                }
                self.publish_open(request.target, None);
                Opening::Refused(error.to_string())
            }
        }
    }

    fn holds(&self, target: AgentId, opened: &OpenedTaskSession) -> Result<bool, String> {
        // A task run is never started again without the options: its task
        // goes back to the sender, who sends it to the next run (0057 D11).
        let options_refused = self
            .handler
            .launcher()
            .hook_options()
            .skip_of(target)
            .is_some_and(|skip| skip.run.as_uuid_text() == opened.run_id);
        if options_refused {
            return Err(OPTIONS_REFUSED_TASK.to_owned());
        }
        let unreadable = |error: &dyn std::fmt::Display| {
            let reason = format!("the target's run could not be read: {error}");
            self.stores.report(&reason);
            reason
        };
        let agent = self
            .stores
            .agents
            .find(target)
            .map_err(|e| unreadable(&e))?;
        if !agent.is_some_and(|agent| agent.status.is_running()) {
            return Ok(false);
        }
        let run = self
            .stores
            .sessions
            .latest_for_agent(target)
            .map_err(|e| unreadable(&e))?;
        Ok(run.is_some_and(|run| run.ended_at.is_none() && run.id.as_uuid_text() == opened.run_id))
    }

    /// When a person's input reached the run first, its CLI session may
    /// exist already: the tracking keeps it, so the id is not lost (US4
    /// scenario 5).
    fn before_submit(&self, target: AgentId, opened: &OpenedTaskSession) {
        if !self.services.person_input.had_no_typing(target) {
            return;
        }
        if let Some(run_id) = SessionId::from_uuid_text(&opened.run_id) {
            self.handler.launcher().before_submit(target, run_id);
        }
    }

    fn submitted(&self, target: AgentId, opened: &OpenedTaskSession, task_text: &str) {
        self.stop_waiting(target, opened);
        let (Some(task_session_id), Some(run_id)) = (
            TaskSessionId::from_uuid_text(&opened.task_session_id),
            SessionId::from_uuid_text(&opened.run_id),
        ) else {
            return;
        };
        let now = self.stores.clock.now();
        self.stores
            .change_task_session(task_session_id, |task_session| {
                task_session.last_text = Some(task_text.to_owned());
                task_session.last_used_at = now;
                task_session.submitted_at.get_or_insert(now);
            });
        if let Some(step) = self.take_title_step(target, task_session_id) {
            self.run_title_step(target, step);
        }
        let id_after_submit = IdAfterSubmit {
            stores: self.stores.clone(),
            sender: opened.sender,
            target,
            task_session_id,
        };
        // A CLI that fixed its id at the start holds no tracking (A1, A7).
        self.services
            .name_checks
            .start_time_limit(target, task_session_id);
        let _ = self.handler.launcher().follow_after_submit(
            target,
            run_id,
            Box::new(move |tracked| id_after_submit.settle(tracked)),
        );
    }

    fn abandoned(&self, target: AgentId, opened: &OpenedTaskSession) {
        self.stop_waiting(target, opened);
        self.release_waits(target, opened);
    }
}

/// The open task session as the hierarchy's submit step needs it.
fn opened_for_delivery(opened: &AgentOpened, sender: AgentId) -> OpenedTaskSession {
    OpenedTaskSession {
        task_session_id: opened.task_session.id.as_uuid_text(),
        sender,
        run_id: opened.run.id.as_uuid_text(),
        input_before_task: input_before_task(opened),
    }
}

/// The startup prompt and an empty line before the task in a new run; an
/// empty line after the startup prompt that already waits in the input line
/// of a run without input, which is always a new session; nothing in a
/// reopened or current session (D5, D7).
fn input_before_task(opened: &AgentOpened) -> String {
    match (
        opened.opened_in,
        opened.run.additions_snapshot.startup_prompt(),
    ) {
        (OpenedIn::NewRun, Some(prompt)) => format!("{prompt}{PROMPT_SEPARATOR}"),
        (OpenedIn::RunsOwnSession, Some(_)) => PROMPT_SEPARATOR.to_owned(),
        _ => String::new(),
    }
}

/// Stores the CLI session id that a task run's tracking finds after the
/// submit, or lists the task session as "cannot be reopened" with the reason
/// in both action records (amendment A1).
pub(super) struct IdAfterSubmit {
    pub(super) stores: TaskSessionStores,
    pub(super) sender: AgentId,
    pub(super) target: AgentId,
    pub(super) task_session_id: TaskSessionId,
}

impl IdAfterSubmit {
    pub(super) fn settle(self, tracked: TrackedSession) {
        match tracked {
            TrackedSession::Found(cli_session_id) => self.keep_id(&cli_session_id),
            TrackedSession::Unmatched(reason) => self.cannot_reopen(&reason),
        }
    }

    fn keep_id(&self, cli_session_id: &str) {
        // The launcher's tracking already stored the id on the run row.
        self.stores
            .change_task_session(self.task_session_id, |task_session| {
                task_session.cli_session_id = Some(cli_session_id.to_owned());
            });
    }

    fn cannot_reopen(&self, reason: &str) {
        let Some(task_session) =
            self.stores
                .change_task_session(self.task_session_id, |task_session| {
                    task_session.can_reopen = false;
                })
        else {
            return;
        };
        let detail = format!(
            "task {}: session \"{}\" cannot be reopened: {ID_NOT_FOUND}",
            task_session.task_id, task_session.session_name
        );
        self.stores.record(
            self.sender,
            &[self.sender, self.target],
            AgentAction::TaskSessionOpened,
            Some(reason),
            &detail,
        );
    }
}

#[cfg(test)]
#[path = "task_session_opener.tests.rs"]
mod tests;
