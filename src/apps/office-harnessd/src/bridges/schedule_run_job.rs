// SPDX-License-Identifier: AGPL-3.0-or-later

//! One run of a schedule, from the open run row to its result (0025/FR-007 to
//! FR-011): the target's state, the hold check, the wake, the queue, and the
//! record of what happened.

use std::time::Duration;

use agent_application::common::actor_scope::ActorScope;
use agent_application::common::models::AgentAction;
use agent_domain::enums::AgentStatus;
use hierarchy_application::HierarchyApplicationError;
use hierarchy_application::commands::send_directive::{
    DirectiveOutcome, ScheduledDirective, ScheduledQueue,
};
use kernel::{Actor, AgentId};
use schedule_application::common::errors::ScheduleApplicationError;
use schedule_application::common::models::{RunId, RunOutcome, RunResult};
use schedule_application::services::SETTLED_AT_START_REASON;
use schedule_domain::{LastTemp, Schedule, Target};
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use super::{
    Claim, GOING_TO_SLEEP_LIMIT, GOING_TO_SLEEP_POLL, ScheduleBridge, WakeCause, WakeTicket,
    lasting_agent, memory_scope_of, take_recorded_events,
};
use crate::server::WakeResult;

const STILL_GOING_TO_SLEEP: &str = "still going to sleep";
const WAKE_DID_NOT_END: &str = "the wake did not end in time";
const NOT_SHOWN_AT_INPUT_LINE: &str = "the text did not show at the input line";
const INTERRUPTED_BEFORE_ENTER: &str = "a person pressed Ctrl+C before the Enter";
const TARGET_GONE_REASON: &str = "the target no longer exists";
const FELL_ASLEEP_BEFORE_QUEUE: &str = "the agent fell asleep before the directive was queued";

/// What a run did, before it is written to the history.
pub(super) struct Ended {
    pub(super) result: RunResult,
    pub(super) reason: Option<String>,
    pub(super) queue_entry: Option<String>,
    /// The run needs no notification of its own: a hold refused it (the person
    /// set the hold), or the office switched the schedule off and told the
    /// person then.
    pub(super) needs_no_notice: bool,
    /// The temp that a run of a new-temp schedule created, if it got so far.
    pub(super) temp: Option<LastTemp>,
}

impl Ended {
    fn with_reason(result: RunResult, reason: impl Into<String>) -> Self {
        Self {
            result,
            reason: Some(reason.into()),
            queue_entry: None,
            needs_no_notice: false,
            temp: None,
        }
    }

    pub(super) fn skipped(reason: impl Into<String>) -> Self {
        Self::with_reason(RunResult::Skipped, reason)
    }

    pub(super) fn failed(reason: impl Into<String>) -> Self {
        Self::with_reason(RunResult::Failed, reason)
    }

    pub(super) fn refused_by_hold(reason: String) -> Self {
        Self {
            needs_no_notice: true,
            ..Self::with_reason(RunResult::Refused, reason)
        }
    }

    /// The run was not made because the office switched the schedule off.
    pub(super) fn switched_off(reason: &'static str) -> Self {
        Self {
            needs_no_notice: true,
            ..Self::skipped(reason)
        }
    }

    pub(super) fn submitted() -> Self {
        Self {
            result: RunResult::Submitted,
            reason: None,
            queue_entry: None,
            needs_no_notice: false,
            temp: None,
        }
    }

    fn waiting(position: usize) -> Self {
        Self {
            queue_entry: Some(position.to_string()),
            ..Self::with_reason(RunResult::Waiting, format!("place {position} in the queue"))
        }
    }
}

/// What the queue did with the directive of a run that queued for an agent.
struct Queued {
    ended: Ended,
    /// The entry waits for a wake that the run has to claim now that the entry
    /// is in the queue (0059/D9).
    waits_for_wake: bool,
}

/// What the run finds when it looks at its target.
enum TargetState {
    Gone,
    NotRunning(String),
    /// A target that is going to sleep, with no wake of it yet.
    GoingToSleep,
    /// Asleep, or woken now: a wake decides the target.
    Asleep,
    Running,
    Unreadable(String),
}

