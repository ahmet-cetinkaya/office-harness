// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use hierarchy_domain::{
    AgentAction, HierarchyError, ReportReceiver, TreeRow, check_descendant, report_receiver,
    validate_directive_text,
};
use kernel::{Actor, AgentId, ScheduleId};

use self::task_steps::TaskStep;
use super::directive_queue::{
    DirectivePush, DirectiveQueue, Origin, QUEUE_LIMIT, QueuedTask, REPORT_SHARE, ReportPush,
    ReportRoom, Sender, WaitingDirective,
};
use super::task_choice::{TaskChoice, TaskRequest, choose_task, register};
use crate::commands::hold::{DirectiveSlot, HoldService};
use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::HierarchyStore;
use crate::common::ports::{
    CompactionGate, CompactionOutcome, CompactionOutcomes, Delivery, DirectiveClock,
    DirectiveJournal, DirectiveReceipt, DirectiveTarget, DirectiveWriter, GateAnswer, Readiness,
    ReportJournal, ScheduledOutcome, ScheduledOutcomes, TaskRegistry, TaskSessionOpener,
};

/// Why a target that does not run refuses a directive or a report: asleep
/// (0018), or plainly not running.
pub(crate) fn not_running_error(
    targets: &dyn DirectiveTarget,
    target: AgentId,
    name: String,
) -> HierarchyError {
    if targets.is_asleep(target) {
        HierarchyError::Asleep { name }
    } else {
        HierarchyError::NotRunning { name }
    }
}

/// The record text of a directive that was typed but got no Enter
/// (0012/FR-003).
pub(crate) const UNSUBMITTED: &str =
    "typed but not submitted: the text did not show at the input line";

/// The reason a directive that waited too long is withdrawn (0012/FR-005).
const EXPIRED: &str = "not typed within 10 minutes";

/// The refusal of a directive sent after a server stop withdrew the waiting
/// ones (0012/FR-005).
const STOPPING: &str = "the office server is stopping";

/// Why a waiting report left the queue: its sender sent a newer one
/// (0015/FR-010).
const REPLACED: &str = "replaced by a newer report";

/// The reason a compaction run that waited is withdrawn at a normal server
/// stop (0060/FR-005). The compaction module words its own run reasons the
/// same way.
const COMPACTION_SERVER_ENDED: &str = "background server ended";

/// What became of a compaction run put in its target's queue (0060/FR-004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompactionPush {
    /// In the target's queue, at this place counted from 1.
    Waiting {
        position: usize,
    },
    /// `QUEUE_LIMIT` entries wait already (0012/FR-004).
    Full,
    NotRunning,
    /// A hold covers the target; the text names it and its reason.
    Held(String),
    /// A server stop has begun.
    Closed,
}

/// The two ports of the compaction module that the delivery calls.
struct CompactionLinks {
    outcomes: Arc<dyn CompactionOutcomes>,
    gate: Arc<dyn CompactionGate>,
}

/// A report to a parent, ready for the parent's queue (0015/FR-004). `line`
/// is the heading and the text, `record_text` the kind and the text, both in
/// visible form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentReport {
    pub sender: AgentId,
    pub parent: AgentId,
    pub line: String,
    pub record_text: String,
}

/// One directive of a schedule run, ready for its target's queue
/// (0025/FR-009). `run_id` is the run of the schedule module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledDirective {
    pub schedule: ScheduleId,
    pub target: AgentId,
    pub text: String,
    pub run_id: i64,
}

/// What became of an accepted directive (0012/FR-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectiveOutcome {
    /// Typed and followed by Enter.
    Submitted,
    /// In the target's queue, at this place counted from 1.
    Waiting { position: usize },
    /// Typed, but no Enter followed: the text did not show at the input line.
    Unsubmitted,
}

/// The answer of an accepted task directive (0052/FR-001): the task id as
/// stored, and the delivery answer of 0012/FR-004.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDirectiveAnswer {
    pub task_id: String,
    pub outcome: DirectiveOutcome,
}

/// The refusal of a task directive to a host that keeps no tasks.
const NO_TASKS: &str = "this office keeps no tasks";

/// Stores the chosen task and the delivery of its directive (0052 D13).
fn accept_task(
    registry: &dyn TaskRegistry,
    choice: TaskChoice,
    sender: AgentId,
    target: AgentId,
) -> Result<QueuedTask, HierarchyApplicationError> {
    let task = register(choice, registry)?;
    let delivery_id = registry
        .accepted(&task.task_id, sender, target)
        .map_err(HierarchyApplicationError::Storage)?;
    Ok(QueuedTask {
        task_id: task.task_id,
        name: task.name,
        delivery_id,
    })
}

/// Whether a directive that waited may still be typed: the tree and the
/// holds can change while it waits (0012/FR-005).
enum Recheck {
    Allowed,
    Refused(String),
    /// The compaction module says the run is not needed any more.
    Skipped(String),
    /// The tree cannot be read; the directive keeps waiting.
    Unreadable,
}

