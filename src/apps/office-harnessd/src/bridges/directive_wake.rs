// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wake that a directive or a report to an asleep receiver starts
//! (0059/D7), and the settle step that every wake with waiting entries ends in
//! (0059/D8). The queue decides what each step does to the entries, in one
//! step under its lock; this module claims the wake in the wake book, follows
//! the receiver to `asleep`, starts the continue, and records and publishes
//! what happened.

use std::sync::{Arc, OnceLock, Weak};

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::models::AgentAction;
use agent_domain::enums::AgentStatus;
use hierarchy_application::common::ports::{
    EntryWakeCause, ReceiverWakes, SettleScope as QueueSettleScope, SweepEnd, WakeActor, WakeMarks,
};
use hierarchy_application::{SendDirectiveHandler, TreeQuery};
use kernel::{Actor, AgentId};
use tokio::runtime::Handle;
use tokio::task::spawn_blocking;
use tokio::time::sleep;
use wire::ErrorCode;

use super::{
    Claim, ENDING_MESSAGE, GOING_TO_SLEEP_LIMIT, GOING_TO_SLEEP_POLL, ScheduleLabels, SettleKind,
    SettleMark, SettleScope, SleepingAgents, WakeCause, WakeSettler, WakeStage, WakeTicket,
    take_recorded_events,
};
use crate::bootstrap::StorageAlerts;
use crate::server::{EventHub, Flow, RefusedWake, ResumeContext, ResumeResult};

/// The detail of a wake that serves a scheduled directive only.
const SCHEDULED_WAKE: &str = "a scheduled directive";

/// The detail of a wake that no entry names any more.
const WAKE_ON_DIRECTIVE: &str = "a wake on directive";

/// What the entry of a wake that never started says after its detail.
const NOT_CONTINUED_SEPARATOR: &str = "; not continued: ";

/// How the sender of a directive is named in a wake entry.
const DIRECTIVE_FROM: &str = "a directive from";

/// How the sender of a report is named in a wake entry.
const REPORT_FROM: &str = "a report from";

/// The words before the sender in the entry of the person who joined a wake.
const JOINED_THE_WAKE_OF: &str = "joined the wake of";

/// Writes the wake entries of the action record that the wake does not get
/// from the agent module, and publishes them.
#[derive(Clone)]
pub struct WakeRecorder {
    pub journal: ActionJournal,
    pub events: EventHub,
    pub alerts: StorageAlerts,
    pub labels: ScheduleLabels,
}

impl WakeRecorder {
    /// One `wake` entry in the agent's record with `actor` as its actor.
    fn record(&self, agent_id: AgentId, actor: &WakeActor, detail: &str) {
        let (actor, label) = self.actor_of(actor);
        drop(take_recorded_events());
        {
            let _scope = match label {
                Some(label) => ActorScope::enter_labeled(actor, label),
                None => ActorScope::enter(actor),
            };
            if let Err(error) =
                self.journal
                    .record_detailed(agent_id, AgentAction::Wake, None, Some(detail))
            {
                self.alerts
                    .report_disk_failure(&format!("the action record failed: {error}"));
            }
        }
        for event in take_recorded_events() {
            self.events.publish(&event);
        }
    }

    /// The entry of the person who made a wake on directive the person's.
    pub(crate) fn record_join(&self, agent_id: AgentId, cause: &WakeCause) {
        if let Some(detail) = join_detail(cause) {
            self.record(agent_id, &WakeActor::Person, &detail);
        }
    }

    fn actor_of(&self, actor: &WakeActor) -> (Actor, Option<Arc<str>>) {
        match actor {
            WakeActor::Sender { id, .. } => (Actor::Agent(*id), None),
            WakeActor::Schedule(schedule) => {
                (Actor::Schedule(*schedule), self.labels.get(*schedule))
            }
            WakeActor::Person => (Actor::User, None),
            WakeActor::Office => (Actor::Office, None),
        }
    }
}

/// The marks of one wake that a queue step calls inside its lock, over the
/// wake book. A step that may end the wake with no entry left owns the ticket.
pub(super) struct StepMarks {
    mark: SettleMark,
    ticket: Option<WakeTicket>,
    /// This step made the wake the person's, so the join is recorded.
    joined_now: bool,
}

impl StepMarks {
    fn borrowing(mark: &SettleMark) -> Self {
        Self {
            mark: mark.clone(),
            ticket: None,
            joined_now: false,
        }
    }