impl ScheduleBridge {
    /// Runs the open run to its result and writes the result. The run keeps
    /// the values of the schedule it started with (edge case: an edit while
    /// the run waits).
    pub(super) async fn drive(&self, schedule: &Schedule, run: RunId) {
        let mut stopping = self.parts.stopping.clone();
        let ended = tokio::select! {
            ended = self.walk(schedule, run) => ended,
            _ = stopping.wait_for(|stopped| *stopped) => Ended::failed(SETTLED_AT_START_REASON),
        };
        let owned = schedule.clone();
        let concluded = self
            .blocking(move |bridge| bridge.conclude(&owned, run, &ended))
            .await;
        if let Err(message) = concluded {
            self.parts.log.error(&message);
        }
    }

    pub(super) async fn blocking<T, F>(&self, work: F) -> Result<T, String>
    where
        F: FnOnce(&Self) -> T + Send + 'static,
        T: Send + 'static,
    {
        let bridge = self.clone();
        spawn_blocking(move || work(&bridge))
            .await
            .map_err(|error| format!("the run task failed: {error}"))
    }

    /// The check of the maker of an agent-made schedule, then the run of the
    /// schedule's kind: an agent schedule follows its target,
    /// a new-temp schedule makes its temp (`temp_run_job.rs`).
    async fn walk(&self, schedule: &Schedule, run: RunId) -> Ended {
        if let Some(ended) = self.recheck_maker(schedule).await {
            return ended;
        }
        match &schedule.target {
            Target::Agent(target) => self.walk_agent(schedule, run, *target).await,
            Target::NewTemp(template) => self.run_new_temp(schedule, template, run).await,
        }
    }

    /// Follows the target's state to a result: skip, wait for sleep, wake, or
    /// queue.
    async fn walk_agent(&self, schedule: &Schedule, run: RunId, target: AgentId) -> Ended {
        if let Some(ended) = self.held_at_start(target).await {
            return ended;
        }
        let mut waited = Duration::ZERO;
        loop {
            let state = match self
                .blocking(move |bridge| bridge.target_state(target))
                .await
            {
                Ok(state) => state,
                Err(message) => return Ended::failed(message),
            };
            match state {
                TargetState::Gone => return self.target_gone(schedule, target).await,
                TargetState::NotRunning(status) => return Ended::skipped(status),
                TargetState::Unreadable(message) => return Ended::failed(message),
                TargetState::Running => {
                    if let Some(ended) = self.queue_for_agent(schedule, run, target, false).await {
                        return ended;
                    }
                }
                TargetState::Asleep => {
                    if let Some(ended) = self.wake_then_queue(schedule, run, target).await {
                        return ended;
                    }
                }
                TargetState::GoingToSleep if waited >= GOING_TO_SLEEP_LIMIT => {
                    return Ended::failed(STILL_GOING_TO_SLEEP);
                }
                TargetState::GoingToSleep => {
                    sleep(GOING_TO_SLEEP_POLL).await;
                    waited += GOING_TO_SLEEP_POLL;
                }
            }
        }
    }

    /// The hold check when the run starts (0025/FR-007): a hold refuses the
    /// run with the hold as reason, whatever state the target is in, so a
    /// stopped or deleted target under a hold is no skip.
    async fn held_at_start(&self, target: AgentId) -> Option<Ended> {
        let refusal = self
            .blocking(move |bridge| bridge.hold_refusal(target))
            .await
            .and_then(|refusal| refusal);
        match refusal {
            Ok(Some(reason)) => Some(Ended::refused_by_hold(reason)),
            Ok(None) => None,
            Err(message) => Some(Ended::failed(message)),
        }
    }

    fn target_state(&self, target: AgentId) -> TargetState {
        match self.parts.agents.find(target) {
            Err(error) => TargetState::Unreadable(error.to_string()),
            Ok(None) => TargetState::Gone,
            Ok(Some(agent)) => match agent.status {
                AgentStatus::Stopped
                | AgentStatus::Exited
                | AgentStatus::Failed
                | AgentStatus::Interrupted => TargetState::NotRunning(agent.status.to_string()),
                AgentStatus::Asleep => TargetState::Asleep,
                AgentStatus::Starting | AgentStatus::Working | AgentStatus::WaitingForInput
                    if self.parts.resume.book.stage(target).is_some() =>
                {
                    TargetState::Asleep
                }
                AgentStatus::Starting | AgentStatus::Working | AgentStatus::WaitingForInput
                    if self.parts.sleeping.contains(target) =>
                {
                    TargetState::GoingToSleep
                }
                AgentStatus::Starting | AgentStatus::Working | AgentStatus::WaitingForInput => {
                    TargetState::Running
                }
            },
        }
    }