/// Sends one directive from `sender` to one of its descendants (FR-009,
/// FR-011). The target must sit in the sender's subtree, the text must pass
/// the directive rules, and the target's session must be running. The
/// directive is then typed at once when the target is ready (0012/FR-002),
/// or waits in the target's queue for `deliver_waiting`. Every refusal and
/// every withdrawal is journaled, so the action record keeps every attempt.
pub struct SendDirectiveHandler {
    store: Arc<dyn HierarchyStore>,
    targets: Arc<dyn DirectiveTarget>,
    writer: Arc<dyn DirectiveWriter>,
    journal: Arc<dyn DirectiveJournal>,
    receipt: Arc<dyn DirectiveReceipt>,
    clock: Arc<dyn DirectiveClock>,
    queue: DirectiveQueue,
    hold_guard: Option<Arc<HoldService>>,
    report_journal: Option<Arc<dyn ReportJournal>>,
    scheduled_outcomes: Option<Arc<dyn ScheduledOutcomes>>,
    compaction: Option<CompactionLinks>,
    task_registry: Option<Arc<dyn TaskRegistry>>,
    task_opener: Option<Arc<dyn TaskSessionOpener>>,
    /// Where each task directive at a queue head stands between its two
    /// steps, by delivery id (0052 D8).
    task_steps: Mutex<HashMap<String, TaskStep>>,
    /// Set under the `task_steps` lock when a server stop withdraws every
    /// directive: a step kept after it would have no directive left.
    task_steps_closed: AtomicBool,
}

/// The ports a `SendDirectiveHandler` talks to.
pub struct DirectivePorts {
    pub store: Arc<dyn HierarchyStore>,
    pub targets: Arc<dyn DirectiveTarget>,
    pub writer: Arc<dyn DirectiveWriter>,
    pub journal: Arc<dyn DirectiveJournal>,
    pub receipt: Arc<dyn DirectiveReceipt>,
    pub clock: Arc<dyn DirectiveClock>,
}

impl SendDirectiveHandler {
    #[must_use]
    pub fn new(ports: DirectivePorts) -> Self {
        let DirectivePorts {
            store,
            targets,
            writer,
            journal,
            receipt,
            clock,
        } = ports;
        Self {
            store,
            targets,
            writer,
            journal,
            receipt,
            clock,
            queue: DirectiveQueue::default(),
            hold_guard: None,
            report_journal: None,
            scheduled_outcomes: None,
            compaction: None,
            task_registry: None,
            task_opener: None,
            task_steps: Mutex::default(),
            task_steps_closed: AtomicBool::new(false),
        }
    }

    /// Takes task directives (0052): their tasks and deliveries are kept in
    /// the registry. Without it a task directive is refused.
    #[must_use]
    pub fn with_task_registry(mut self, task_registry: Arc<dyn TaskRegistry>) -> Self {
        self.task_registry = Some(task_registry);
        self
    }

    /// Delivers task directives in two steps, open and submit, into task
    /// sessions (0052 D8). Without it a task directive is typed like a plain
    /// one.
    #[must_use]
    pub fn with_task_opener(mut self, task_opener: Arc<dyn TaskSessionOpener>) -> Self {
        self.task_opener = Some(task_opener);
        self
    }

    /// Records the reports that share the queue (0015/FR-009): a report that
    /// is withdrawn, replaced, or left unsubmitted goes into the report
    /// journal, not the directive journal.
    #[must_use]
    pub fn with_report_journal(mut self, report_journal: Arc<dyn ReportJournal>) -> Self {
        self.report_journal = Some(report_journal);
        self
    }

    /// Reports what became of a scheduled directive that waited
    /// (0025/FR-009); without it the outcomes are only recorded.
    #[must_use]
    pub fn with_scheduled_outcomes(mut self, outcomes: Arc<dyn ScheduledOutcomes>) -> Self {
        self.scheduled_outcomes = Some(outcomes);
        self
    }

    /// Takes the compaction runs of the office as a sender (0060): their
    /// ends are reported to `outcomes`, and `gate` is asked just before a
    /// run is typed. Without it a compaction entry is only dropped silently.
    #[must_use]
    pub fn with_compaction(
        mut self,
        outcomes: Arc<dyn CompactionOutcomes>,
        gate: Arc<dyn CompactionGate>,
    ) -> Self {
        self.compaction = Some(CompactionLinks { outcomes, gate });
        self
    }

    /// Puts the hold and rate-limit gate in front of the terminal write.
    /// The gate journals no refusal; this handler journals each one with the
    /// target and the text (0007).
    #[must_use]
    pub fn with_hold_guard(mut self, hold_guard: Arc<HoldService>) -> Self {
        self.hold_guard = Some(hold_guard);
        self
    }

    /// # Errors
    /// `Storage` when the tree cannot be read; `Invalid` naming the rule when
    /// the target is not a descendant, the text breaks the directive rules,
    /// or the target is not running; `Refused` with the reason when the
    /// target's queue is full, a server stop has begun, or a hold or a rate
    /// limit stops it;
    /// `Conflict` carrying the writer's own message when the text cannot be
    /// written.
    pub fn handle(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        let rows = self.admitted(sender, target, text)?;
        let slot = self.reserve_slot(sender, target, text, &rows)?;
        self.accept(sender, target, text, slot)
    }