    pub(super) fn owning(ticket: WakeTicket, kind: SettleKind) -> Self {
        Self {
            mark: SettleMark::new(&ticket, kind),
            ticket: Some(ticket),
            joined_now: false,
        }
    }

    /// The ticket, unless a step finished the wake.
    pub(super) fn into_ticket(self) -> Option<WakeTicket> {
        self.ticket
    }
}

impl WakeMarks for StepMarks {
    fn settle(&mut self) -> bool {
        self.mark.settle()
    }

    fn person_entry(&mut self) {
        self.joined_now |= self.mark.person_entry();
    }

    /// A wake that the person joined stays, even with no entry waiting: the
    /// press asked to wake the agent.
    fn finish(&mut self) {
        if self.mark.person_joined_directive_wake() {
            return;
        }
        if let Some(ticket) = self.ticket.take() {
            ticket.finish(None);
        }
    }
}

/// The settle step over the real queue (0059/D8): the queue removes the
/// entries of the wake under its lock, and a person entry that it finds makes
/// the join of the person's wake, which is recorded here.
pub struct DirectiveWakeSettler {
    handler: Weak<SendDirectiveHandler>,
    recorder: WakeRecorder,
}

impl DirectiveWakeSettler {
    /// The queue is held weakly: the queue owns the wakes, which own this.
    #[must_use]
    pub fn new(handler: &Arc<SendDirectiveHandler>, recorder: WakeRecorder) -> Self {
        Self {
            handler: Arc::downgrade(handler),
            recorder,
        }
    }
}

impl WakeSettler for DirectiveWakeSettler {
    fn settle(
        &self,
        agent_id: AgentId,
        reason: &str,
        scope: SettleScope,
        mark: &SettleMark,
    ) -> bool {
        // A queue that is gone has no entry to take: the wake only ends.
        let Some(handler) = self.handler.upgrade() else {
            return mark.settle();
        };
        let mut marks = StepMarks::borrowing(mark);
        let took = handler.settle_wake(agent_id, reason, queue_scope(scope), &mut marks);
        if marks.joined_now {
            self.recorder.record_join(agent_id, mark.cause());
        }
        took
    }
}

/// What the runner needs once the server is built.
pub struct DirectiveWakeServices<'a> {
    pub resume: ResumeContext,
    pub handler: &'a Arc<SendDirectiveHandler>,
    pub tree: Arc<TreeQuery>,
    pub sleeping: SleepingAgents,
    pub recorder: WakeRecorder,
}

/// Wakes a receiver for each entry that waits for a wake. The queue is built
/// before the services that wake, so the runner joins last.
#[derive(Clone, Default)]
pub struct DirectiveWakes {
    runner: Arc<OnceLock<Arc<Runner>>>,
}

impl DirectiveWakes {
    pub fn connect(&self, services: DirectiveWakeServices<'_>) {
        let runner = Runner {
            resume: services.resume,
            handler: Arc::downgrade(services.handler),
            tree: services.tree,
            sleeping: services.sleeping,
            recorder: services.recorder,
            runtime: Handle::current(),
        };
        // The server connects once; a second call has nothing to change.
        let _ = self.runner.set(Arc::new(runner));
    }
}

impl ReceiverWakes for DirectiveWakes {
    /// Before the server is connected nothing wakes: an entry then waits for
    /// its 10 minutes, as for any receiver that is not running.
    fn wake_for(&self, receiver: AgentId, cause: EntryWakeCause) {
        let Some(runner) = self.runner.get().map(Arc::clone) else {
            return;
        };
        let task = Arc::clone(&runner);
        runner
            .runtime
            .spawn(async move { task.run(receiver, cause).await });
    }
}

struct Runner {
    resume: ResumeContext,
    handler: Weak<SendDirectiveHandler>,
    tree: Arc<TreeQuery>,
    sleeping: SleepingAgents,
    recorder: WakeRecorder,
    runtime: Handle,
}

/// What the sweep before the start left for the start.
struct StartPlan {
    ticket: WakeTicket,
    actor: WakeActor,
    person_joined: bool,
}

impl Runner {
    /// The steps of 0059/D7. Each step that ends the wake finishes the ticket
    /// and answers `None`.
    async fn run(&self, receiver: AgentId, cause: EntryWakeCause) {
        let wake_cause = self.wake_cause(cause).await;
        let Claim::Started(ticket) = self.resume.book.claim(receiver, wake_cause).await else {
            return;
        };
        let Some(ticket) = self.finish_if_no_entries(receiver, ticket).await else {
            return;
        };
        let Some(ticket) = self.wait_until_asleep(receiver, ticket).await else {
            return;
        };
        let Some(plan) = self.sweep(receiver, ticket).await else {
            return;
        };
        self.start(receiver, plan).await;
    }