    /// The pre-run existence check (D13): a missed removal hook cannot make a
    /// run against a missing agent.
    async fn target_gone(&self, schedule: &Schedule, target: AgentId) -> Ended {
        let id = schedule.id;
        let switched = self
            .blocking(move |bridge| {
                let _locked = bridge.lock_schedules();
                let current = bridge.parts.store.get(id).ok().flatten();
                if let Some(current) =
                    current.filter(|current| current.target == Target::Agent(target))
                {
                    bridge.switch_off_for_removed_target(&current);
                }
            })
            .await;
        if let Err(message) = switched {
            self.parts.log.error(&message);
        }
        Ended::skipped(TARGET_GONE_REASON)
    }

    /// An asleep target: the hold first, then the wake as the schedule, or the
    /// wake that runs (FR-010). `None` when the target ran again by the time the
    /// directive was queued and fell asleep once more: the run looks again.
    async fn wake_then_queue(
        &self,
        schedule: &Schedule,
        run: RunId,
        target: AgentId,
    ) -> Option<Ended> {
        let owned = schedule.clone();
        let stopped = self
            .blocking(move |bridge| bridge.ended_before_side_effect(&owned, target))
            .await
            .unwrap_or_else(|message| Some(Ended::failed(message)));
        if stopped.is_some() {
            return stopped;
        }
        let claim = self
            .parts
            .resume
            .book
            .claim(target, WakeCause::Schedule(schedule.id))
            .await;
        match claim {
            Claim::Started(ticket) => {
                self.wake_then_queue_after(schedule, run, target, ticket)
                    .await
            }
            // The wake that runs serves this run too: the entry goes in first
            // and the claim after it, so no wake can end between them with
            // the entry unseen.
            Claim::Joined { .. } => self.queue_for_agent(schedule, run, target, true).await,
        }
    }

    /// The run's own wake, as the schedule, then the directive when the agent
    /// runs again.
    async fn wake_then_queue_after(
        &self,
        schedule: &Schedule,
        run: RunId,
        target: AgentId,
        ticket: WakeTicket,
    ) -> Option<Ended> {
        match self.wake_as_schedule(schedule, target, ticket).await {
            WakeResult::Continued | WakeResult::NewSession => {
                self.queue_for_agent(schedule, run, target, false).await
            }
            WakeResult::Held(reason) | WakeResult::NotContinued(reason) => {
                Some(Ended::failed(reason))
            }
            WakeResult::Refused(reason) => {
                Some(self.queue_if_running(schedule, run, target, reason).await)
            }
            WakeResult::Unfinished => Some(
                self.queue_if_running(schedule, run, target, WAKE_DID_NOT_END.to_owned())
                    .await,
            ),
        }
    }

    /// Wakes the target for the schedule and waits for the end of the wake.
    async fn wake_as_schedule(
        &self,
        schedule: &Schedule,
        target: AgentId,
        ticket: WakeTicket,
    ) -> WakeResult {
        let resume = &self.parts.resume;
        match resume
            .wake_and_wait(target, Actor::Schedule(schedule.id), ticket)
            .await
        {
            Ok(result) => result,
            Err(refused) => WakeResult::Refused(resume.end_refused_wake(refused).await.reason),
        }
    }

    /// `claim_after_push` on a task of its own: the run reads `waiting` at
    /// once, and its final result comes from its entry while the wake runs.
    fn claim_after_push_detached(&self, schedule: &Schedule, target: AgentId) {
        let bridge = self.clone();
        let schedule = schedule.clone();
        tokio::spawn(async move { bridge.claim_after_push(&schedule, target).await });
    }

    /// The directive waits in the queue for a wake that this run claims now:
    /// it joins the wake that runs, or, when that one ended without seeing the
    /// entry, starts its own wake and leaves the result to the entry
    /// (0059/D9).
    async fn claim_after_push(&self, schedule: &Schedule, target: AgentId) {
        let claim = self
            .parts
            .resume
            .book
            .claim(target, WakeCause::Schedule(schedule.id))
            .await;
        if let Claim::Started(ticket) = claim {
            self.wake_as_schedule(schedule, target, ticket).await;
        }
    }

