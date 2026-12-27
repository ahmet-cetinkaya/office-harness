// SPDX-License-Identifier: AGPL-3.0-or-later

//! Joins the schedule module to the agents, the holds, the queue, the wake,
//! the action record, and the notifications (0025 D9 to D14). The scheduler
//! task starts runs through it; `schedule_run_job.rs` is the run itself.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::interfaces::{AgentStore, WorktreeManager};
use agent_application::common::models::AgentAction;
use hierarchy_application::common::ports::{ScheduledOutcome, ScheduledOutcomes};
use hierarchy_application::{
    HoldService, TreeQuery, commands::send_directive::SendDirectiveHandler,
};
use hierarchy_domain::TreeRow;
use jiff::tz::TimeZone;
use kernel::{Actor, AgentId, ScheduleId, Timestamp};
use schedule_application::common::errors::ScheduleApplicationError;
use schedule_application::common::interfaces::{
    AgentCapSource, CommandCheck, ParentCheck, ReviewedMemories, RunNow, ScheduleCapSource,
    ScheduleStore, TargetCheck,
};
use schedule_application::common::models::{NewRun, RunId, RunOutcome, RunResult, RunVia};
use schedule_application::services::{
    DueRun, MissedBatch, RunBook, SETTLED_AT_START_REASON, WAITING_REASON,
};
use schedule_domain::{LastTemp, OffReason, ReviewedScope, Schedule, Target};
use schedule_presentation::{schedule_changed_event, schedule_removed_event};
use tokio::runtime::Handle;
use tokio::sync::watch;

use super::directive_bridges::{scheduled_kind_label, withdrawn_detail_of};
use super::schedule_maker::is_loss_notice;
use super::{
    MemoryNews, MemoryReviews, NotificationBridge, ReviewedMemoriesBridge, ScheduleAgentSettings,
    ScheduleLabels, ScheduleTime, SleepingAgents, lasting_agent, memory_scope_of,
    take_recorded_events,
};
use crate::bootstrap::{ServerLog, StorageAlerts};
use crate::server::{EventHub, ResumeContext};

const TARGET_REMOVED_NOTICE: &str = "its target was deleted or removed, so the schedule is off";
const PARENT_REMOVED_NOTICE: &str = "its parent was deleted or removed, so the schedule is off";
const TARGET_ARCHIVED_NOTICE: &str = "its target is archived, so the schedule is off";
const SCOPE_ARCHIVED_NOTICE: &str = "its team is archived, so the schedule is off";
const REVIEW_ENDED: &str = "the review ended before the agent got its request";
const PARENT_ARCHIVED_NOTICE: &str = "its parent is archived, so the schedule is off";

/// The reason of the run result that the person's withdrawal of a waiting
/// directive gives (0058/D11).
const WITHDRAWN_BY_PERSON: &str = "withdrawn by the person";

/// The reason of the run result of an entry that could not be read at the
/// server start (0063 contracts section 4).
const LOST_AT_START_REASON: &str = "the entry could not be read at the server start";

/// What the bridge found for the run of a kept entry at the server start
/// (0063/D9 step 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunAdoption {
    /// The run waits, and the bridge settles it from now on.
    Adopted,
    /// The run exists and no longer waits: an earlier start ended it.
    Ended,
    /// The run or its schedule no longer exists, or cannot be read.
    Missing,
}