    /// Sends a directive as a task (0052/FR-001): the rules of `handle`,
    /// then the task rules, then one hold and rate-limit slot, as for any
    /// directive (PB-5). A new task is stored only once every rule passed.
    /// The task directive always waits in the queue, because its task
    /// session opens first (0052 D8), so the answer is `Waiting`.
    ///
    /// # Errors
    /// The errors of `handle`; `Invalid` naming the task rule the fields
    /// break, or saying that an id names no task or another task; `Storage`
    /// when the task cannot be read or stored; `Refused` by a host that keeps
    /// no tasks.
    pub fn handle_task(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
        request: &TaskRequest,
    ) -> Result<TaskDirectiveAnswer, HierarchyApplicationError> {
        let rows = self.admitted(sender, target, text)?;
        let Some(registry) = &self.task_registry else {
            let refusal = HierarchyApplicationError::Refused(NO_TASKS.to_owned());
            return Err(self.journaled(sender, target, text, refusal));
        };
        let choice = choose_task(request, registry.as_ref())
            .map_err(|error| self.journaled(sender, target, text, error))?;
        let slot = self.reserve_slot(sender, target, text, &rows)?;
        let task = match accept_task(registry.as_ref(), choice, sender, target) {
            Ok(task) => task,
            Err(error) => {
                self.release_slot(slot);
                return Err(self.journaled(sender, target, text, error));
            }
        };
        let task_id = task.task_id.clone();
        let position =
            self.push_directive(sender, target, text, Origin::TaskDirective(task), slot)?;
        Ok(TaskDirectiveAnswer {
            task_id,
            outcome: DirectiveOutcome::Waiting { position },
        })
    }

    /// The rules every directive passes before it takes a slot: the target
    /// sits in the sender's subtree, the text passes the directive rules,
    /// the target runs, and its queue has room. Answers the tree it read.
    fn admitted(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
    ) -> Result<Vec<TreeRow>, HierarchyApplicationError> {
        let snapshot = self
            .store
            .snapshot()
            .map_err(|error| self.journaled(sender, target, text, error))?;
        if let Err(error) = check_descendant(&snapshot.rows, sender, target) {
            return Err(self.journaled(sender, target, text, error.into()));
        }
        if let Err(error) = validate_directive_text(text) {
            return Err(self.journaled(sender, target, text, error.into()));
        }
        // A store failure behind the lookup is `Storage`, its own message:
        // the target may run, but the office cannot say so.
        if !self
            .targets
            .is_running(target)
            .map_err(HierarchyApplicationError::Storage)?
        {
            let refusal = not_running_error(&*self.targets, target, self.name_of(target));
            return Err(self.journaled(
                sender,
                target,
                text,
                HierarchyApplicationError::Invalid(refusal),
            ));
        }
        // Before the hold guard, so a full queue never takes a rate-window
        // slot or feeds the automatic hold (0012 A6, 0007/FR-008).
        if self.queue.waiting_count(target) >= QUEUE_LIMIT {
            return Err(self.journaled(sender, target, text, self.queue_full(target)));
        }
        Ok(snapshot.rows)
    }

    /// Takes the hold and rate-limit slots of a directive, when a hold
    /// guard is set. After every rule above, so a directive the rules refuse
    /// or a stopped target never counts toward a limit (spec A10). The guard
    /// journals no refusal, so the record keeps the target and the text as
    /// sent, like every other refusal here (FR-010).
    fn reserve_slot(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
        rows: &[TreeRow],
    ) -> Result<Option<DirectiveSlot>, HierarchyApplicationError> {
        let Some(hold_guard) = &self.hold_guard else {
            return Ok(None);
        };
        match hold_guard.reserve_directive(sender, target, rows) {
            Ok(slot) => Ok(Some(slot)),
            Err(refusal) => Err(self.journaled(
                sender,
                target,
                text,
                HierarchyApplicationError::Refused(refusal.reason),
            )),
        }
    }

    fn release_slot(&self, slot: Option<DirectiveSlot>) {
        if let (Some(slot), Some(hold_guard)) = (slot, &self.hold_guard) {
            hold_guard.release_directive(slot);
        }
    }

    /// Puts a report in its parent's queue, or types it at once when nothing
    /// waits there and the parent is ready (0015/FR-004). Room comes first,
    /// so a refused report takes no rate-window slot (0015/FR-010), then the
    /// holds and the reports limit (FR-006). The caller has checked the text
    /// and that the parent runs, and journals the outcome; this journals
    /// only the report that a newer one replaces.
    ///
    /// # Errors
    /// `Refused` when the parent's queue has no room, a hold or the reports
    /// limit stops it, or a server stop has begun; `Conflict` carrying the
    /// writer's message when the line cannot be typed.
    pub fn send_report(
        &self,
        report: &ParentReport,
        rows: &[TreeRow],
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        let room = self.queue.report_room(report.parent, report.sender);
        self.check_report_room(report.parent, room)?;
        if let Some(hold_guard) = &self.hold_guard {
            hold_guard
                .guard(
                    report.sender,
                    AgentAction::Report,
                    Some(report.parent),
                    rows,
                )
                .map_err(|refusal| HierarchyApplicationError::Refused(refusal.reason))?;
        }
        if room == ReportRoom::Add
            && self
                .queue
                .claim_empty(report.parent, self.clock.steady_now())
        {
            if self.targets.readiness(report.parent) == Ok(Readiness::Ready) {
                return self.type_report_now(report);
            }
            self.queue.release(report.parent);
        }
        self.queue_report(report)
    }

    fn check_report_room(
        &self,
        parent: AgentId,
        room: ReportRoom,
    ) -> Result<(), HierarchyApplicationError> {
        match room {
            ReportRoom::Replace | ReportRoom::Add => Ok(()),
            ReportRoom::NoRoomForReports | ReportRoom::Full => Err(self.no_room(parent, room)),
        }
    }