    /// The wake gave no answer of its own: another run may have woken the
    /// target first, or the answer was lost. A target that runs now takes the
    /// directive in the queue; any other state fails with `reason`.
    async fn queue_if_running(
        &self,
        schedule: &Schedule,
        run: RunId,
        target: AgentId,
        reason: String,
    ) -> Ended {
        let state = self
            .blocking(move |bridge| bridge.target_state(target))
            .await;
        match state {
            Ok(TargetState::Running) => self
                .queue_for_agent(schedule, run, target, false)
                .await
                .unwrap_or_else(|| Ended::failed(reason)),
            Ok(_) | Err(_) => Ended::failed(reason),
        }
    }

    /// The objective of a new temp, which is never asleep.
    pub(super) async fn queue(&self, schedule: &Schedule, run: RunId, target: AgentId) -> Ended {
        self.queue_for_agent(schedule, run, target, false)
            .await
            .unwrap_or_else(|| Ended::skipped(FELL_ASLEEP_BEFORE_QUEUE))
    }

    /// Queues the directive of the run. `joined` says the run holds a claim on
    /// the wake of an asleep target. `None` when the target fell asleep before
    /// the push and the run holds no claim, so nothing was pushed.
    async fn queue_for_agent(
        &self,
        schedule: &Schedule,
        run: RunId,
        target: AgentId,
        joined: bool,
    ) -> Option<Ended> {
        let owned = schedule.clone();
        let queued = self
            .blocking(move |bridge| bridge.queue_blocking(&owned, run, target, joined))
            .await;
        match queued {
            Err(message) => Some(Ended::failed(message)),
            Ok(None) => None,
            Ok(Some(Queued {
                ended,
                waits_for_wake: false,
            })) => Some(ended),
            Ok(Some(Queued {
                ended,
                waits_for_wake: true,
            })) => {
                self.claim_after_push_detached(schedule, target);
                Some(ended)
            }
        }
    }

    /// The reason a hold refuses a run on the target now, from the tree as it
    /// is now (FR-007). A tree that cannot be read is an error, not "no
    /// hold": the run fails before it wakes or queues anything.
    pub(super) fn hold_refusal(&self, target: AgentId) -> Result<Option<String>, String> {
        match self.parts.tree.store_snapshot() {
            Ok(rows) => Ok(self.parts.holds.scheduled_refusal(target, &rows)),
            Err(error) => {
                let message = format!("the hold check cannot read the tree: {error}");
                self.parts.log.error(&format!("a schedule run: {message}"));
                Err(message)
            }
        }
    }

    /// What ends a run right before it wakes or queues anything: the maker
    /// lost standing since the run began (FR-009), or a hold refuses the
    /// target. `None` lets the run go on.
    fn ended_before_side_effect(&self, schedule: &Schedule, target: AgentId) -> Option<Ended> {
        if let Some(ended) = self.maker_ended(schedule) {
            return Some(ended);
        }
        match self.hold_refusal(target) {
            Ok(Some(reason)) => Some(Ended::refused_by_hold(reason)),
            Ok(None) => None,
            Err(message) => Some(Ended::failed(message)),
        }
    }

    /// The hold check at the start, then the queue, which checks again and
    /// takes the slot of the schedule window.
    fn queue_blocking(
        &self,
        schedule: &Schedule,
        run: RunId,
        target: AgentId,
        joined: bool,
    ) -> Option<Queued> {
        if let Some(ended) = self.ended_before_side_effect(schedule, target) {
            return Some(Queued {
                ended,
                waits_for_wake: false,
            });
        }
        let directive = ScheduledDirective {
            schedule: schedule.id,
            schedule_name: schedule.name.clone(),
            target,
            text: schedule.text.clone(),
            run_id: run.0,
        };
        if let Some(scope) = &schedule.reviewed_scope {
            let opened = self
                .parts
                .reviews
                .open_for_run(&memory_scope_of(scope), target, run.0);
            if let Err(reason) = opened {
                return Some(Queued {
                    ended: Ended::skipped(reason),
                    waits_for_wake: false,
                });
            }
        }
        // Registered first: the delivery thread may settle the entry before
        // this call returns.
        self.register_waiting(run, schedule, target);
        let outcome = {
            let _actor = ActorScope::enter_labeled(Actor::Schedule(schedule.id), &*schedule.name);
            drop(take_recorded_events());
            let outcome = match schedule.target {
                Target::Agent(_) => self.parts.directives.queue_scheduled(&directive, joined),
                Target::NewTemp(_) => self
                    .parts
                    .directives
                    .queue_scheduled_objective(&directive)
                    .map(ScheduledQueue::Outcome),
            };
            for event in take_recorded_events() {
                self.parts.events.publish(&event);
            }
            outcome
        };
        let (ended, waits_for_wake) = match outcome {
            Ok(ScheduledQueue::Outcome(DirectiveOutcome::Submitted)) => (Ended::submitted(), false),
            Ok(ScheduledQueue::Outcome(DirectiveOutcome::Waiting { position })) => {
                (Ended::waiting(position), false)
            }
            Ok(ScheduledQueue::Outcome(DirectiveOutcome::WaitingForWake { position })) => {
                (Ended::waiting(position), true)
            }
            Ok(ScheduledQueue::Outcome(DirectiveOutcome::Unsubmitted)) => (
                Ended::with_reason(RunResult::Unsubmitted, NOT_SHOWN_AT_INPUT_LINE),
                false,
            ),
            Ok(ScheduledQueue::Outcome(DirectiveOutcome::Interrupted)) => (
                Ended::with_reason(RunResult::Unsubmitted, INTERRUPTED_BEFORE_ENTER),
                false,
            ),
            Ok(ScheduledQueue::Asleep) => {
                self.forget_waiting(run);
                self.parts.reviews.run_failed(run.0);
                return None;
            }
            Err(error) => (self.ended_by(&error, target), false),
        };
        if ended.result != RunResult::Waiting {
            self.forget_waiting(run);
        }
        match ended.result {
            RunResult::Waiting => {}
            RunResult::Submitted => self.parts.reviews.run_given(run.0),
            _ => self.parts.reviews.run_failed(run.0),
        }
        Some(Queued {
            ended,
            waits_for_wake,
        })
    }