/// What the bridge reads and writes. Every field is shared state or a handle.
#[derive(Clone)]
pub struct ScheduleParts {
    pub store: Arc<dyn ScheduleStore>,
    pub agents: Arc<dyn AgentStore>,
    pub tree: Arc<TreeQuery>,
    pub holds: Arc<HoldService>,
    pub directives: Arc<SendDirectiveHandler>,
    pub resume: ResumeContext,
    /// Tells a folder inside a git repository from one outside (0034/FR-005).
    pub worktrees: Arc<dyn WorktreeManager>,
    pub sleeping: SleepingAgents,
    pub journal: ActionJournal,
    pub notifications: NotificationBridge,
    pub events: EventHub,
    pub alerts: StorageAlerts,
    pub labels: ScheduleLabels,
    pub cap: Arc<dyn ScheduleCapSource>,
    pub agent_cap: Arc<dyn AgentCapSource>,
    /// The agent switch, which each run of an agent-made schedule reads.
    pub agent_settings: Arc<ScheduleAgentSettings>,
    /// The rules of the make for the template of a new-temp schedule, which
    /// the check before each run of an agent-made one applies again.
    pub parents: Arc<dyn ParentCheck>,
    pub commands: Arc<dyn CommandCheck>,
    /// The weekly reviews of the memories (0101/FR-010).
    pub memories: Arc<ReviewedMemoriesBridge>,
    pub reviews: Arc<MemoryReviews>,
    pub memory_news: MemoryNews,
    pub time: &'static dyn ScheduleTime,
    pub stopping: watch::Receiver<bool>,
    pub runtime: Handle,
    pub log: ServerLog,
}

/// A run whose directive waits: the schedule as the run began, so the
/// checks before delivery judge the run and not a later edit, and the target
/// the directive goes to.
struct WaitingRun {
    schedule: Schedule,
    target: AgentId,
}

#[derive(Default)]
struct BridgeState {
    /// Held by whoever reads a schedule and writes it back, so a save of the
    /// person, a round, a removed target, and a settled run never overwrite
    /// each other's change.
    schedules: Mutex<()>,
    /// Held while a run checks the previous one and opens its own row, so
    /// two runs of one schedule never both pass the check (FR-008).
    starts: Mutex<()>,
    /// The runs whose directive waits in a queue, by run id, with the
    /// schedule as the run saw it and the target: a run settles also after
    /// its schedule is deleted or changed, and its entries still name the
    /// schedule.
    waiting: Mutex<HashMap<i64, WaitingRun>>,
}

/// The schedule module's side of the office: starts the runs of due times and
/// of Run now, settles the directives that waited, and switches off the
/// schedules whose target is gone. Clones share one state.
#[derive(Clone)]
pub struct ScheduleBridge {
    // Shared, so the server's own state holds a pointer and not the parts.
    pub(super) parts: Arc<ScheduleParts>,
    pub(super) book: RunBook,
    state: Arc<BridgeState>,
}

impl ScheduleBridge {
    #[must_use]
    pub fn new(parts: ScheduleParts) -> Self {
        let book = RunBook::new(Arc::clone(&parts.store));
        Self {
            parts: Arc::new(parts),
            book,
            state: Arc::default(),
        }
    }

    /// The lock of the read-then-write of schedules; hold it for the whole of
    /// one request or round, never across an `await`.
    pub fn lock_schedules(&self) -> MutexGuard<'_, ()> {
        self.state
            .schedules
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts the run of a due time that a round found. The round saved the
    /// handled due time before it calls this, so a crash never repeats the
    /// run (0025 D17).
    pub fn start_due(&self, schedule: Schedule, run: DueRun) {
        self.launch(schedule, run.due, RunVia::Due);
    }

    /// Opens the run and hands it to its own task, or records the skip of an
    /// overlapping run at once.
    fn launch(&self, schedule: Schedule, due: Timestamp, via: RunVia) {
        let run = match self.open_run(&schedule, due, via) {
            Ok(Some(run)) => run,
            Ok(None) => return,
            Err(error) => return self.report_storage(&error),
        };
        let bridge = self.clone();
        self.parts.runtime.spawn(async move {
            bridge.drive(&schedule, run).await;
        });
    }