    /// The refusal of a report that finds no room in its parent's queue.
    fn no_room(&self, parent: AgentId, room: ReportRoom) -> HierarchyApplicationError {
        if room == ReportRoom::Full {
            return self.queue_full(parent);
        }
        let name = self.name_of(parent);
        HierarchyApplicationError::Refused(format!(
            "the queue of {name} has no room for reports: {REPORT_SHARE} reports wait"
        ))
    }

    /// The refusal of an entry that finds `QUEUE_LIMIT` entries waiting in
    /// its target's queue (0012/FR-004).
    fn queue_full(&self, target: AgentId) -> HierarchyApplicationError {
        HierarchyApplicationError::Refused(format!(
            "the queue of {} is full: {QUEUE_LIMIT} directives wait",
            self.name_of(target)
        ))
    }

    /// The refusal of a push the queue did not take: it was full, or a
    /// server stop has begun.
    fn push_refusal(&self, target: AgentId, pushed: DirectivePush) -> HierarchyApplicationError {
        match pushed {
            DirectivePush::Full => self.queue_full(target),
            DirectivePush::Added { .. } | DirectivePush::Closed => {
                HierarchyApplicationError::Refused(STOPPING.to_owned())
            }
        }
    }

    fn type_report_now(
        &self,
        report: &ParentReport,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        match self.type_claimed(report.parent, &report.line, None) {
            Ok(Delivery::Submitted) => Ok(DirectiveOutcome::Submitted),
            Ok(Delivery::Unsubmitted) => Ok(DirectiveOutcome::Unsubmitted),
            Err(message) => Err(HierarchyApplicationError::Conflict(message)),
        }
    }

    fn queue_report(
        &self,
        report: &ParentReport,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        let waiting = WaitingDirective {
            sender: Sender::Agent(report.sender),
            target: report.parent,
            text: report.line.clone(),
            accepted_at: self.clock.steady_now(),
            origin: Origin::Report {
                text: report.record_text.clone(),
            },
            from_temp: self.targets.is_temp(report.sender),
        };
        match self.push_report_entry(waiting) {
            ReportPush::Added { position } | ReportPush::Replaced { position, .. } => {
                Ok(DirectiveOutcome::Waiting { position })
            }
            // The queue filled between the room check and the push.
            ReportPush::Refused(room) => Err(self.no_room(report.parent, room)),
            ReportPush::Closed => Err(HierarchyApplicationError::Refused(STOPPING.to_owned())),
        }
    }

    /// Pushes a report-like entry and journals the one it replaced.
    fn push_report_entry(&self, entry: WaitingDirective) -> ReportPush {
        let pushed = self.queue.push_report(entry);
        if let ReportPush::Replaced { replaced, .. } = &pushed {
            self.withdrawn(replaced, REPLACED);
        }
        pushed
    }

    /// Queues the objective of a new temporary agent for the temp itself
    /// (0020/FR-001): the creator is not the temp's parent, so the sender
    /// and descendant checks, the directive limits, and the hold check do
    /// not apply. It is recorded once, with the creator as actor, and the
    /// delivery thread types it when the temp is ready.
    ///
    /// # Errors
    /// `Invalid` when the text breaks the directive rules; `Refused` when a
    /// server stop has begun.
    pub fn queue_objective(
        &self,
        temp: AgentId,
        text: &str,
        creator: Actor,
    ) -> Result<usize, HierarchyApplicationError> {
        if let Err(error) = validate_directive_text(text) {
            return Err(self.journaled(temp, temp, text, error.into()));
        }
        let pushed = self.queue.push(WaitingDirective {
            sender: Sender::Agent(temp),
            target: temp,
            text: text.to_owned(),
            accepted_at: self.clock.steady_now(),
            origin: Origin::Objective { by: creator },
            from_temp: true,
        });
        let DirectivePush::Added { position } = pushed else {
            return Err(self.journaled(temp, temp, text, self.push_refusal(temp, pushed)));
        };
        self.journal.record_objective(creator, temp);
        Ok(position)
    }

    /// Queues the line that tells `parent` its temp ended, under the temp's
    /// one report place and the report share (0020/FR-007). It never types
    /// at once and takes no rate-window slot. Says whether it was queued:
    /// not when the queue has no room or the server is stopping.
    pub fn push_end_notice(&self, temp: AgentId, parent: AgentId, line: &str) -> bool {
        let notice = WaitingDirective {
            sender: Sender::Agent(temp),
            target: parent,
            text: line.to_owned(),
            accepted_at: self.clock.steady_now(),
            origin: Origin::EndNotice {
                text: line.to_owned(),
            },
            from_temp: true,
        };
        matches!(
            self.push_report_entry(notice),
            ReportPush::Added { .. } | ReportPush::Replaced { .. }
        )
    }

    /// Puts the directive of a schedule run in its target's queue, or types
    /// it at once when nothing waits there and the target is ready
    /// (0025/FR-009). The caller decides `skipped` for a target that is not
    /// running before the call, and journals every refusal and the run
    /// result; this records only what the target's terminal did to an
    /// accepted directive (`unsubmitted`, a later withdrawal), once, with the
    /// schedule as actor. A directive that waits is settled through the
    /// `ScheduledOutcomes` port; the answer of one typed at once is the
    /// return value.
    ///
    /// # Errors
    /// `Storage` when the tree or the target cannot be read; `Invalid`
    /// naming the rule when the text breaks the directive rules or the target
    /// is not running; `Refused` with the reason when the target's queue is
    /// full, a hold or the schedule window stops it, or a server stop has
    /// begun; `Conflict` carrying the writer's message when the text cannot
    /// be written.
    pub fn queue_scheduled(
        &self,
        directive: &ScheduledDirective,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        let target = directive.target;
        validate_directive_text(&directive.text)?;
        if !self
            .targets
            .is_running(target)
            .map_err(HierarchyApplicationError::Storage)?
        {
            let refusal = not_running_error(&*self.targets, target, self.name_of(target));
            return Err(HierarchyApplicationError::Invalid(refusal));
        }
        // Before the guard, so a full queue takes no slot of the schedule
        // window (as 0012 A6 does for agents).
        if self.queue.waiting_count(target) >= QUEUE_LIMIT {
            return Err(self.queue_full(target));
        }
        self.guard_scheduled_directive(target)?;
        self.accept_scheduled(directive)
    }