    async fn wake_cause(&self, cause: EntryWakeCause) -> WakeCause {
        let (sender, is_report) = match cause {
            EntryWakeCause::Directive { sender, .. } => (sender, false),
            EntryWakeCause::Report { sender, .. } => (sender, true),
        };
        let store = Arc::clone(&self.resume.store);
        let name = self
            .blocking(move || store.find(sender).ok().flatten())
            .await
            .flatten()
            .map_or_else(|| sender.to_string(), |agent| agent.name.to_string());
        if is_report {
            WakeCause::Report {
                sender,
                sender_name: name,
            }
        } else {
            WakeCause::Directive {
                sender,
                sender_name: name,
            }
        }
    }

    /// Step 1: a wake that finds no entry of its wake waiting ends at once,
    /// with no record and no event.
    async fn finish_if_no_entries(
        &self,
        receiver: AgentId,
        ticket: WakeTicket,
    ) -> Option<WakeTicket> {
        let handler = self.handler.upgrade()?;
        let mut marks = StepMarks::owning(ticket, SettleKind::BeginSettle);
        let marks = self
            .blocking(move || {
                handler.finish_if_no_entries(receiver, &mut marks);
                marks
            })
            .await?;
        marks.into_ticket()
    }

    /// Steps 2 and 3: waits for a receiver that goes to sleep, then checks
    /// that it is asleep and says that the wake begins.
    async fn wait_until_asleep(&self, receiver: AgentId, ticket: WakeTicket) -> Option<WakeTicket> {
        let was_going_to_sleep = self.sleeping.contains(receiver);
        if was_going_to_sleep {
            self.resume.book.set_stage(&ticket, WakeStage::GoingToSleep);
            if !self.wait_out_going_to_sleep(receiver).await {
                let announce = self.resume.book.person_joined(&ticket);
                self.end_no_longer_asleep(ticket, announce);
                return None;
            }
        }
        let status = self.status_of(receiver).await;
        if !status.is_some_and(is_asleep_status) {
            // A receiver that stayed awake shows no wake, unless the person
            // joined and a view shows "waking": its entries wait under the
            // delivery conditions.
            let stayed_awake = was_going_to_sleep && status.is_some_and(AgentStatus::is_running);
            let announce = !stayed_awake || self.resume.book.person_joined(&ticket);
            self.end_no_longer_asleep(ticket, announce);
            return None;
        }
        self.resume.book.set_stage(&ticket, WakeStage::Waking);
        self.publish(receiver, &ResumeResult::Waking);
        Some(ticket)
    }

    /// False when the receiver is still going to sleep at the limit of a wait
    /// in the queue.
    async fn wait_out_going_to_sleep(&self, receiver: AgentId) -> bool {
        let mut waited = std::time::Duration::ZERO;
        while self.sleeping.contains(receiver) {
            if waited >= GOING_TO_SLEEP_LIMIT {
                return false;
            }
            sleep(GOING_TO_SLEEP_POLL).await;
            waited += GOING_TO_SLEEP_POLL;
        }
        true
    }

    /// Step 4: the sweep before the start. Gives the plan of the start, or
    /// `None` when the wake ended in the sweep.
    async fn sweep(&self, receiver: AgentId, ticket: WakeTicket) -> Option<StartPlan> {
        let handler = self.handler.upgrade()?;
        if self.resume.book.person_joined(&ticket) {
            let actor = self
                .blocking(move || handler.wake_actor(receiver))
                .await
                .unwrap_or(WakeActor::Person);
            return Some(StartPlan {
                ticket,
                actor,
                person_joined: true,
            });
        }
        let hold = self.receiver_hold(receiver).await;
        let mut marks = StepMarks::borrowing(&SettleMark::new(&ticket, SettleKind::BeginSettle));
        let recorder = self.recorder.clone();
        let cause = ticket.cause().clone();
        let end = self
            .blocking(move || {
                let end = handler.sweep_before_wake(receiver, hold, &mut marks);
                if marks.joined_now {
                    recorder.record_join(receiver, &cause);
                }
                end
            })
            .await?;
        match end {
            SweepEnd::GoOn {
                actor,
                person_joined,
            } => Some(StartPlan {
                ticket,
                actor,
                person_joined,
            }),
            SweepEnd::Settled {
                reason,
                row_two_actor,
            } => {
                self.end_not_continued(receiver, ticket, &row_two_actor, reason)
                    .await;
                None
            }
        }
    }