    /// Opens a run row, or records the run as skipped when the schedule's
    /// previous run has no result or still waits (FR-008).
    fn open_run(
        &self,
        schedule: &Schedule,
        due: Timestamp,
        via: RunVia,
    ) -> Result<Option<RunId>, ScheduleApplicationError> {
        let _start = self
            .state
            .starts
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.parts.labels.remember(schedule.id, &schedule.name);
        let started = self.parts.time.now();
        let Some(reason) = self.book.skip_reason(schedule.id)? else {
            let open = NewRun {
                schedule_id: schedule.id,
                due,
                started,
                via,
                outcome: None,
            };
            return self.book.open(&open).map(Some);
        };
        let skipped = NewRun {
            schedule_id: schedule.id,
            due,
            started,
            via,
            outcome: Some(RunOutcome {
                result: RunResult::Skipped,
                reason: Some(reason.to_owned()),
                queue_entry: None,
            }),
        };
        self.book.open(&skipped)?;
        self.record_entry(
            schedule,
            lasting_agent(schedule),
            AgentAction::Directive,
            Some(WAITING_REASON),
        );
        self.publish_changed(schedule.id);
        Ok(None)
    }

    /// Records one missed entry for the due times of one schedule that a
    /// round found missed: a history row and one action record entry in the
    /// target's record (FR-006, D5).
    pub fn record_missed(
        &self,
        schedule: &Schedule,
        batch: &MissedBatch,
        now: Timestamp,
        zone: &TimeZone,
    ) {
        let reason = missed_reason(batch, zone);
        let row = NewRun {
            schedule_id: schedule.id,
            due: batch.last,
            started: now,
            via: RunVia::Due,
            outcome: Some(RunOutcome {
                result: RunResult::Missed,
                reason: Some(reason.clone()),
                queue_entry: None,
            }),
        };
        if let Err(error) = self.book.open(&row) {
            self.report_storage(&error);
        }
        self.parts.labels.remember(schedule.id, &schedule.name);
        self.record_entry(
            schedule,
            lasting_agent(schedule),
            AgentAction::Directive,
            Some(&reason),
        );
    }

    /// Switches off, with the off reason, every schedule whose target (for a
    /// new-temp schedule, its parent) no longer exists, and notifies once
    /// (0025/FR-010, 0034/FR-006). An agent-made schedule that is on is also
    /// switched off when its maker is gone, is no longer a CEO or team lead, or
    /// no longer has the target or the parent in its subtree, and that reason
    /// comes first (0035 D10). It runs after each delete, a subtree delete
    /// and the end of a temp included, and after each delete of a team, and is
    /// idempotent. The end of a temp that a new-temp schedule made is no loss:
    /// that schedule has no target. A schedule that is on and follows an
    /// archived agent, or whose maker is archived, goes off with the reason
    /// that the agent is archived (0044/FR-002); the restore switches nothing on.
    pub fn forget_removed_targets(&self) {
        // The look waits for the lock of the tree, whose holder can stop an
        // agent, so it ends before the schedule lock is taken. A deleted
        // memory never comes back, so the answer stays true.
        let deleted_memories = self.deleted_reviewed_memories();
        let _locked = self.lock_schedules();
        let schedules = match self.parts.store.list() {
            Ok(schedules) => schedules,
            Err(error) => return self.report_storage(&error),
        };
        let rows = self.rows_for_maker_scan();
        for schedule in &schedules {
            if self.forget_lost_memory(schedule, &deleted_memories) {
                continue;
            }
            match self.loss_of_maker(schedule, rows.as_deref()) {
                Some(loss) => {
                    self.switch_off_by_office(schedule, loss.reason, loss.notice);
                }
                None if self.has_lost_its_agent(schedule) => {
                    self.switch_off_for_removed_target(schedule);
                }
                None if self.follows_archived_agent(schedule) => {
                    self.switch_off_for_archived_agent(schedule);
                }
                None => {}
            }
        }
    }