    /// Puts the objective of the temp that a schedule run just made in the
    /// temp's queue, or types it at once when the temp is ready. The run
    /// checked the holds before the create, and the objective counts toward
    /// no schedule window and no rate limit (0034/FR-004, A6).
    ///
    /// # Errors
    /// `Invalid` when the text breaks the directive rules; `Refused` when a
    /// server stop has begun; `Conflict` carrying the writer's message when
    /// the text cannot be written.
    pub fn queue_scheduled_objective(
        &self,
        directive: &ScheduledDirective,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        validate_directive_text(&directive.text)?;
        self.accept_scheduled(directive)
    }

    fn guard_scheduled_directive(&self, target: AgentId) -> Result<(), HierarchyApplicationError> {
        let Some(hold_guard) = &self.hold_guard else {
            return Ok(());
        };
        let snapshot = self.store.snapshot()?;
        hold_guard
            .guard_scheduled(AgentAction::Directive { target }, target, &snapshot.rows)
            .map_err(|refusal| HierarchyApplicationError::Refused(refusal.reason))
    }

    fn accept_scheduled(
        &self,
        directive: &ScheduledDirective,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        let target = directive.target;
        if self.queue.claim_empty(target, self.clock.steady_now()) {
            if self.targets.readiness(target) == Ok(Readiness::Ready) {
                return self.type_scheduled_now(directive);
            }
            self.queue.release(target);
        }
        let pushed = self.queue.push(WaitingDirective {
            sender: Sender::Schedule(directive.schedule),
            target,
            text: directive.text.clone(),
            accepted_at: self.clock.steady_now(),
            origin: Origin::Scheduled {
                run_id: directive.run_id,
            },
            from_temp: false,
        });
        let DirectivePush::Added { position } = pushed else {
            return Err(self.push_refusal(target, pushed));
        };
        Ok(DirectiveOutcome::Waiting { position })
    }

    fn type_scheduled_now(
        &self,
        directive: &ScheduledDirective,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        match self.type_claimed(directive.target, &directive.text, Some(&directive.text)) {
            Ok(Delivery::Submitted) => Ok(DirectiveOutcome::Submitted),
            Ok(Delivery::Unsubmitted) => {
                self.journal.record_scheduled(
                    directive.schedule,
                    directive.target,
                    &directive.text,
                    UNSUBMITTED,
                );
                Ok(DirectiveOutcome::Unsubmitted)
            }
            Err(message) => Err(HierarchyApplicationError::Conflict(message)),
        }
    }

    /// Puts the compaction run `run_id` in its target's queue with the
    /// compaction `command` as its text (0060/FR-004). It never types at
    /// once, so every run passes the re-check of `deliver_head`, and it
    /// counts in no rate window: the office is no agent. A run the person
    /// started (`by` is the person) checks no hold (0007/PB-1).
    pub fn queue_compaction(
        &self,
        target: AgentId,
        run_id: i64,
        by: Actor,
        command: &str,
    ) -> CompactionPush {
        if !self.targets.is_running(target).unwrap_or(false) {
            return CompactionPush::NotRunning;
        }
        if self.queue.waiting_count(target) >= QUEUE_LIMIT {
            return CompactionPush::Full;
        }
        if let Some(cover) = self.compaction_hold(target, by) {
            return CompactionPush::Held(cover);
        }
        let pushed = self.queue.push(WaitingDirective {
            sender: Sender::Office,
            target,
            text: command.to_owned(),
            accepted_at: self.clock.steady_now(),
            origin: Origin::Compaction { run_id, by },
            from_temp: false,
        });
        match pushed {
            DirectivePush::Added { position } => CompactionPush::Waiting { position },
            DirectivePush::Full => CompactionPush::Full,
            DirectivePush::Closed => CompactionPush::Closed,
        }
    }

    /// The place, counted from 1, of the waiting entry of compaction run
    /// `run_id`.
    #[must_use]
    pub fn compaction_place(&self, target: AgentId, run_id: i64) -> Option<usize> {
        self.queue.position_of(target, |waiting| {
            matches!(waiting.origin, Origin::Compaction { run_id: waiting_run, .. } if waiting_run == run_id)
        })
    }

    /// Takes every waiting compaction entry of `target` out and settles each
    /// as withdrawn with `reason`. A claimed head stays: its delivery round
    /// asks the gate. Answers how many it took.
    pub fn withdraw_compaction(&self, target: AgentId, reason: &str) -> usize {
        let taken = self.queue.take_matching(target, is_compaction);
        for directive in &taken {
            self.withdrawn(directive, reason);
        }
        taken.len()
    }