    /// The reason that a hold covers the receiver now, or `None`.
    async fn receiver_hold(&self, receiver: AgentId) -> Option<String> {
        let tree = Arc::clone(&self.tree);
        let holds = Arc::clone(&self.resume.holds);
        self.blocking(move || {
            let rows = tree.store_snapshot().ok()?;
            holds.scheduled_refusal(receiver, &rows)
        })
        .await
        .flatten()
    }

    /// Steps 5 and 6: the start, and what each refusal of it leads to. The
    /// watch of an accepted start settles or finishes the wake itself.
    async fn start(&self, receiver: AgentId, plan: StartPlan) {
        let StartPlan {
            ticket,
            actor,
            person_joined,
        } = plan;
        // A person who joined after the sweep gets the normal wake too.
        let continue_only = !(person_joined || self.resume.book.person_joined(&ticket));
        let detail = start_detail(&actor);
        let started = self
            .resume
            .wake_directive(
                receiver,
                ticket,
                start_actor(&actor),
                &detail,
                continue_only,
            )
            .await;
        if let Err(refused) = started {
            self.after_refusal(receiver, refused, continue_only, &detail)
                .await;
        }
    }

    /// A first start that the office refused (0059/D7 step 5).
    async fn after_refusal(
        &self,
        receiver: AgentId,
        refused: RefusedWake,
        continue_only: bool,
        detail: &str,
    ) {
        let is_asleep = self.status_of(receiver).await.is_some_and(is_asleep_status);
        match refused_start(&refused, is_asleep, continue_only) {
            RefusedStart::NoLongerAsleep => self.end_no_longer_asleep(refused.ticket, true),
            RefusedStart::ContinueRefused => {
                self.after_continue_refused(receiver, refused, detail).await;
            }
            RefusedStart::Stopping | RefusedStart::DidNotStart => {
                self.resume.end_refused_wake(refused).await;
            }
        }
    }

    /// The agent module found no continuation any more. The wake ends with
    /// the reason, unless the person joined or a person entry waits: that wake
    /// goes on once as a normal wake by the office, which starts a new session
    /// when nothing can be continued (0059/OD-16, F13).
    async fn after_continue_refused(&self, receiver: AgentId, refused: RefusedWake, detail: &str) {
        let RefusedWake { reason, ticket, .. } = refused;
        let settled = self.settle_with_begin(receiver, &reason, &ticket).await;
        let ended = self
            .resume
            .wake_after_refused_continue(receiver, ticket, reason, settled, detail)
            .await;
        if let Err(refused) = ended {
            self.resume.end_refused_wake(refused).await;
        }
    }

    async fn settle_with_begin(
        &self,
        receiver: AgentId,
        reason: &str,
        ticket: &WakeTicket,
    ) -> bool {
        let Some(handler) = self.handler.upgrade() else {
            return false;
        };
        let reason = reason.to_owned();
        let mark = SettleMark::new(ticket, SettleKind::BeginSettle);
        let recorder = self.recorder.clone();
        let cause = ticket.cause().clone();
        self.blocking(move || {
            let mut marks = StepMarks::borrowing(&mark);
            let took = handler.settle_wake(
                receiver,
                &reason,
                queue_scope(SettleScope::DirectiveWake),
                &mut marks,
            );
            if marks.joined_now {
                recorder.record_join(receiver, &cause);
            }
            took
        })
        .await
        .unwrap_or(false)
    }

    /// A wake that ended before its start: its entries are withdrawn, and its
    /// one record is written here because no start was sent (contracts 5 row 2).
    async fn end_not_continued(
        &self,
        receiver: AgentId,
        ticket: WakeTicket,
        actor: &WakeActor,
        reason: String,
    ) {
        let detail = format!("{}{NOT_CONTINUED_SEPARATOR}{reason}", start_detail(actor));
        let recorder = self.recorder.clone();
        let actor = actor.clone();
        self.blocking(move || recorder.record(receiver, &actor, &detail))
            .await;
        self.end_with(receiver, ticket, ResumeResult::NotContinued { reason });
    }