    /// The memories of the weekly reviews whose project or team was deleted.
    /// The caller holds no schedule lock.
    fn deleted_reviewed_memories(&self) -> Vec<ReviewedScope> {
        let schedules = match self.parts.store.list() {
            Ok(schedules) => schedules,
            Err(error) => {
                self.report_storage(&error);
                return Vec::new();
            }
        };
        schedules
            .into_iter()
            .filter_map(|schedule| schedule.reviewed_scope)
            .filter(|scope| self.parts.memories.is_gone(scope))
            .collect()
    }

    /// A weekly review goes with the memory that it looks through, and is off
    /// while that team is archived (0101/FR-010). Says whether the schedule
    /// needs no other look. The caller holds the schedule lock.
    fn forget_lost_memory(&self, schedule: &Schedule, deleted: &[ReviewedScope]) -> bool {
        let Some(scope) = &schedule.reviewed_scope else {
            return false;
        };
        if deleted.contains(scope) {
            match self.parts.store.delete(schedule.id, None) {
                Ok(_) => self
                    .parts
                    .events
                    .publish(&schedule_removed_event(schedule.id)),
                Err(error) => self.report_storage(&error),
            }
            return true;
        }
        let is_newly_archived = schedule.switched_on && self.parts.memories.is_archived(scope);
        if is_newly_archived {
            self.switch_off_by_office(schedule, OffReason::ScopeArchived, SCOPE_ARCHIVED_NOTICE);
        }
        is_newly_archived
    }

    /// The tree for the maker scan, or `None` after a failed read: the scan
    /// then leaves the makers to the check before each run.
    fn rows_for_maker_scan(&self) -> Option<Vec<TreeRow>> {
        match self.parts.tree.store_snapshot() {
            Ok(rows) => Some(rows),
            Err(error) => {
                self.parts
                    .log
                    .error(&format!("the maker scan cannot read the tree: {error}"));
                None
            }
        }
    }

    /// True while the agent that the schedule follows is gone and the
    /// schedule is not yet off for that reason. A reason of the office stays:
    /// it comes first (0035 D6b, D10).
    fn has_lost_its_agent(&self, schedule: &Schedule) -> bool {
        let (agent, own_reason) = followed_agent(schedule);
        let keeps_reason =
            schedule.off_reason == Some(own_reason) || keeps_reason_when_target_is_lost(schedule);
        !keeps_reason && self.target_is_gone(agent)
    }

    /// Switches one schedule off because its target, or the parent of a
    /// new-temp schedule, is gone. A schedule that is off for a reason of the
    /// office stays as it is, so that fixing the target later cannot let an
    /// agent switch it on. The caller holds the schedule lock.
    pub(super) fn switch_off_for_removed_target(&self, schedule: &Schedule) {
        if keeps_reason_when_target_is_lost(schedule) {
            return;
        }
        let (reason, notice) = match schedule.target {
            Target::Agent(_) => (OffReason::TargetDeleted, TARGET_REMOVED_NOTICE),
            Target::NewTemp(_) => (OffReason::ParentRemoved, PARENT_REMOVED_NOTICE),
        };
        let mut off = schedule.clone();
        let was_on = off.switched_on;
        off.switched_on = false;
        off.next_due = None;
        off.off_reason = Some(reason);
        if let Err(error) = self.parts.store.save(&off, self.parts.cap.cap()) {
            return self.report_storage(&error);
        }
        self.publish_changed(off.id);
        if was_on {
            self.notify_once(&off, notice, None);
        }
    }

    pub(super) fn target_is_gone(&self, target: AgentId) -> bool {
        matches!(self.parts.agents.find(target), Ok(None))
    }

    /// True while the agent is archived. A failed read is no proof, so it
    /// counts as active; the check before each run reads again.
    pub(super) fn agent_is_archived(&self, agent_id: AgentId) -> bool {
        matches!(self.parts.agents.find(agent_id), Ok(Some(agent)) if agent.is_archived())
    }