    /// Why a hold covers a rule run on `target`, or `None`; the run of the
    /// person has no hold rule.
    fn compaction_hold(&self, target: AgentId, by: Actor) -> Option<String> {
        if by == Actor::User {
            return None;
        }
        let hold_guard = self.hold_guard.as_ref()?;
        let snapshot = self.store.snapshot().ok()?;
        hold_guard.scheduled_cover(target, &snapshot.rows)
    }

    /// Types waiting directives whose target is ready, one per target, and
    /// withdraws the ones that may no longer be typed (0012/FR-001, FR-005).
    /// A delivery thread calls it on a short period while directives wait.
    pub fn deliver_waiting(&self) {
        for target in self.queue.targets_with_waiting() {
            self.deliver_next(target);
        }
    }

    /// Withdraws every waiting directive with `reason` and refuses every
    /// later one, as a normal server stop does (0012/FR-005).
    pub fn withdraw_all(&self, reason: &str) {
        self.close_task_steps();
        for directive in self.queue.close() {
            let reason = if is_compaction(&directive) {
                COMPACTION_SERVER_ENDED
            } else {
                reason
            };
            self.withdrawn(&directive, reason);
        }
    }

    /// Blocks until a directive waits or `timeout` passes, and says whether
    /// one waits.
    pub fn wait_for_waiting(&self, timeout: Duration) -> bool {
        self.queue.wait_for_work(timeout)
    }

    /// Types the directive now when nothing waits before it and the target
    /// is ready; otherwise puts it in the queue. The accepted directive is
    /// journaled once either way (PB-2).
    fn accept(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
        slot: Option<DirectiveSlot>,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        if self.queue.claim_empty(target, self.clock.steady_now()) {
            if self.targets.readiness(target) == Ok(Readiness::Ready) {
                return self.type_accepted(sender, target, text);
            }
            self.queue.release(target);
        }
        let position = self.push_directive(sender, target, text, Origin::Directive, slot)?;
        Ok(DirectiveOutcome::Waiting { position })
    }

    /// Puts an accepted directive at the end of its target's queue and
    /// journals it once (PB-2); answers its place.
    fn push_directive(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
        origin: Origin,
        slot: Option<DirectiveSlot>,
    ) -> Result<usize, HierarchyApplicationError> {
        let task = origin.task().cloned();
        let pushed = self.queue.push(WaitingDirective {
            sender: Sender::Agent(sender),
            target,
            text: text.to_owned(),
            accepted_at: self.clock.steady_now(),
            origin,
            from_temp: false,
        });
        // The count above was read under another lock; a second sender may
        // have filled the queue since (0012/FR-004). The refused directive
        // gives its slots back, so it counts toward no limit (0012/A6).
        let DirectivePush::Added { position } = pushed else {
            if pushed == DirectivePush::Full {
                self.release_slot(slot);
            }
            if let Some(task) = task {
                self.task_withdrawn(target, &task);
            }
            return Err(self.journaled(sender, target, text, self.push_refusal(target, pushed)));
        };
        self.journal.record(sender, target, text, None);
        Ok(position)
    }

    /// Ends the delivery of a task directive that left the queue untyped.
    fn task_withdrawn(&self, target: AgentId, task: &QueuedTask) {
        self.abandon_task_step(target, task);
        if let Some(registry) = &self.task_registry {
            registry.withdrawn(&task.delivery_id);
        }
    }

    /// Ends the delivery of a task directive whose text was typed: submitted
    /// when the Enter followed, otherwise as untyped.
    fn task_typed(&self, task: &QueuedTask, delivery: Delivery) {
        let Some(registry) = &self.task_registry else {
            return;
        };
        match delivery {
            Delivery::Submitted => registry.submitted(&task.delivery_id),
            Delivery::Unsubmitted => registry.withdrawn(&task.delivery_id),
        }
    }

    /// The fast path: types a directive that never waited.
    fn type_accepted(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        match self.type_claimed(target, text, Some(text)) {
            Ok(Delivery::Submitted) => {
                self.journal.record(sender, target, text, None);
                Ok(DirectiveOutcome::Submitted)
            }
            Ok(Delivery::Unsubmitted) => {
                self.journal.record(sender, target, text, None);
                self.journal.record(sender, target, text, Some(UNSUBMITTED));
                Ok(DirectiveOutcome::Unsubmitted)
            }
            Err(message) => Err(self.journaled(
                sender,
                target,
                text,
                HierarchyApplicationError::Conflict(message),
            )),
        }
    }

    /// Delivers `input` under the target's claim and ends it. The receipt
    /// comes before the claim ends, so the order of deliveries to one target
    /// is the order of its receipts (0011 D2); only a submitted directive is
    /// a received task (0012 PB-3), with `task_text` as its task, never a
    /// report (0015 PB-3), which passes none.
    fn type_claimed(
        &self,
        target: AgentId,
        input: &str,
        task_text: Option<&str>,
    ) -> Result<Delivery, String> {
        let delivery = self.writer.deliver(target, input);
        if let (Some(task_text), Ok(Delivery::Submitted)) = (task_text, &delivery) {
            self.receipt.received(target, task_text);
        }
        self.queue.finish(target, self.clock.steady_now());
        delivery
    }

    /// How many directives and reports wait in the target's queue.
    #[must_use]
    pub fn waiting_count(&self, target: AgentId) -> usize {
        self.queue.waiting_count(target)
    }