    fn ended_by(&self, error: &HierarchyApplicationError, target: AgentId) -> Ended {
        match error {
            HierarchyApplicationError::Refused(reason) => Ended {
                needs_no_notice: matches!(self.hold_refusal(target), Ok(Some(_))),
                ..Ended::with_reason(RunResult::Refused, reason.clone())
            },
            HierarchyApplicationError::Invalid(_) => Ended::skipped(error.to_string()),
            other => Ended::failed(other.to_string()),
        }
    }

    /// Writes the result: the history row, the action record entry, the
    /// notification, and the flag (FR-009, FR-011, FR-012).
    fn conclude(&self, schedule: &Schedule, run: RunId, ended: &Ended) {
        let outcome = RunOutcome {
            result: ended.result,
            reason: ended.reason.clone(),
            queue_entry: ended.queue_entry.clone(),
        };
        match self.book.settle(run, &outcome) {
            // The delivery thread settled a waiting directive first.
            Err(ScheduleApplicationError::RunSettled(_)) => return,
            // A schedule deleted while its run went on has no row to settle;
            // the run still leaves its entry in the target's record.
            Ok(()) | Err(ScheduleApplicationError::NotFound(_)) => {}
            Err(error) => self.report_storage(&error),
        }
        self.record_result(schedule, ended);
        let _locked = self.lock_schedules();
        if ended.needs_no_notice {
            self.publish_changed(schedule.id);
        } else {
            self.after_result(
                schedule.id,
                ended.result,
                ended.reason.as_deref(),
                ended.temp.as_ref(),
            );
        }
    }

    /// The agent whose record holds the entry of the run: the agent target,
    /// the temp that the run created while it still exists, or else the
    /// parent of a new-temp schedule (0034 A10).
    fn entry_agent(&self, schedule: &Schedule, ended: &Ended) -> AgentId {
        let created = ended
            .temp
            .as_ref()
            .filter(|temp| matches!(self.parts.agents.find(temp.id), Ok(Some(_))));
        created.map_or_else(|| lasting_agent(schedule), |temp| temp.id)
    }

    /// The entry of the run in the target's record. An unsubmitted or a
    /// withdrawn directive was recorded by the queue, once; a waiting one is
    /// recorded when it ends.
    fn record_result(&self, schedule: &Schedule, ended: &Ended) {
        let reason = ended.reason.as_deref();
        let agent = self.entry_agent(schedule, ended);
        match ended.result {
            RunResult::Submitted => {
                self.record_entry(schedule, agent, AgentAction::Directive, None);
            }
            RunResult::Refused => self.record_entry(schedule, agent, AgentAction::Refused, reason),
            RunResult::Skipped | RunResult::Failed => {
                self.record_entry(schedule, agent, AgentAction::Directive, reason);
            }
            RunResult::Waiting
            | RunResult::Unsubmitted
            | RunResult::Withdrawn
            | RunResult::Missed => {}
        }
    }
}