    /// True while a schedule that is on follows an archived agent (0044/FR-002)
    /// and no reason of the office comes first.
    fn follows_archived_agent(&self, schedule: &Schedule) -> bool {
        schedule.switched_on
            && !schedule.off_reason.is_some_and(OffReason::is_office_off)
            && self.agent_is_archived(followed_agent(schedule).0)
    }

    /// Switches one schedule off because its target, or the parent of a
    /// new-temp schedule, is archived. The caller holds the schedule lock.
    fn switch_off_for_archived_agent(&self, schedule: &Schedule) {
        let notice = match schedule.target {
            Target::Agent(_) => TARGET_ARCHIVED_NOTICE,
            Target::NewTemp(_) => PARENT_ARCHIVED_NOTICE,
        };
        self.switch_off_by_office(schedule, OffReason::AgentArchived, notice);
    }

    /// Sends the notification of a result that FR-011 names, unless one went
    /// out since the schedule's last successful run, and remembers it. `about`
    /// is the target the row names, or `None` when the target is deleted. The
    /// caller holds the schedule lock.
    pub(super) fn notify_once(&self, schedule: &Schedule, detail: &str, about: Option<AgentId>) {
        let Ok(Some(mut current)) = self.parts.store.get(schedule.id) else {
            return;
        };
        if current.notified_since_success {
            return;
        }
        self.parts
            .notifications
            .record_schedule_result(&current.name, about, detail.to_owned());
        current.notified_since_success = true;
        self.save_quietly(&current);
    }

    /// A successful run lets the next failure notify again. The caller holds
    /// the schedule lock.
    pub(super) fn clear_notified(&self, schedule_id: ScheduleId) {
        let Ok(Some(mut current)) = self.parts.store.get(schedule_id) else {
            return;
        };
        if current.notified_since_success {
            current.notified_since_success = false;
            self.save_quietly(&current);
        }
    }

    fn save_quietly(&self, schedule: &Schedule) {
        match self.parts.store.save(schedule, self.parts.cap.cap()) {
            Ok(()) => {}
            Err(error) => self.report_storage(&error),
        }
    }

    /// Writes one action record entry in the target's record with the
    /// schedule as actor, and publishes it.
    pub(super) fn record_entry(
        &self,
        schedule: &Schedule,
        agent: AgentId,
        action: AgentAction,
        failure: Option<&str>,
    ) {
        drop(take_recorded_events());
        self.write_entry(schedule.id, &schedule.name, agent, action, failure);
        for event in take_recorded_events() {
            self.parts.events.publish(&event);
        }
    }

    /// As `record_entry`, without taking the recorded events: for a caller
    /// that is inside another record-and-publish, which publishes them all.
    fn write_entry(
        &self,
        schedule_id: ScheduleId,
        name: &str,
        target: AgentId,
        action: AgentAction,
        failure: Option<&str>,
    ) {
        let _actor = ActorScope::enter_labeled(Actor::Schedule(schedule_id), name);
        if let Err(error) = self.parts.journal.record(target, action, failure) {
            self.parts
                .alerts
                .report_disk_failure(&format!("the action record failed: {error}"));
        }
    }

    /// The run result entry of a withdrawal by the person: one entry in the
    /// target's record with the person as actor, so the detail names the
    /// schedule (0058/D11).
    fn write_withdrawn_by_person(
        &self,
        schedule: &Schedule,
        target: AgentId,
        text: &str,
        objective: bool,
    ) {
        let detail = withdrawn_detail_of(
            scheduled_kind_label(objective),
            None,
            Some((&schedule.name, schedule.id)),
            text,
        );
        let _actor = ActorScope::enter(Actor::User);
        if let Err(error) = self.parts.journal.record_detailed(
            target,
            AgentAction::EntryWithdrawn,
            None,
            Some(&detail),
        ) {
            self.parts
                .alerts
                .report_disk_failure(&format!("the action record failed: {error}"));
        }
    }