    /// The failed start left the target stopped, which reads as gone; the
    /// one more run starts it anyway (FR-006, D9). A target that sleeps
    /// stays gone, and one that runs again waits as any target does, so the
    /// retry never stops a run that a person started.
    fn after_failed_start(
        &self,
        head: &WaitingDirective,
        readiness: Result<Readiness, String>,
    ) -> Result<Readiness, String> {
        match readiness {
            Ok(Readiness::Gone)
                if self.retries_start(head) && !self.targets.is_asleep(head.target) =>
            {
                Ok(Readiness::Ready)
            }
            other => other,
        }
    }

    /// One delivery round for one target: withdraws what expired, then
    /// types, withdraws, or keeps the head.
    fn deliver_next(&self, target: AgentId) {
        let claim = self.queue.claim_head(target, self.clock.steady_now());
        for directive in &claim.expired {
            self.withdrawn(directive, EXPIRED);
        }
        let Some(head) = claim.head else {
            return;
        };
        let readiness = if self.delivers_in_steps(&head) {
            self.targets.readiness_for_task(target)
        } else {
            self.targets.readiness(target)
        };
        match self.after_failed_start(&head, readiness) {
            Ok(Readiness::Ready) => self.deliver_head(&head),
            Ok(Readiness::Gone) => {
                self.queue.release(target);
                let name = self.name_of(target);
                let reason = if self.targets.is_asleep(target) {
                    HierarchyError::Asleep { name }.to_string()
                } else {
                    format!("{name} is no longer running")
                };
                for directive in self.queue.drain(target) {
                    self.withdrawn(&directive, &reason);
                }
            }
            Ok(Readiness::Busy) | Err(_) => self.queue.release(target),
        }
    }

    fn deliver_head(&self, head: &WaitingDirective) {
        let target = head.target;
        match self.recheck(head) {
            Recheck::Unreadable => self.queue.release(target),
            Recheck::Refused(reason) => self.withdraw_head(head, &reason),
            Recheck::Skipped(reason) => self.skip_head(head, reason),
            Recheck::Allowed => {
                if let (Some(task), Some(opener)) = (head.origin.task(), &self.task_opener) {
                    self.deliver_task_step(head, task, opener.as_ref());
                    return;
                }
                // Not taken: a server stop withdrew it, so it stays untyped.
                if !self.queue.take_head(head) {
                    self.queue.release(target);
                    return;
                }
                let carries_task = head.origin.report_text().is_none() && !is_compaction(head);
                let task_text = carries_task.then_some(head.text.as_str());
                let typed = self.type_claimed(target, &head.text, task_text);
                self.settle_typed(head, typed);
            }
        }
    }

    /// Takes the head out of the queue and records why it was not typed.
    fn withdraw_head(&self, head: &WaitingDirective, reason: &str) {
        let taken = self.queue.take_head(head);
        self.queue.release(head.target);
        // Not taken: a server stop withdrew it and recorded why.
        if taken {
            self.withdrawn(head, reason);
        }
    }

    /// Takes a compaction head out untyped because the gate skipped it.
    fn skip_head(&self, head: &WaitingDirective, reason: String) {
        let taken = self.queue.take_head(head);
        self.queue.release(head.target);
        // Not taken: a server stop withdrew it and settled it.
        if taken {
            self.settle_compaction(head, CompactionOutcome::Skipped(reason));
        }
    }

    /// Records how the typing of a head that left the queue went.
    fn settle_typed(&self, head: &WaitingDirective, typed: Result<Delivery, String>) {
        if let (Some(task), Ok(delivery)) = (head.origin.task(), &typed) {
            self.task_typed(task, *delivery);
        }
        match typed {
            Ok(Delivery::Submitted) => self.settle(head, ScheduledOutcome::Submitted),
            Ok(Delivery::Unsubmitted) => {
                self.record_failure(head, UNSUBMITTED);
                self.settle(head, ScheduledOutcome::Unsubmitted(UNSUBMITTED.to_owned()));
            }
            Err(message) => {
                self.withdrawn(head, &format!("the text could not be typed: {message}"));
            }
        }
    }

    /// Runs the tree rule and the hold check again for a directive that
    /// waited. The hold check counts nothing (0012 A6). A report's tree rule
    /// is that its sender is still a child of the target (0015/FR-005). The
    /// objective of a temp the person created is the person's own action,
    /// which no hold stops (0007/PB-1).
    fn recheck(&self, head: &WaitingDirective) -> Recheck {
        let Ok(snapshot) = self.store.snapshot() else {
            return Recheck::Unreadable;
        };
        if let Some(reason) = self
            .tree_refusal(head, &snapshot.rows)
            .or_else(|| self.owner_refusal(head))
        {
            return Recheck::Refused(reason);
        }
        match self.hold_reason(head, &snapshot.rows) {
            Some(reason) => Recheck::Refused(reason),
            None => self.gate_answer(head),
        }
    }

    /// Why a hold stops a waiting entry now, or `None`. The person's own
    /// objective and the person's compaction run are stopped by no hold
    /// (0007/PB-1).
    fn hold_reason(&self, head: &WaitingDirective, rows: &[TreeRow]) -> Option<String> {
        if matches!(
            head.origin,
            Origin::Objective { by: Actor::User }
                | Origin::Compaction {
                    by: Actor::User,
                    ..
                }
        ) {
            return None;
        }
        let guard = self.hold_guard.as_ref()?;
        match head.sender {
            Sender::Agent(sender) => guard.refusal(sender, head.target, rows),
            Sender::Schedule(_) => guard.scheduled_refusal(head.target, rows),
            Sender::Office => guard.scheduled_cover(head.target, rows),
        }
    }