    /// Publishes the final result and ends the wake with it.
    fn end_with(&self, receiver: AgentId, ticket: WakeTicket, result: ResumeResult) {
        self.publish(receiver, &result);
        ticket.finish(Some(result));
    }

    /// The receiver is awake or gone, so no wake is left to make (0059/OD-11).
    /// `announce` says whether a view may be showing the wake.
    fn end_no_longer_asleep(&self, ticket: WakeTicket, announce: bool) {
        if announce {
            self.end_with(ticket.agent_id(), ticket, ResumeResult::NoLongerAsleep);
        } else {
            ticket.finish(None);
        }
    }

    fn publish(&self, receiver: AgentId, result: &ResumeResult) {
        self.resume
            .events
            .publish(&result.event(Flow::DirectiveWake, receiver));
    }

    async fn status_of(&self, receiver: AgentId) -> Option<AgentStatus> {
        let store = Arc::clone(&self.resume.store);
        self.blocking(move || store.find(receiver).ok().flatten())
            .await
            .flatten()
            .map(|agent| agent.status)
    }

    /// Runs `work` where it may block. A task that failed is logged and answers
    /// `None`, so the wake ends instead of waiting for a step that never ran.
    async fn blocking<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        match spawn_blocking(work).await {
            Ok(done) => Some(done),
            Err(error) => {
                self.resume
                    .book
                    .report_error(&format!("a step of a wake on directive failed: {error}"));
                None
            }
        }
    }
}

/// What the office did with a first start that it refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RefusedStart {
    /// The server stops: the wake only ends, and the entries are kept.
    Stopping,
    /// Another route woke the agent, it stopped, or it is an ending temp.
    NoLongerAsleep,
    /// The agent module found no continuation any more.
    ContinueRefused,
    /// Any other refusal while the agent is asleep: the session did not start.
    DidNotStart,
}

fn refused_start(refused: &RefusedWake, is_asleep: bool, continue_only: bool) -> RefusedStart {
    let is_conflict = refused.code == ErrorCode::Conflict;
    if refused.code == ErrorCode::Stopping {
        RefusedStart::Stopping
    } else if !is_asleep || (is_conflict && refused.reason == ENDING_MESSAGE) {
        RefusedStart::NoLongerAsleep
    } else if continue_only && is_conflict {
        RefusedStart::ContinueRefused
    } else {
        RefusedStart::DidNotStart
    }
}

const fn is_asleep_status(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Asleep)
}

fn queue_scope(scope: SettleScope) -> QueueSettleScope {
    match scope {
        SettleScope::DirectiveWake => QueueSettleScope::DirectiveWake,
        SettleScope::HeldWake => QueueSettleScope::HeldWake,
    }
}

fn start_actor(actor: &WakeActor) -> Actor {
    match actor {
        WakeActor::Sender { id, .. } => Actor::Agent(*id),
        WakeActor::Schedule(schedule) => Actor::Schedule(*schedule),
        WakeActor::Person => Actor::User,
        WakeActor::Office => Actor::Office,
    }
}

/// The reason that the entry of the wake gives for its start (contracts 5).
fn start_detail(actor: &WakeActor) -> String {
    match actor {
        WakeActor::Sender {
            name,
            is_report: false,
            ..
        } => format!("{DIRECTIVE_FROM} {name}"),
        WakeActor::Sender {
            name,
            is_report: true,
            ..
        } => format!("{REPORT_FROM} {name}"),
        WakeActor::Schedule(_) => SCHEDULED_WAKE.to_owned(),
        WakeActor::Person | WakeActor::Office => WAKE_ON_DIRECTIVE.to_owned(),
    }
}

/// The reason in the entry of the person who joined a wake on directive, or
/// `None` for a wake that is no wake on directive.
fn join_detail(cause: &WakeCause) -> Option<String> {
    match cause {
        WakeCause::Directive { sender_name, .. } => Some(format!(
            "{JOINED_THE_WAKE_OF} {DIRECTIVE_FROM} {sender_name}"
        )),
        WakeCause::Report { sender_name, .. } => {
            Some(format!("{JOINED_THE_WAKE_OF} {REPORT_FROM} {sender_name}"))
        }
        WakeCause::Person
        | WakeCause::Answer
        | WakeCause::Agent(_)
        | WakeCause::Schedule(_)
        | WakeCause::Office => None,
    }
}

#[cfg(test)]
#[path = "directive_wake.tests.rs"]
mod tests;