    pub fn publish_changed(&self, schedule_id: ScheduleId) {
        if let Ok(Some(schedule)) = self.parts.store.get(schedule_id) {
            let reviewed = schedule.reviewed_scope.as_ref();
            let name = reviewed.and_then(|scope| self.parts.memories.name(scope));
            self.parts
                .events
                .publish(&schedule_changed_event(&schedule, name.as_deref()));
            self.tell_reviewed_memory(&schedule);
        }
    }

    /// The Memory tab shows the schedule of its weekly review.
    pub fn tell_reviewed_memory(&self, schedule: &Schedule) {
        if let Some(scope) = &schedule.reviewed_scope {
            self.parts.memory_news.changed(&memory_scope_of(scope));
        }
    }

    /// Whether the run of a kept entry asks for a review, which ended with the
    /// server.
    #[must_use]
    pub fn is_review_run(&self, run_id: RunId) -> bool {
        self.waiting_schedule(run_id.0)
            .is_some_and(|schedule| schedule.reviewed_scope.is_some())
    }

    pub fn report_storage(&self, error: &ScheduleApplicationError) {
        let message = format!("the schedule store failed: {error}");
        if error.is_disk_failure() {
            self.parts.alerts.report_disk_failure(&message);
        } else {
            self.parts.log.error(&message);
        }
    }

    pub(super) fn register_waiting(&self, run: RunId, schedule: &Schedule, target: AgentId) {
        let waiting = WaitingRun {
            schedule: schedule.clone(),
            target,
        };
        self.state
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(run.0, waiting);
    }

    pub(super) fn forget_waiting(&self, run: RunId) {
        self.state
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&run.0);
    }

    /// Takes over the run of an entry that the start kept: a run that still
    /// waits is registered with its schedule and name, so every later settle,
    /// the owner rule, and the record labels work as before the restart.
    /// `target` is where the entry waits, or `None` when it is not known:
    /// the temp that the run made, else the schedule's lasting agent. Only
    /// the start step calls it (0063/D9).
    #[must_use]
    pub fn adopt_waiting(&self, run_id: RunId, target: Option<AgentId>) -> RunAdoption {
        let Ok(Some(run)) = self.parts.store.get_run(run_id) else {
            return RunAdoption::Missing;
        };
        if run.outcome.as_ref().map(|outcome| outcome.result) != Some(RunResult::Waiting) {
            return RunAdoption::Ended;
        }
        let Ok(Some(schedule)) = self.parts.store.get(run.schedule_id) else {
            return RunAdoption::Missing;
        };
        let target = target.unwrap_or_else(|| {
            run.temp
                .map_or_else(|| lasting_agent(&schedule), |temp| temp.id)
        });
        self.parts.labels.remember(schedule.id, &schedule.name);
        self.register_waiting(run_id, &schedule, target);
        RunAdoption::Adopted
    }

    /// Settles an adopted run as lost at the start and gives the name of its
    /// schedule when this call stored the result (0063/D9 step 4).
    #[must_use]
    pub fn settle_lost_at_start(&self, run_id: RunId) -> Option<String> {
        let name = self.waiting_schedule(run_id.0)?.name.clone();
        self.settled(run_id.0, ScheduledOutcome::LostAtStart)
            .then_some(name)
    }

    fn waiting_schedule(&self, run: i64) -> Option<Schedule> {
        self.state
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&run)
            .map(|waiting| waiting.schedule.clone())
    }

    fn take_waiting(&self, run: i64) -> Option<WaitingRun> {
        self.state
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&run)
    }
}

impl TargetCheck for ScheduleBridge {
    fn exists(&self, agent_id: AgentId) -> bool {
        // A failed read is no proof that the agent is gone; the run checks
        // again before it acts.
        !self.target_is_gone(agent_id)
    }

    fn is_archived(&self, agent_id: AgentId) -> bool {
        self.agent_is_archived(agent_id)
    }
}