    /// The last check of a compaction head: the compaction module may still
    /// skip or withdraw the run. Any other entry passes.
    fn gate_answer(&self, head: &WaitingDirective) -> Recheck {
        let (Origin::Compaction { run_id, .. }, Some(links)) = (&head.origin, &self.compaction)
        else {
            return Recheck::Allowed;
        };
        match links.gate.before_typing(*run_id) {
            GateAnswer::Type => Recheck::Allowed,
            GateAnswer::Skip(reason) => Recheck::Skipped(reason),
            GateAnswer::Withdraw(reason) => Recheck::Refused(reason),
        }
    }

    /// Why the schedule that made a waiting directive no longer allows it, or
    /// `None` (0035/FR-009).
    fn owner_refusal(&self, head: &WaitingDirective) -> Option<String> {
        let Origin::Scheduled { run_id } = head.origin else {
            return None;
        };
        self.scheduled_outcomes.as_ref()?.refusal(run_id)
    }

    /// Why the tree no longer allows an entry, or `None`. An objective has
    /// no sender rule; a report or end notice of a removed temp stays, so
    /// its parent still reads it (0020/FR-007). A schedule has no place in
    /// the tree, and the person chose its target, so its entry stays when
    /// the tree changes (0025/A11).
    fn tree_refusal(&self, head: &WaitingDirective, rows: &[TreeRow]) -> Option<String> {
        let Sender::Agent(sender) = head.sender else {
            return None;
        };
        match head.origin {
            Origin::Objective { .. } | Origin::Scheduled { .. } | Origin::Compaction { .. } => None,
            Origin::Directive | Origin::TaskDirective(_) => {
                check_descendant(rows, sender, head.target)
                    .err()
                    .map(|error| error.to_string())
            }
            Origin::Report { .. } | Origin::EndNotice { .. } => {
                let is_child =
                    report_receiver(rows, sender, false) == ReportReceiver::Parent(head.target);
                let is_removed_temp =
                    head.from_temp && !rows.iter().any(|row| row.agent_id == sender);
                (!is_child && !is_removed_temp).then(|| {
                    format!(
                        "the sender is no longer a child of {}",
                        self.name_of(head.target)
                    )
                })
            }
        }
    }

    /// Records a directive that left the queue untyped, in the sender's and
    /// the target's records (0012/FR-005).
    fn withdrawn(&self, directive: &WaitingDirective, reason: &str) {
        if let Some(task) = directive.origin.task() {
            self.task_withdrawn(directive.target, task);
        }
        self.record_failure(directive, &format!("withdrawn before typing: {reason}"));
        self.settle(directive, ScheduledOutcome::Withdrawn(reason.to_owned()));
    }

    /// Tells the schedule module or the compaction module how an entry of
    /// theirs ended; any other entry has no run to tell.
    fn settle(&self, directive: &WaitingDirective, outcome: ScheduledOutcome) {
        match (&directive.origin, &self.scheduled_outcomes) {
            (Origin::Scheduled { run_id }, Some(outcomes)) => outcomes.settled(*run_id, outcome),
            (Origin::Compaction { .. }, _) => self.settle_compaction(directive, outcome.into()),
            _ => {}
        }
    }

    fn settle_compaction(&self, directive: &WaitingDirective, outcome: CompactionOutcome) {
        if let (Origin::Compaction { run_id, .. }, Some(links)) =
            (&directive.origin, &self.compaction)
        {
            links.outcomes.settled(*run_id, outcome);
        }
    }

    /// Records what went wrong with a waiting entry: a directive in the
    /// directive journal, a report in the report journal with its record
    /// text (0015/FR-009). A task directive's entry names its task (0052
    /// D12).
    fn record_failure(&self, directive: &WaitingDirective, failure: &str) {
        // The compaction module writes the one record of a run (0060/FR-006).
        if is_compaction(directive) {
            return;
        }
        let failure = &match directive.origin.task() {
            Some(task) => format!("task {}: {failure}", task.task_id),
            None => failure.to_owned(),
        };
        let sender = match directive.sender {
            Sender::Agent(sender) => sender,
            Sender::Schedule(schedule) => {
                self.journal
                    .record_scheduled(schedule, directive.target, &directive.text, failure);
                return;
            }
            Sender::Office => return,
        };
        match (directive.origin.report_text(), &self.report_journal) {
            (Some(record_text), Some(report_journal)) => {
                report_journal.refused(sender, Some(directive.target), record_text, failure);
            }
            _ => self
                .journal
                .record(sender, directive.target, &directive.text, Some(failure)),
        }
    }

    fn name_of(&self, target: AgentId) -> String {
        self.targets
            .name_of(target)
            .unwrap_or_else(|| target.to_string())
    }

    /// Records the attempt before the caller sees its outcome (FR-011): the
    /// action record carries every refusal with the text as sent and the
    /// reason, so the audit shows what was attempted.
    fn journaled(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
        error: HierarchyApplicationError,
    ) -> HierarchyApplicationError {
        self.journal
            .record(sender, target, text, Some(&error.to_string()));
        error
    }
}

fn is_compaction(directive: &WaitingDirective) -> bool {
    matches!(directive.origin, Origin::Compaction { .. })
}

#[path = "task_steps.rs"]
mod task_steps;

#[cfg(test)]
#[path = "send_directive_handler.tests.rs"]
mod tests;