impl RunNow for ScheduleBridge {
    fn run_now(&self, schedule: &Schedule) -> Result<(), String> {
        let now = self.parts.time.now();
        self.launch(schedule.clone(), now, RunVia::Now);
        Ok(())
    }
}

impl ScheduledOutcomes for ScheduleBridge {
    fn refusal(&self, run_id: i64) -> Option<String> {
        let schedule = self.waiting_schedule(run_id)?;
        // The review can end between its start and the push of its request.
        if schedule.reviewed_scope.is_some() && !self.parts.reviews.waits_for_run(run_id) {
            return Some(REVIEW_ENDED.to_owned());
        }
        self.waiting_refusal(&schedule)
    }

    fn has_fixed_text(&self, run_id: i64) -> bool {
        self.is_review_run(RunId(run_id))
    }

    /// The queue's word on a scheduled directive that had waited. It runs on
    /// a delivery thread, inside the queue's own record-and-publish, or on
    /// the request thread of the person's withdrawal. Says whether this call
    /// stored the run's result.
    fn settled(&self, run_id: i64, outcome: ScheduledOutcome) -> bool {
        let Some(WaitingRun { schedule, target }) = self.take_waiting(run_id) else {
            return false;
        };
        if schedule.reviewed_scope.is_some() {
            match &outcome {
                ScheduledOutcome::Submitted => self.parts.reviews.run_given(run_id),
                _ => self.parts.reviews.run_failed(run_id),
            }
        }
        let schedule_id = schedule.id;
        let label = self.parts.labels.get(schedule_id);
        let name = label.as_deref().unwrap_or_default();
        let (result, reason) = match &outcome {
            ScheduledOutcome::Submitted => {
                self.write_entry(schedule_id, name, target, AgentAction::Directive, None);
                (RunResult::Submitted, None)
            }
            ScheduledOutcome::Unsubmitted(reason) => (RunResult::Unsubmitted, Some(reason.clone())),
            ScheduledOutcome::Withdrawn(reason) => (RunResult::Withdrawn, Some(reason.clone())),
            ScheduledOutcome::WakeFailed(reason) => (RunResult::Failed, Some(reason.clone())),
            ScheduledOutcome::LostAtStart => {
                (RunResult::Withdrawn, Some(LOST_AT_START_REASON.to_owned()))
            }
            ScheduledOutcome::WithdrawnByPerson { .. } => {
                (RunResult::Withdrawn, Some(WITHDRAWN_BY_PERSON.to_owned()))
            }
        };
        let _locked = self.lock_schedules();
        let settled = RunOutcome {
            result,
            reason: reason.clone(),
            queue_entry: None,
        };
        if let Err(error) = self.book.settle(RunId(run_id), &settled) {
            // A deleted schedule took its history with it; nothing to settle.
            if !matches!(error, ScheduleApplicationError::NotFound(_)) {
                self.report_storage(&error);
            }
            return false;
        }
        if let ScheduledOutcome::WithdrawnByPerson { text, objective } = &outcome {
            self.write_withdrawn_by_person(&schedule, target, text, *objective);
        }
        self.after_result(schedule_id, result, reason.as_deref(), None);
        true
    }
}

impl ScheduleBridge {
    /// The notification and the schedule's flag that follow a final result.
    /// The caller holds the schedule lock.
    pub(super) fn after_result(
        &self,
        schedule_id: ScheduleId,
        result: RunResult,
        reason: Option<&str>,
        temp: Option<&LastTemp>,
    ) {
        if result == RunResult::Submitted {
            self.clear_notified(schedule_id);
        } else if notifies(result, reason) {
            self.notify_for_result(schedule_id, result, reason, temp);
        }
        self.publish_changed(schedule_id);
    }

    fn notify_for_result(
        &self,
        schedule_id: ScheduleId,
        result: RunResult,
        reason: Option<&str>,
        temp: Option<&LastTemp>,
    ) {
        let Ok(Some(schedule)) = self.parts.store.get(schedule_id) else {
            return;
        };
        let agent = lasting_agent(&schedule);
        let name = self
            .parts
            .agents
            .find(agent)
            .ok()
            .flatten()
            .map(|agent| agent.name.to_string());
        let subject = match &schedule.target {
            Target::Agent(_) => name.unwrap_or_else(|| "the target".to_owned()),
            Target::NewTemp(_) => new_temp_subject(name.as_deref(), temp),
        };
        let detail = match reason {
            Some(reason) => format!("{subject}: {}: {reason}", result.as_str()),
            None => format!("{subject}: {}", result.as_str()),
        };
        self.notify_once(&schedule, &detail, Some(agent));
    }
}

/// What a notification of a new-temp schedule names besides the schedule: its
/// parent and, when the run created one, the temp (0034/FR-007).
fn new_temp_subject(parent: Option<&str>, temp: Option<&LastTemp>) -> String {
    let parent = parent.unwrap_or("a parent that is gone");
    match temp {
        Some(temp) => format!("new temp {} under {parent}", temp.name),
        None => format!("new temp under {parent}"),
    }
}

/// True for the results that FR-011 tells the person about. A hold refusal is
/// told apart before this call; a failure at a server stop is not news,
/// because the person stopped the server, and neither is an entry lost at the
/// start, which the start tells once for all (0063/FR-003), nor one for a
/// loss that the switch off told already.
fn notifies(result: RunResult, reason: Option<&str>) -> bool {
    match result {
        RunResult::Skipped | RunResult::Refused | RunResult::Unsubmitted => true,
        RunResult::Failed => reason != Some(SETTLED_AT_START_REASON),
        RunResult::Withdrawn => {
            reason != Some(LOST_AT_START_REASON)
                && reason != Some(WITHDRAWN_BY_PERSON)
                && !reason.is_some_and(is_loss_notice)
        }
        RunResult::Submitted | RunResult::Waiting | RunResult::Missed => false,
    }
}

/// True while the schedule is off for a reason that only the person clears
/// and that a lost target must not replace. `Imported` stays too, so an agent
/// cannot edit in a new target and switch the schedule on; the person's switch
/// on checks the target again. `AgentArchived` is the exception: an archived
/// agent that is deleted for good cannot be restored, so the removal is the
/// truer reason (0044/FR-007).
fn keeps_reason_when_target_is_lost(schedule: &Schedule) -> bool {
    schedule
        .off_reason
        .is_some_and(|reason| reason.is_office_off() && reason != OffReason::AgentArchived)
}

/// The agent that a schedule follows, with the reason that its removal
/// gives: the target, or the parent of a new-temp schedule.
pub(super) fn followed_agent(schedule: &Schedule) -> (AgentId, OffReason) {
    match &schedule.target {
        Target::Agent(target) => (*target, OffReason::TargetDeleted),
        Target::NewTemp(template) => (template.parent, OffReason::ParentRemoved),
    }
}

fn missed_reason(batch: &MissedBatch, zone: &TimeZone) -> String {
    let runs = match batch.count {
        1 => "1 run missed".to_owned(),
        count => format!("{count} runs missed"),
    };
    format!(
        "{runs}, first {}, last {}",
        local_text(batch.first, zone),
        local_text(batch.last, zone)
    )
}

/// A moment in the zone's wall-clock time, as `2026-11-23 02:00`.
fn local_text(moment: Timestamp, zone: &TimeZone) -> String {
    jiff::Timestamp::from_millisecond(moment.as_unix_millis()).map_or_else(
        |_| moment.as_unix_millis().to_string(),
        |instant| {
            instant
                .to_zoned(zone.clone())
                .strftime("%Y-%m-%d %H:%M")
                .to_string()
        },
    )
}

#[cfg(test)]
#[path = "schedule_bridge.tests.rs"]
mod tests;
