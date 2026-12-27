// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use hierarchy_domain::{
    EntryId, HierarchyError, ReportKind, TreeRow, check_descendant, is_descendant_of,
    validate_directive_text,
};
use kernel::{Actor, AgentId, ScheduleId, Timestamp};

use self::task_steps::TaskStep;
pub use self::waiting_list::{
    DisplaySender, EntryKind, ListedEntry, ListedReason, ListedTask, WaitingList,
};
use super::directive_queue::{
    AnswerEntry, AnswerPush, BrokenAt, DirectivePush, DirectiveQueue, EntryRefusal, Origin,
    QUEUE_LIMIT, QueuedTask, REPORT_SHARE, ReportPush, ReportRoom, Sender, TakeBackMiss,
    WaitingDirective, at_least,
};
use super::task_choice::{TaskChoice, TaskRequest, choose_task, register};
use crate::commands::archive::ArchivingList;
use crate::commands::hold::{DirectiveSlot, HoldService, ReportSlot, ScheduledSlot};
use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::HierarchyStore;
use crate::common::ports::{
    AnswerOutcomes, AnswerSessions, BriefingTexts, Delivery, DirectiveClock, DirectiveJournal,
    DirectiveReceipt, DirectiveTarget, DirectiveWriter, EntryWakeCause, HeldLine, KeptChange,
    KeptEntryStore, KeptRow, KeptRowKey, KeptStoreAlerts, NameCommands, PersonChange,
    PersonMessageOutcomes, Readiness, ReceiverWakes, Receiving, ReportJournal, ScheduledOutcome,
    ScheduledOutcomes, StartBriefing, StartHolds, TaskRegistry, TaskSessionOpener, TempObjectives,
    WaitCause,
};

/// How an accepted entry reaches its receiver (0059/D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// The receiver runs: the entry is typed under the delivery conditions.
    AtOnce,
    /// The receiver is asleep or going to sleep: the entry waits for a wake
    /// and nothing is typed into a CLI that is ending.
    AfterWake,
}

/// How a directive or a report reaches `target`, or why it cannot: a receiver
/// that is asleep and cannot continue, or that does not run, refuses it
/// (0059/FR-001, PB-3).
pub(crate) fn arrival_at(
    targets: &dyn DirectiveTarget,
    target: AgentId,
) -> Result<Arrival, HierarchyApplicationError> {
    let receiving = targets
        .receiving(target)
        .map_err(HierarchyApplicationError::Storage)?;
    let name = || {
        targets
            .name_of(target)
            .unwrap_or_else(|| target.to_string())
    };
    match receiving {
        Receiving::Runs => Ok(Arrival::AtOnce),
        Receiving::Wakes { .. } => Ok(Arrival::AfterWake),
        Receiving::CannotContinue { reason } => Err(HierarchyApplicationError::Invalid(
            HierarchyError::AsleepCannotContinue {
                name: name(),
                reason,
            },
        )),
        Receiving::NotRunning => Err(HierarchyApplicationError::Invalid(not_running_error(
            targets,
            target,
            name(),
        ))),
    }
}

/// Why a target that does not run refuses a directive or a report: asleep
/// (0018), or plainly not running.
fn not_running_error(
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

/// Why the Briefing section says that a briefing update was not given.
const BRIEFING_BUILD_FAILED: &str = "the briefing could not be built";
const BRIEFING_NOT_SHOWN: &str = "the briefing was typed but did not show at the input line";
const BRIEFING_INTERRUPTED: &str =
    "the briefing was typed but a person pressed Ctrl+C before its Enter";

/// The record text of a directive that was typed but got no Enter
/// (0012/FR-003).
pub(crate) const UNSUBMITTED: &str =
    "typed but not submitted: the text did not show at the input line";

/// The record text of a directive that a person interrupted before its Enter
/// (0110/FR-002).
pub(crate) const INTERRUPTED: &str = "typed but not submitted: a person pressed Ctrl+C";

/// The reason a directive that waited too long is withdrawn (0012/FR-005).
const EXPIRED: &str = "not typed within 10 minutes";

/// The refusal of a directive sent while the server stops (0012/FR-005).
const STOPPING: &str = "the office server is stopping";

/// The fixed words of the refusal of an entry that the store could not keep;
/// the store's own message goes to the log and to the alerts only (0063/D3).
const NOT_KEPT: &str = "the office could not keep the entry";

/// The reason of an entry that waited kept for 24 hours without the target
/// running again (0063/D5).
const KEPT_TOO_LONG: &str = "the target did not run again within 24 hours";

/// The reason of an entry whose target no longer exists (0063/D5).
const TARGET_DELETED: &str = "the target was deleted";

/// Why a waiting directive or report that waits for an archived agent, or
/// that one sent, was withdrawn (0044/FR-002).
const ARCHIVED_WITHDRAWAL: &str = "the agent was archived";

/// The least time between two rechecks of the entries that one target keeps,
/// so a target that stays down costs one tree read a second at most
/// (0063/D5).
const KEPT_RECHECK_PERIOD: Duration = Duration::from_secs(1);

/// The run result reason and the record text of a scheduled entry whose
/// typing the end of the server cut off (0063 contracts section 4).
const CUT_OFF_REASON: &str = "the background server ended during typing";

/// The reason when an entry left the queue because its delivery round
/// panicked.
const ROUND_BROKE: &str = "the office had an internal error";

/// Runs one typing. A panic in it is a failed typing, so the steps after a
/// typing run and nothing of the target stays taken.
fn typed_or_broken(
    type_text: impl FnOnce() -> Result<Delivery, String>,
) -> Result<Delivery, String> {
    panic::catch_unwind(AssertUnwindSafe(type_text)).unwrap_or_else(|_| Err(ROUND_BROKE.to_owned()))
}

/// The reason that the record of an answer gives when the person takes it
/// out of the waiting list (0055/D5).
const WITHDRAWN_BY_PERSON: &str = "withdrawn by the person";

/// The reason that the record of an answer gives when the agent left the
/// conversation that the answer replies in (0055/FR-003).
const SESSION_CHANGED: &str = "the agent started a new session";

/// The reason that the record of an answer or a references message gives when
/// its text was typed and did not show at the input line (0055/FR-003,
/// 0091/D12).
const TYPED_NOT_SHOWN: &str = "the text did not show at the input line";
const TYPED_INTERRUPTED: &str = "a person pressed Ctrl+C before the Enter";

/// The reason of a name command that a server end dropped (0102/FR-003).
const SERVER_ENDED: &str = "the background server ended";

/// The reason of a name command whose place a newer rename took.
const RENAMED_AGAIN: &str = "replaced by a newer rename";

/// The reason of a name command that did not show at the input line twice.
const NAME_NOT_SHOWN: &str =
    "the CLI did not show the name command; the office removed its text again";

/// The reason of a name command that found the person at the line and could
/// not wait again, because a newer rename waits or the queue has closed.
const LINE_IN_USE: &str =
    "the person was at the input line, and the name command could not wait again";

/// The refusal of a name command to a host that types none.
const NO_NAME_COMMANDS: &str = "this office types no name commands";

/// The refusal of a second answer to one target (0055/FR-002).
const ANSWER_WAITS: &str =
    "an answer waits for this agent; edit or withdraw it in the waiting list";

/// Why a waiting report left the queue: its sender sent a newer one
/// (0015/FR-010).
const REPLACED: &str = "replaced by a newer report";

/// A report to a parent, ready for the parent's queue (0015/FR-004). `line`
/// is the heading and the text, `record_text` the kind and the text, both in
/// visible form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParentReport {
    pub sender: AgentId,
    pub parent: AgentId,
    pub line: String,
    pub record_text: String,
    /// The kind the record text starts with; the waiting list shows it apart
    /// from the report's own words (0058/D5).
    pub kind: ReportKind,
    /// How the report reaches the parent: typed under the delivery conditions,
    /// or after a wake of an asleep parent (0059/FR-001).
    pub arrival: Arrival,
}

/// One directive of a schedule run, ready for its target's queue
/// (0025/FR-009). `run_id` is the run of the schedule module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledDirective {
    pub schedule: ScheduleId,
    /// The schedule's name at the run, which its waiting entry shows as the
    /// sender (0058/D6).
    pub schedule_name: String,
    pub target: AgentId,
    pub text: String,
    pub run_id: i64,
}

/// A message of the person that the queue took, an answer (0055) or a
/// references message (0091): the entry as queued, with its id for the item
/// or the event and its text for the record, and its place counted from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedAnswer {
    pub entry: WaitingDirective,
    pub position: usize,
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
    /// Typed, but a person pressed Ctrl+C before the Enter (0110/FR-002).
    Interrupted,
    /// In the queue of a receiver that is asleep or going to sleep, at this
    /// place counted from 1; the office wakes it (0059/FR-001).
    WaitingForWake { position: usize },
}

/// What `queue_scheduled` did for a schedule run (0059/D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduledQueue {
    Outcome(DirectiveOutcome),
    /// The target is asleep or going to sleep and the run holds no claim on
    /// its wake: nothing was pushed, so the run looks at the target again.
    Asleep,
}

/// An entry the queue took: its id and its place counted from 1.
struct QueuedEntry {
    entry_id: EntryId,
    position: usize,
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
    /// The tree cannot be read, or an archive that names the sender or the
    /// target runs; the directive keeps waiting.
    Unreadable,
}

/// What a directive passed at `admitted`: the tree it read and how it reaches
/// its target.
struct Admitted {
    rows: Vec<TreeRow>,
    arrival: Arrival,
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
    /// The agents of an archive that runs now: nothing waiting for or from
    /// one of them is typed until the archive ends (0044 D5).
    archiving: Option<ArchivingList>,
    report_journal: Option<Arc<dyn ReportJournal>>,
    scheduled_outcomes: Option<Arc<dyn ScheduledOutcomes>>,
    answer_outcomes: Option<Arc<dyn AnswerOutcomes>>,
    person_message_outcomes: Option<Arc<dyn PersonMessageOutcomes>>,
    answer_sessions: Option<Arc<dyn AnswerSessions>>,
    name_commands: Option<Arc<dyn NameCommands>>,
    task_registry: Option<Arc<dyn TaskRegistry>>,
    task_opener: Option<Arc<dyn TaskSessionOpener>>,
    temp_objectives: Option<Arc<dyn TempObjectives>>,
    /// Wakes a receiver that is asleep or going to sleep after an entry for it
    /// was accepted (0059/FR-001). Without it nothing wakes.
    receiver_wakes: Option<Arc<dyn ReceiverWakes>>,
    /// Where each task directive at a queue head stands between its two
    /// steps, by delivery id (0052 D8).
    task_steps: Mutex<HashMap<String, TaskStep>>,
    /// Set under the `task_steps` lock when a server stop ends the steps: a
    /// step kept after it would have no delivery left to finish it.
    task_steps_closed: AtomicBool,
    /// Held while a task session opens. The starts of agents come one after
    /// another anyway, and a server stop then waits for one start at most.
    /// Nobody waits for it: see `try_task_opening`.
    task_opening: Mutex<()>,
    /// Held by the person's withdraw and edit from the check to the last
    /// record, so two quick changes from two windows never write their
    /// records out of order (0058/D8a). The queue lock stays short inside it.
    person_changes: Mutex<()>,
    /// When the entries of each target that keeps its entries were last
    /// rechecked, on the steady clock (0063/D5).
    kept_rechecks: Mutex<HashMap<AgentId, Timestamp>>,
    /// The runs of restored scheduled entries whose run or schedule no longer
    /// exists, so no run settles for them; the entry writes the one record of
    /// a typed run itself (0063/D10).
    orphan_runs: Mutex<HashSet<i64>>,
    /// The archived agents whose waiting entries the store could not remove
    /// at the archive; every pass of the delivery thread tries again
    /// (0044/FR-002).
    unwithdrawn_archived: Mutex<HashSet<AgentId>>,
    briefing_texts: Option<Arc<dyn BriefingTexts>>,
    /// For each agent, the compared text of the briefing that needs no
    /// update: the one being typed or typed last, or the one the person withdrew (0068/D8, PB-2).
    /// Its lock also makes the check and the push of an update one step.
    settled_briefings: Mutex<HashMap<AgentId, String>>,
    /// For each agent, its briefing update queued last and the compared text
    /// of that briefing, for a withdraw at which no briefing can be built.
    queued_briefings: Mutex<HashMap<AgentId, (EntryId, String)>>,
    /// For each agent, the queued entry that carries the briefing of its
    /// last start, which is typed even when it equals the given one: the new
    /// conversation has not seen it (0068 FR-002).
    start_briefings: Mutex<HashMap<AgentId, (EntryId, StartBriefing)>>,
    /// For each agent, the start whose briefing is not in the queue: a full
    /// queue or a failed build kept it out, or it left untyped. The watch
    /// queues it again (0068 D8, D9).
    unqueued_starts: Mutex<HashMap<AgentId, StartBriefing>>,
    /// For each agent whose session does not hold the given briefing, what it
    /// holds. It outlives the entry of the start, which the person can
    /// withdraw and whose typing can fail (0106/FR-001).
    sessions_without_given: Mutex<HashMap<AgentId, StartHolds>>,
}

/// The ports a `SendDirectiveHandler` talks to.
pub struct DirectivePorts {
    pub store: Arc<dyn HierarchyStore>,
    pub targets: Arc<dyn DirectiveTarget>,
    pub writer: Arc<dyn DirectiveWriter>,
    pub journal: Arc<dyn DirectiveJournal>,
    pub receipt: Arc<dyn DirectiveReceipt>,
    pub clock: Arc<dyn DirectiveClock>,
    /// Where every waiting entry is kept at each change of the queue
    /// (0063/D2).
    pub kept_store: Arc<dyn KeptEntryStore>,
    /// Where a failed write of the store is reported (0063/D3).
    pub kept_alerts: Arc<dyn KeptStoreAlerts>,
    /// Briefing texts and recording for briefing updates (0068/D8).
    pub briefing_texts: Option<Arc<dyn BriefingTexts>>,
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
            kept_store,
            kept_alerts,
            briefing_texts,
        } = ports;
        Self {
            store,
            targets,
            writer,
            journal,
            receipt,
            clock,
            queue: DirectiveQueue::with_store(kept_store, kept_alerts),
            hold_guard: None,
            archiving: None,
            report_journal: None,
            scheduled_outcomes: None,
            answer_outcomes: None,
            person_message_outcomes: None,
            answer_sessions: None,
            name_commands: None,
            task_registry: None,
            task_opener: None,
            temp_objectives: None,
            receiver_wakes: None,
            task_steps: Mutex::default(),
            task_steps_closed: AtomicBool::new(false),
            task_opening: Mutex::default(),
            person_changes: Mutex::new(()),
            kept_rechecks: Mutex::default(),
            orphan_runs: Mutex::default(),
            unwithdrawn_archived: Mutex::default(),
            briefing_texts,
            settled_briefings: Mutex::default(),
            queued_briefings: Mutex::default(),
            start_briefings: Mutex::default(),
            sessions_without_given: Mutex::default(),
            unqueued_starts: Mutex::default(),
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

    /// Keeps the stored objective of a temp in step with an edit of the entry
    /// that holds it (0058/D8). Without it an edit changes the entry only.
    #[must_use]
    pub fn with_temp_objectives(mut self, temp_objectives: Arc<dyn TempObjectives>) -> Self {
        self.temp_objectives = Some(temp_objectives);
        self
    }

    /// Wakes a receiver that is asleep or going to sleep once per accepted
    /// entry (0059/FR-001). Without it an accepted entry waits for a wake that
    /// another path starts, or for its 10 minutes.
    #[must_use]
    pub fn with_receiver_wakes(mut self, receiver_wakes: Arc<dyn ReceiverWakes>) -> Self {
        self.receiver_wakes = Some(receiver_wakes);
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

    /// Reports what became of an answer from Needs you (0055/D6); without it
    /// the outcomes of an answer are not recorded.
    #[must_use]
    pub fn with_answer_outcomes(mut self, outcomes: Arc<dyn AnswerOutcomes>) -> Self {
        self.answer_outcomes = Some(outcomes);
        self
    }

    /// Reports what became of a references message of the person (0091/D12);
    /// without it the outcomes of a references message are not recorded.
    #[must_use]
    pub fn with_person_message_outcomes(
        mut self,
        outcomes: Arc<dyn PersonMessageOutcomes>,
    ) -> Self {
        self.person_message_outcomes = Some(outcomes);
        self
    }

    /// Tells the handler which conversation each agent is in, so an answer
    /// to another conversation is never typed (0055/D6). Without it no answer
    /// is held back for its session.
    #[must_use]
    pub fn with_answer_sessions(mut self, sessions: Arc<dyn AnswerSessions>) -> Self {
        self.answer_sessions = Some(sessions);
        self
    }

    /// Types the name commands of renamed sessions (0102 D4). Without it
    /// every name command is refused.
    #[must_use]
    pub fn with_name_commands(mut self, name_commands: Arc<dyn NameCommands>) -> Self {
        self.name_commands = Some(name_commands);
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

    /// Keeps a waiting directive untyped while an archive that names its
    /// sender or its target runs; the archive's own withdrawal removes it
    /// once the archive is written, and a failed archive lets it go on.
    #[must_use]
    pub fn with_archiving(mut self, archiving: ArchivingList) -> Self {
        self.archiving = Some(archiving);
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
        let admitted = self.admitted(sender, target, text)?;
        let slot = self.reserve_slot(sender, target, text, &admitted.rows)?;
        self.accept(sender, target, text, slot, admitted.arrival)
    }

    /// Sends a directive as a task (0052/FR-001): the rules of `handle`,
    /// then the task rules, then one hold and rate-limit slot, as for any
    /// directive (PB-5). A new task is stored only once every rule passed.
    /// The task directive always waits in the queue, because its task
    /// session opens first (0052 D8), so the answer is `Waiting`, or
    /// `WaitingForWake` for a receiver that is asleep.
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
        let admitted = self.admitted(sender, target, text)?;
        let Some(registry) = &self.task_registry else {
            let refusal = HierarchyApplicationError::Refused(NO_TASKS.to_owned());
            return Err(self.journaled(sender, target, text, refusal));
        };
        let choice = choose_task(request, registry.as_ref())
            .map_err(|error| self.journaled(sender, target, text, error))?;
        let slot = self.reserve_slot(sender, target, text, &admitted.rows)?;
        let task = match accept_task(registry.as_ref(), choice, sender, target) {
            Ok(task) => task,
            Err(error) => {
                self.release_slot(slot);
                return Err(self.journaled(sender, target, text, error));
            }
        };
        let task_id = task.task_id.clone();
        let queued =
            self.push_directive(sender, target, text, Origin::TaskDirective(task), slot)?;
        let cause = EntryWakeCause::Directive {
            sender,
            entry: queued.entry_id,
        };
        Ok(TaskDirectiveAnswer {
            task_id,
            outcome: self.after_push(admitted.arrival, target, cause, queued.position),
        })
    }

    /// The rules every directive passes before it takes a slot: the target
    /// sits in the sender's subtree, the text passes the directive rules,
    /// the target receives, and its queue has room. Answers the tree it read
    /// and how the entry reaches the target.
    fn admitted(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
    ) -> Result<Admitted, HierarchyApplicationError> {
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
        let arrival = arrival_at(&*self.targets, target)
            .map_err(|error| self.journaled(sender, target, text, error))?;
        // Before the hold guard, so a full queue never takes a rate-window
        // slot or feeds the automatic hold (0012 A6, 0007/FR-008).
        if self.queue.limited_count(target) >= QUEUE_LIMIT {
            return Err(self.journaled(sender, target, text, self.queue_full(target)));
        }
        Ok(Admitted {
            rows: snapshot.rows,
            arrival,
        })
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

    fn release_report(&self, slot: Option<ReportSlot>) {
        if let (Some(slot), Some(hold_guard)) = (slot, &self.hold_guard) {
            hold_guard.release_report(slot);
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
        let arrival = report.arrival;
        let room = self.queue.report_room(report.parent, report.sender);
        self.check_report_room(report.parent, room)?;
        let report_slot = match &self.hold_guard {
            Some(hold_guard) => {
                match hold_guard.reserve_report(report.sender, Some(report.parent), rows) {
                    Ok(slot) => Some(slot),
                    Err(refusal) => return Err(HierarchyApplicationError::Refused(refusal.reason)),
                }
            }
            None => None,
        };
        if arrival == Arrival::AtOnce
            && room == ReportRoom::Add
            && self
                .queue
                .claim_empty(report.parent, self.clock.steady_now())
        {
            if self.queue.is_closed() {
                self.queue.release(report.parent);
                self.release_report(report_slot);
                return Err(HierarchyApplicationError::Refused(STOPPING.to_owned()));
            }
            if let Some(_line) = self.free_line(report.parent) {
                return self.type_report_now(report);
            }
            self.queue.release(report.parent);
        }
        match self.queue_report(report) {
            Ok(outcome) => Ok(outcome),
            Err(error) => {
                if matches!(error, HierarchyApplicationError::Storage(_)) {
                    self.release_report(report_slot);
                }
                Err(error)
            }
        }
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
            DirectivePush::NotKept => HierarchyApplicationError::Storage(NOT_KEPT.to_owned()),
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
            Ok(Delivery::Interrupted) => Ok(DirectiveOutcome::Interrupted),
            Err(message) => Err(HierarchyApplicationError::Conflict(message)),
        }
    }

    fn queue_report(
        &self,
        report: &ParentReport,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        let waiting = self.entry(
            Sender::Agent(report.sender),
            self.name_of(report.sender),
            report.parent,
            &report.line,
            Origin::Report {
                text: report.record_text.clone(),
                kind: report.kind,
            },
            self.targets.is_temp(report.sender),
        );
        let cause = EntryWakeCause::Report {
            sender: report.sender,
            entry: waiting.entry_id,
        };
        match self.push_report_entry(waiting) {
            ReportPush::Added { position } | ReportPush::Replaced { position, .. } => {
                Ok(self.after_push(report.arrival, report.parent, cause, position))
            }
            // The queue filled between the room check and the push.
            ReportPush::Refused(room) => Err(self.no_room(report.parent, room)),
            ReportPush::Closed => Err(HierarchyApplicationError::Refused(STOPPING.to_owned())),
            ReportPush::NotKept => Err(HierarchyApplicationError::Storage(NOT_KEPT.to_owned())),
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
        let pushed = self.queue.push(self.entry(
            Sender::Agent(temp),
            self.actor_name(creator),
            temp,
            text,
            Origin::Objective { by: creator },
            true,
        ));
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
        let notice = self.entry(
            Sender::Agent(temp),
            self.name_of(temp),
            parent,
            line,
            Origin::EndNotice {
                text: line.to_owned(),
            },
            true,
        );
        matches!(
            self.push_report_entry(notice),
            ReportPush::Added { .. } | ReportPush::Replaced { .. }
        )
    }

    /// Queues the office line that tells `asker` the outcome of its
    /// confirmation request (0074 D4), typed under the delivery conditions
    /// like a directive. It passes no sender rule, no hold, and no rate
    /// window. Says whether it was queued: not when the queue is full or
    /// the server is stopping; the asker still reads the outcome.
    pub fn push_office_notice(&self, asker: AgentId, line: &str) -> bool {
        let notice = self.entry(
            Sender::Person,
            String::new(),
            asker,
            line,
            Origin::OfficeNotice {
                text: line.to_owned(),
            },
            false,
        );
        matches!(self.queue.push(notice), DirectivePush::Added { .. })
    }

    /// Queues the startup report of a CEO (0088/FR-006), typed under the
    /// delivery conditions like a directive. It wakes nobody and passes no
    /// sender rule, hold, or rate window; the kept store drops it at a
    /// restart. Says whether it was queued.
    pub fn push_startup_report(&self, ceo: AgentId, text: &str) -> bool {
        let report = self.entry(
            Sender::Office,
            String::new(),
            ceo,
            text,
            Origin::StartupReport {
                text: text.to_owned(),
            },
            false,
        );
        matches!(self.queue.push(report), DirectivePush::Added { .. })
    }

    /// Puts the person's answer at the end of its target's queue, never typed
    /// at once: the delivery loop types it under the delivery conditions
    /// (0055/D5). The caller has checked the text and the item, and records
    /// the accept; an answer is outside the cap, the holds, and the rate
    /// windows.
    ///
    /// # Errors
    /// `Refused` when an answer to the target waits already or a server stop
    /// has begun; `Storage` when the store could not keep the entry.
    pub fn queue_answer(
        &self,
        target: AgentId,
        text: &str,
        answer: AnswerEntry,
    ) -> Result<QueuedAnswer, HierarchyApplicationError> {
        let entry = self.entry(
            Sender::Person,
            String::new(),
            target,
            text,
            Origin::Answer(answer),
            false,
        );
        match self.queue.push_answer(entry.clone()) {
            AnswerPush::Added { position } => Ok(QueuedAnswer { entry, position }),
            AnswerPush::AlreadyWaiting => {
                Err(HierarchyApplicationError::Refused(ANSWER_WAITS.to_owned()))
            }
            AnswerPush::Closed => Err(HierarchyApplicationError::Refused(STOPPING.to_owned())),
            AnswerPush::NotKept => Err(HierarchyApplicationError::Storage(NOT_KEPT.to_owned())),
        }
    }

    /// Puts the person's references message at the end of its target's
    /// queue, never typed at once: the delivery loop types it under the
    /// delivery conditions (0091/D12). The caller has checked the text and
    /// records the accept; the entry counts toward `QUEUE_LIMIT`, and no hold
    /// and no rate window stops it (0091/A7).
    ///
    /// # Errors
    /// `Invalid` when the text breaks the directive rules; `Refused` when
    /// the queue is full or a server stop has begun; `Storage` when the
    /// store could not keep the entry.
    pub fn queue_references(
        &self,
        target: AgentId,
        text: &str,
    ) -> Result<QueuedAnswer, HierarchyApplicationError> {
        self.queue_person_message(target, text, Origin::References)
    }

    /// Puts the person's request to review a memory in its target's queue
    /// (0101/FR-009), as `queue_references` does with its message.
    ///
    /// # Errors
    /// The errors of `queue_references`.
    pub fn queue_review_request(
        &self,
        target: AgentId,
        text: &str,
    ) -> Result<QueuedAnswer, HierarchyApplicationError> {
        self.queue_person_message(target, text, Origin::MemoryReview)
    }

    /// Takes the review request `entry_id` back out of the queue of `target`
    /// because its review ended, and says whether it still waited there. The
    /// caller holds no lock of the queue.
    pub fn withdraw_review_request(
        &self,
        target: AgentId,
        entry_id: EntryId,
        reason: &str,
    ) -> bool {
        let _one_change = self
            .person_changes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.queue
            .remove_by_office(target, entry_id)
            .is_some_and(|removed| self.person_message_left(&removed, reason))
    }

    /// Takes the waiting directive of a schedule run back out of the queue of
    /// `target` because the review that it asks for ended (0101/FR-010). The
    /// run settles as withdrawn. The caller holds no lock of the queue.
    pub fn withdraw_run(&self, target: AgentId, run: i64, reason: &str) {
        let _one_change = self
            .person_changes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let is_of_run = |entry: &WaitingDirective| matches!(entry.origin, Origin::Scheduled { run_id, .. } if run_id == run);
        let waiting = self.queue.waiting_of(target);
        let entry = waiting.iter().find(|entry| is_of_run(entry));
        let removed = entry.and_then(|entry| self.queue.remove_by_office(target, entry.entry_id));
        if let Some(removed) = removed {
            self.withdrawn(&removed, reason);
        }
    }

    fn queue_person_message(
        &self,
        target: AgentId,
        text: &str,
        origin: Origin,
    ) -> Result<QueuedAnswer, HierarchyApplicationError> {
        validate_directive_text(text)?;
        let entry = self.entry(Sender::Person, String::new(), target, text, origin, false);
        match self.queue.push(entry.clone()) {
            DirectivePush::Added { position } => Ok(QueuedAnswer { entry, position }),
            refused => Err(self.push_refusal(target, refused)),
        }
    }

    /// Takes the answer `entry_id` back out of its target's queue because the
    /// item that it belongs to could not keep it: the row is deleted first.
    ///
    /// # Errors
    /// `NotWaiting` when the delivery took the entry for typing already, and
    /// `RowKept` when its row could not be deleted; the answer is typed then
    /// (0055/D10).
    pub fn take_back_answer(&self, target: AgentId, entry_id: EntryId) -> Result<(), TakeBackMiss> {
        self.queue.take_back(target, entry_id)
    }

    /// Refuses a second answer to `target` while one waits or is being typed.
    ///
    /// # Errors
    /// `Refused` with the reason of contracts section 2.
    pub fn check_no_answer_waits(&self, target: AgentId) -> Result<(), HierarchyApplicationError> {
        if self.queue.has_answer(target) {
            return Err(HierarchyApplicationError::Refused(ANSWER_WAITS.to_owned()));
        }
        Ok(())
    }

    /// Puts the directive of a schedule run in its target's queue, or types
    /// it at once when nothing waits there and the target is ready
    /// (0025/FR-009). The caller decides `skipped` for a target that is not
    /// running before the call, and journals every refusal and the run
    /// result; this records only what the target's terminal did to an
    /// accepted directive (`unsubmitted`, a later withdrawal), once, with the
    /// schedule as actor. A directive that waits is settled through the
    /// `ScheduledOutcomes` port; the answer of one typed at once is the
    /// return value. `joined` says the run holds a claim on the wake of a
    /// target that is asleep: without it such a target is not queued for and
    /// the answer is `Asleep`.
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
        joined: bool,
    ) -> Result<ScheduledQueue, HierarchyApplicationError> {
        let target = directive.target;
        validate_directive_text(&directive.text)?;
        let arrival = match arrival_at(&*self.targets, target) {
            // A run that joined the wake goes into its queue and keeps its
            // fallback, which starts a new session (0025/FR-010, 0059/PB-4).
            Err(HierarchyApplicationError::Invalid(HierarchyError::AsleepCannotContinue {
                ..
            })) if joined => Arrival::AfterWake,
            other => other?,
        };
        // The run owns its claim on the wake, so an entry pushed with no claim
        // behind it would wait for a wake that nobody starts (0059/D5).
        if arrival == Arrival::AfterWake && !joined {
            return Ok(ScheduledQueue::Asleep);
        }
        // Before the guard, so a full queue takes no slot of the schedule
        // window (as 0012 A6 does for agents).
        if self.queue.limited_count(target) >= QUEUE_LIMIT {
            return Err(self.queue_full(target));
        }
        let scheduled_slot = self.reserve_scheduled_directive(target)?;
        let outcome = self.accept_scheduled(directive, false, arrival);
        if let Err(HierarchyApplicationError::Storage(_)) = &outcome {
            self.release_scheduled(scheduled_slot);
        }
        outcome.map(|outcome| match outcome {
            DirectiveOutcome::Waiting { position } if self.waits_for_wake(arrival, target) => {
                ScheduledQueue::Outcome(DirectiveOutcome::WaitingForWake { position })
            }
            other => ScheduledQueue::Outcome(other),
        })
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
        self.accept_scheduled(directive, true, Arrival::AtOnce)
    }

    fn reserve_scheduled_directive(
        &self,
        target: AgentId,
    ) -> Result<Option<ScheduledSlot>, HierarchyApplicationError> {
        let Some(hold_guard) = &self.hold_guard else {
            return Ok(None);
        };
        let snapshot = self.store.snapshot()?;
        match hold_guard.reserve_scheduled(target, &snapshot.rows) {
            Ok(slot) => Ok(Some(slot)),
            Err(refusal) => Err(HierarchyApplicationError::Refused(refusal.reason)),
        }
    }

    fn release_scheduled(&self, slot: Option<ScheduledSlot>) {
        if let (Some(slot), Some(hold_guard)) = (slot, &self.hold_guard) {
            hold_guard.release_scheduled(slot);
        }
    }

    fn accept_scheduled(
        &self,
        directive: &ScheduledDirective,
        objective: bool,
        arrival: Arrival,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        let target = directive.target;
        if arrival == Arrival::AtOnce && self.queue.claim_empty(target, self.clock.steady_now()) {
            if self.queue.is_closed() {
                self.queue.release(target);
                return Err(self.push_refusal(target, DirectivePush::Closed));
            }
            if let Some(_line) = self.free_line(target) {
                return self.type_scheduled_now(directive);
            }
            self.queue.release(target);
        }
        let pushed = self.queue.push(self.entry(
            Sender::Schedule(directive.schedule),
            directive.schedule_name.clone(),
            target,
            &directive.text,
            Origin::Scheduled {
                run_id: directive.run_id,
                objective,
            },
            false,
        ));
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
                self.record_scheduled(directive, UNSUBMITTED);
                Ok(DirectiveOutcome::Unsubmitted)
            }
            Ok(Delivery::Interrupted) => {
                self.record_scheduled(directive, INTERRUPTED);
                Ok(DirectiveOutcome::Interrupted)
            }
            Err(message) => Err(HierarchyApplicationError::Conflict(message)),
        }
    }

    fn record_scheduled(&self, directive: &ScheduledDirective, reason: &str) {
        self.journal.record_scheduled(
            directive.schedule,
            directive.target,
            &directive.text,
            reason,
        );
    }

    /// Types waiting directives whose target is ready, one per target, and
    /// withdraws the ones that may no longer be typed (0012/FR-001, FR-005).
    /// The targets come one after another; a host that must not let one wait
    /// for another calls `deliver_next` for each on a thread of its own.
    pub fn deliver_waiting(&self) {
        self.queue.retry_unremoved();
        for target in self.targets_to_deliver() {
            self.deliver_next(target);
        }
    }

    /// The targets for which a delivery round has work.
    #[must_use]
    pub fn targets_to_deliver(&self) -> Vec<AgentId> {
        self.queue.targets_with_waiting()
    }

    /// Ends the delivery for a normal server stop and keeps every waiting
    /// entry (0063/D8): no new typing starts, the typing in flight ends and
    /// its outcome is recorded, a task directive between its steps goes back
    /// to untyped, and the counts are saved. Waits at most `wait` for the
    /// deliveries in flight. Says what went wrong, in words for the server
    /// log; the stop goes on in every case.
    pub fn stop_for_server_end(&self, wait: Duration) -> Vec<String> {
        let mut problems = Vec::new();
        self.queue.close();
        if !self.queue.wait_until_idle(wait) {
            problems.push(format!(
                "a delivery did not end within {} seconds of the stop",
                wait.as_secs()
            ));
        }
        self.close_task_steps();
        self.end_open_task_steps();
        self.queue.retry_unremoved();
        if let Err(message) = self.save_counts() {
            problems.push(format!(
                "the counts of waiting entries were not saved: {message}"
            ));
        }
        if let Err(message) = self.checkpoint_log() {
            problems.push(format!("the write log was not truncated: {message}"));
        }
        problems
    }

    /// Puts each task directive that began its steps back to untyped and
    /// forgets its step, so it is opened again after the restart; an opened
    /// task session of it is abandoned (0063/D8 step 3).
    fn end_open_task_steps(&self) {
        for target in self.queue.targets_with_waiting() {
            for entry in self.queue.waiting_of(target) {
                let Some(task) = entry.origin.task() else {
                    continue;
                };
                if self.task_step(task).is_none() {
                    continue;
                }
                self.queue.end_typing_begun(target, entry.entry_id);
                self.abandon_task_step(target, task);
            }
        }
    }

    /// Closes the queue for a normal stop: nothing enters or is claimed, and
    /// every waiting entry stays kept (0063/D7).
    pub fn close_queue(&self) {
        self.queue.close();
    }

    /// Blocks until no delivery is in flight and no typed entry waits for
    /// its record, or `timeout` passes; says whether the queue is idle
    /// (0063/D8).
    pub fn wait_until_idle(&self, timeout: Duration) -> bool {
        self.queue.wait_until_idle(timeout)
    }

    /// The counted time of every entry whose count runs, for the checkpoint
    /// of the stored counts (0063/D6).
    #[must_use]
    pub fn entries_counting(&self, now: Timestamp) -> Vec<(EntryId, Duration)> {
        self.queue.entries_counting(now)
    }

    /// Lets the counts of `target`'s kept entries run and ends their
    /// `kept_since`; says whether the store took it (0063/D5).
    pub fn runs_again(&self, target: AgentId, now: Timestamp) -> bool {
        self.queue.runs_again(target, now)
    }

    /// Puts the entries that the start step kept back into their queues
    /// (0063/D9 step 10). `orphan_runs` are the runs of scheduled entries
    /// that no run settles for (0063/D10).
    pub fn restore(&self, rows: Vec<KeptRow>, kept_since_default: Timestamp, orphan_runs: &[i64]) {
        self.orphan_runs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(orphan_runs);
        self.queue.restore(rows, kept_since_default);
    }

    /// Records an entry whose typing the end of the server cut off: the
    /// action record shows it at the targets of its kind, the delivery of a
    /// task directive ends as cut off, and the run of a scheduled entry
    /// settles `unsubmitted` (0063/D9 step 5). An answer goes to
    /// `AnswerOutcomes` only (0055/D6), a references message to
    /// `PersonMessageOutcomes` only (0091/D12), and a briefing update has no record
    /// (0068/D8). The caller removes the row.
    pub fn cut_off_at_start(&self, entry: &WaitingDirective) {
        if entry.origin.is_briefing_update() {
            return;
        }
        if entry.origin.answer().is_some() {
            if let Some(outcomes) = &self.answer_outcomes {
                outcomes.cut_off(entry);
            }
            return;
        }
        if entry.origin.is_person_message() {
            if let Some(outcomes) = &self.person_message_outcomes {
                outcomes.cut_off(entry);
            }
            return;
        }
        self.journal.record_kept(entry, KeptChange::CutOff);
        if let (Some(task), Some(registry)) = (entry.origin.task(), &self.task_registry) {
            registry.cut_off(&task.delivery_id);
        }
        self.settle(
            entry,
            ScheduledOutcome::Unsubmitted(CUT_OFF_REASON.to_owned()),
        );
    }

    /// Gives the entries that the tree or a hold no longer allows, with
    /// their reasons, from one read of the tree; it writes nothing, so the
    /// caller removes the rows first and then calls `withdraw_at_start`
    /// (0063/D9 step 6). A tree that cannot be read refuses nothing: the kept
    /// recheck tries again every second.
    pub fn refused_at_start(
        &self,
        entries: &[WaitingDirective],
    ) -> Vec<(WaitingDirective, String)> {
        let Ok(snapshot) = self.store.snapshot() else {
            return Vec::new();
        };
        entries
            .iter()
            .filter_map(|entry| match self.recheck_at_start(entry, &snapshot.rows) {
                Recheck::Refused(reason) => Some((entry.clone(), reason)),
                Recheck::Allowed | Recheck::Unreadable => None,
            })
            .collect()
    }

    /// `recheck_against` at a server start, which ends every name command:
    /// the session it belongs to ended with the server (0102/FR-003).
    fn recheck_at_start(&self, entry: &WaitingDirective, rows: &[TreeRow]) -> Recheck {
        if entry.origin.rename().is_some() {
            return Recheck::Refused(SERVER_ENDED.to_owned());
        }
        self.recheck_against(entry, rows)
    }

    /// Records an entry that `refused_at_start` named, after its row was
    /// removed (0063/D9 step 6).
    pub fn withdraw_at_start(&self, entry: &WaitingDirective, reason: &str) {
        self.withdrawn_kept(entry, reason);
    }

    /// Removes the rows with these id texts at the start (0063/D9 step 7),
    /// in one transaction, and arms the write log checkpoint.
    ///
    /// # Errors
    /// The storage message; then no row left.
    pub fn remove_kept_rows(&self, keys: &[KeptRowKey]) -> Result<(), String> {
        self.queue.remove_raw_rows(keys)
    }

    /// Removes every row of a table that cannot be read (0063/D9 step 1) and
    /// arms the write log checkpoint.
    ///
    /// # Errors
    /// The storage message.
    pub fn clear_kept_rows(&self) -> Result<(), String> {
        self.queue.clear_rows()
    }

    /// Writes the counted time of every entry whose count runs; the delivery
    /// thread calls it every 30 seconds (0063/D6).
    ///
    /// # Errors
    /// The storage message.
    pub fn save_counts(&self) -> Result<(), String> {
        self.queue.save_counts(self.clock.steady_now())
    }

    /// Truncates the write log when an entry row was removed since the last
    /// call (0063/D6).
    ///
    /// # Errors
    /// The storage message; the next call tries again.
    pub fn checkpoint_log(&self) -> Result<(), String> {
        self.queue.checkpoint_log_after_removal()
    }

    /// Tries again to remove the rows of typed entries whose removal failed,
    /// and to withdraw the entries of archived agents that an archive could
    /// not withdraw; every pass of the delivery thread calls it (0063/D3,
    /// 0044/FR-002).
    pub fn retry_unremoved(&self) {
        self.queue.retry_unremoved();
        self.retry_archive_withdrawal();
    }

    /// An agent restored since its archive keeps its entries.
    fn retry_archive_withdrawal(&self) {
        let pending = std::mem::take(
            &mut *self
                .unwithdrawn_archived
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        let still_archived: Vec<AgentId> = pending
            .into_iter()
            .filter(|agent_id| self.targets.is_archived(*agent_id))
            .collect();
        if !still_archived.is_empty() {
            self.withdraw_for(&still_archived);
        }
    }

    /// Withdraws the waiting entry `entry_id` of `version` for the person
    /// (0058/D7): the office types no part of it, and the person's action is
    /// recorded once, never as a failure and never through the hold guard, so
    /// no rate slot is taken (PB-2). A task directive ends its delivery first,
    /// then the records follow with one writer per entry.
    ///
    /// # Errors
    /// The refusal of contracts section 4 that applies; nothing changes then.
    pub fn withdraw_by_person(
        &self,
        target: AgentId,
        entry_id: EntryId,
        version: u32,
    ) -> Result<(), EntryRefusal> {
        let _one_change = self
            .person_changes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        // Taken before the removal, so no watch pass queues the update again
        // between the two.
        let mut settled = self.settled_briefings();
        let entry = self.queue.remove_by_person(target, entry_id, version)?;
        if entry.origin.is_briefing_update() {
            // The text is built at delivery, so the briefing of now is the
            // one the person refused, even when the list showed an older one.
            let refused = self
                .briefing_texts
                .as_ref()
                .and_then(|texts| texts.current(target, self.session_holds(target)))
                .map(|briefing| briefing.compared_text)
                .or_else(|| self.compared_text_queued(target, entry_id))
                .unwrap_or_else(|| entry.text.clone());
            settled.insert(target, refused);
        }
        drop(settled);
        if let Some(task) = entry.origin.task() {
            self.task_withdrawn(target, task);
        }
        if self.person_message_withdrawn(&entry, WITHDRAWN_BY_PERSON) {
            return Ok(());
        }
        self.name_command_ended(&entry, WITHDRAWN_BY_PERSON);
        if !self.settled_withdrawn_by_person(&entry) {
            self.journal
                .record_by_person(&entry, PersonChange::Withdrawn);
        }
        Ok(())
    }

    /// Replaces the text of the waiting entry `entry_id` of `version` for the
    /// person (0058/D8) and answers the new version. The text is checked
    /// before the queue lock is taken and its verdict is reported only after
    /// the kind check, so the order of contracts section 4 holds. The office
    /// types the new text only; the task line shows it after the submit
    /// (PB-4). A temp objective is stored again, then the records follow. The
    /// schedule of a scheduled entry keeps its own text.
    ///
    /// # Errors
    /// The refusal of contracts section 4 that applies; nothing changes then.
    pub fn edit_by_person(
        &self,
        target: AgentId,
        entry_id: EntryId,
        version: u32,
        text: &str,
    ) -> Result<u32, EntryRefusal> {
        let text_check =
            validate_directive_text(text).map_err(|error| EntryRefusal::invalid_text(&error));
        let _one_change = self
            .person_changes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let waiting = self.queue.waiting_of(target);
        let asked = waiting.iter().find(|entry| entry.entry_id == entry_id);
        if asked.is_some_and(|entry| self.has_fixed_text(entry)) {
            return Err(EntryRefusal::NotEditable);
        }
        let edited = self
            .queue
            .replace_text_by_person(target, entry_id, version, text, text_check)?;
        self.store_edited_objective(&edited.entry);
        self.journal.record_by_person(
            &edited.entry,
            PersonChange::Edited {
                old: edited.old_text,
                new: edited.entry.text.clone(),
            },
        );
        Ok(edited.entry.version)
    }

    /// Whether `entry` is the directive of a run whose text the office fixes.
    pub(super) fn has_fixed_text(&self, entry: &WaitingDirective) -> bool {
        match (&entry.origin, &self.scheduled_outcomes) {
            (Origin::Scheduled { run_id, .. }, Some(outcomes)) => outcomes.has_fixed_text(*run_id),
            _ => false,
        }
    }

    /// Stores the new text of an edited temp objective, whoever queued it:
    /// a person, the office, or a schedule run (0058/D8).
    fn store_edited_objective(&self, entry: &WaitingDirective) {
        let is_temp_objective = matches!(
            entry.origin,
            Origin::Objective { .. }
                | Origin::Scheduled {
                    objective: true,
                    ..
                }
        );
        if let (true, Some(temp_objectives)) = (is_temp_objective, &self.temp_objectives) {
            temp_objectives.replace(entry.target, &entry.text);
        }
    }

    /// Tells the schedule module that the person withdrew the directive of a
    /// run, and says whether it stored the result and wrote the record entry
    /// itself. Any other entry has no run to tell (0058/D7).
    fn settled_withdrawn_by_person(&self, entry: &WaitingDirective) -> bool {
        let (Origin::Scheduled { run_id, objective }, Some(outcomes)) =
            (&entry.origin, &self.scheduled_outcomes)
        else {
            return false;
        };
        self.take_orphan_run(*run_id);
        outcomes.settled(
            *run_id,
            ScheduledOutcome::WithdrawnByPerson {
                text: entry.text.clone(),
                objective: *objective,
            },
        )
    }

    /// Withdraws the waiting answers of `agent` that belong to another
    /// conversation than the agent's current one, so the item shows it at
    /// once, also when the answer is not the head (0055/D6). An answer that
    /// is being typed is not waiting and stays with its delivery. The caller
    /// holds no lock of the queue.
    pub fn session_changed(&self, agent: AgentId) {
        let _one_change = self
            .person_changes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for entry in self.queue.waiting_of(agent) {
            if !self.is_stale_answer(&entry) {
                continue;
            }
            if let Some(removed) = self.queue.remove_by_office(agent, entry.entry_id) {
                self.answer_withdrawn(&removed, SESSION_CHANGED);
            }
        }
    }

    /// Withdraws the waiting answer `entry_id` of `agent` with `reason`, for
    /// the wake that ended without a running session (0055/D7). It finds the
    /// entry by id and records once, so a withdrawal that came first leaves
    /// nothing to do; says whether this call withdrew it. The caller holds no
    /// lock of the queue.
    pub fn withdraw_waiting_answer(&self, agent: AgentId, entry_id: EntryId, reason: &str) -> bool {
        let _one_change = self
            .person_changes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let is_waiting_answer = self
            .queue
            .waiting_of(agent)
            .iter()
            .any(|entry| entry.entry_id == entry_id && entry.origin.answer().is_some());
        if !is_waiting_answer {
            return false;
        }
        self.queue
            .remove_by_office(agent, entry_id)
            .is_some_and(|removed| self.answer_withdrawn(&removed, reason))
    }

    /// Withdraws every waiting directive and report that waits for one of
    /// the `agent_ids` of an archive or was sent by one, and records each
    /// (0044/FR-002). When the store cannot remove them, `retry_unremoved`
    /// tries again. The queue stays open.
    pub fn withdraw_for(&self, agent_ids: &[AgentId]) {
        let agents: HashSet<AgentId> = agent_ids.iter().copied().collect();
        let Some(taken) = self.queue.take_involving(&agents) else {
            self.unwithdrawn_archived
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend(agents);
            return;
        };
        for directive in taken {
            self.withdrawn(&directive, ARCHIVED_WITHDRAWAL);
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
        arrival: Arrival,
    ) -> Result<DirectiveOutcome, HierarchyApplicationError> {
        if arrival == Arrival::AtOnce && self.queue.claim_empty(target, self.clock.steady_now()) {
            if self.queue.is_closed() {
                self.queue.release(target);
                self.release_slot(slot);
                return Err(self.journaled(
                    sender,
                    target,
                    text,
                    HierarchyApplicationError::Refused(STOPPING.to_owned()),
                ));
            }
            if let Some(_line) = self.free_line(target) {
                return self.type_accepted(sender, target, text);
            }
            self.queue.release(target);
        }
        let queued = self.push_directive(sender, target, text, Origin::Directive, slot)?;
        let cause = EntryWakeCause::Directive {
            sender,
            entry: queued.entry_id,
        };
        Ok(self.after_push(arrival, target, cause, queued.position))
    }

    /// The answer for an entry that waits in `receiver`'s queue, and the wake
    /// for it once the queue lock is released: `Waiting` for a receiver that
    /// runs, `WaitingForWake` for one that is asleep or going to sleep
    /// (0059/D5).
    fn after_push(
        &self,
        arrival: Arrival,
        receiver: AgentId,
        cause: EntryWakeCause,
        position: usize,
    ) -> DirectiveOutcome {
        if !self.waits_for_wake(arrival, receiver) {
            return DirectiveOutcome::Waiting { position };
        }
        if let Some(receiver_wakes) = &self.receiver_wakes {
            receiver_wakes.wake_for(receiver, cause);
        }
        DirectiveOutcome::WaitingForWake { position }
    }

    /// Whether a pushed entry waits for a wake: the receiver slept at
    /// `receiving`, or went to sleep between that check and the push, which
    /// the sleep step cannot see (0059/D5).
    fn waits_for_wake(&self, arrival: Arrival, receiver: AgentId) -> bool {
        arrival == Arrival::AfterWake || self.targets.is_asleep(receiver)
    }

    /// Puts an accepted directive at the end of its target's queue and
    /// journals it once (PB-2); answers its id and its place.
    fn push_directive(
        &self,
        sender: AgentId,
        target: AgentId,
        text: &str,
        origin: Origin,
        slot: Option<DirectiveSlot>,
    ) -> Result<QueuedEntry, HierarchyApplicationError> {
        let task = origin.task().cloned();
        let waiting = self.entry(
            Sender::Agent(sender),
            self.name_of(sender),
            target,
            text,
            origin,
            false,
        );
        let entry_id = waiting.entry_id;
        let pushed = self.queue.push(waiting);
        // The count above was read under another lock; a second sender may
        // have filled the queue since (0012/FR-004). The refused directive
        // gives its slots back, so it counts toward no limit (0012/A6).
        let DirectivePush::Added { position } = pushed else {
            if matches!(pushed, DirectivePush::Full | DirectivePush::NotKept) {
                self.release_slot(slot);
            }
            if let Some(task) = task {
                self.task_withdrawn(target, &task);
            }
            return Err(self.journaled(sender, target, text, self.push_refusal(target, pushed)));
        };
        self.journal.record(sender, target, text, None);
        Ok(QueuedEntry { entry_id, position })
    }

    /// A new entry for a queue: a new id, version 1, and the accept times.
    fn entry(
        &self,
        sender: Sender,
        sender_name: String,
        target: AgentId,
        text: &str,
        origin: Origin,
        from_temp: bool,
    ) -> WaitingDirective {
        WaitingDirective {
            entry_id: EntryId::generate(),
            version: 1,
            sender,
            sender_name,
            target,
            text: text.to_owned(),
            counted: Duration::ZERO,
            count_from: Some(self.clock.steady_now()),
            kept_since: None,
            accepted_wall: self.clock.wall_now(),
            origin,
            from_temp,
            typing_begun: false,
        }
    }

    /// The name the list shows for who queued an objective: an agent's name,
    /// and nothing for the person and the office, which need no name.
    fn actor_name(&self, actor: Actor) -> String {
        match actor {
            Actor::Agent(agent) => self.name_of(agent),
            Actor::User | Actor::Office | Actor::Schedule(_) => String::new(),
        }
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
            Delivery::Unsubmitted | Delivery::Interrupted => {
                registry.withdrawn(&task.delivery_id);
            }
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
            Ok(Delivery::Interrupted) => {
                self.journal.record(sender, target, text, None);
                self.journal.record(sender, target, text, Some(INTERRUPTED));
                Ok(DirectiveOutcome::Interrupted)
            }
            Err(message) => Err(self.journaled(
                sender,
                target,
                text,
                HierarchyApplicationError::Conflict(message),
            )),
        }
    }

    /// The line of a target that is ready to be typed into, held until it
    /// drops. `None` when the target is not ready or a person was faster.
    fn free_line(&self, target: AgentId) -> Option<Box<dyn HeldLine>> {
        let look = panic::catch_unwind(AssertUnwindSafe(|| {
            (self.targets.readiness(target) == Ok(Readiness::Ready))
                .then(|| self.writer.hold_line(target, false))
                .flatten()
        }));
        // After a panic the text waits in the queue, whose rounds end what
        // breaks in them.
        look.unwrap_or(None)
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
        let delivery = typed_or_broken(|| self.writer.deliver(target, input));
        if let (Some(task_text), Ok(Delivery::Submitted)) = (task_text, &delivery) {
            // The text is sent, so a panic here changes nothing of its outcome.
            let _ = panic::catch_unwind(AssertUnwindSafe(|| {
                self.receipt.received(target, task_text);
            }));
        }
        self.queue.finish(target, self.clock.steady_now());
        delivery
    }

    /// Types the line of an answer under the target's claim and ends it. No
    /// receipt follows: an answer is no task text (0055/PB-4).
    fn type_answer(&self, answer: &WaitingDirective) -> Result<Delivery, String> {
        let delivery = typed_or_broken(|| self.writer.deliver_answer(answer));
        self.queue.finish(answer.target, self.clock.steady_now());
        delivery
    }

    /// Whether the entry is an answer to another conversation than the one
    /// its agent is in now (0055/D6).
    fn is_stale_answer(&self, entry: &WaitingDirective) -> bool {
        let (Some(answer), Some(sessions)) = (entry.origin.answer(), &self.answer_sessions) else {
            return false;
        };
        sessions.current_key(entry.target).as_deref() != Some(answer.session.as_str())
    }

    /// How many directives and reports wait in the target's queue.
    #[must_use]
    pub fn waiting_count(&self, target: AgentId) -> usize {
        self.queue.waiting_count(target)
    }

    /// Whether a briefing update waits for `target`; one being typed does
    /// not count (0068/D8).
    #[must_use]
    pub fn has_briefing_update_waiting(&self, target: AgentId) -> bool {
        self.queue
            .waiting_of(target)
            .iter()
            .any(|entry| entry.origin.is_briefing_update())
    }

    /// Puts one briefing update with `text`, the briefing the office would
    /// give now, into `target`'s queue, and says whether it went in.
    /// `compared_text` is that of the briefing.
    /// At most one waits; none goes in for the briefing being typed or the
    /// one the person withdrew, or for an agent asleep or going to sleep
    /// (0068/FR-004), and a full queue keeps it out until there is room: the
    /// watch tries on each pass (0068/D8, PB-2).
    pub fn push_briefing_update(&self, target: AgentId, text: &str, compared_text: &str) -> bool {
        if self.targets.is_asleep(target) {
            return false;
        }
        let settled = self.settled_briefings();
        let is_settled = settled
            .get(&target)
            .is_some_and(|settled| settled == compared_text);
        if is_settled || self.has_briefing_update_waiting(target) {
            return false;
        }
        let entry = self.briefing_update_entry(target, text);
        let entry_id = entry.entry_id;
        let is_added = matches!(self.queue.push(entry), DirectivePush::Added { .. });
        if is_added {
            self.queued_briefings()
                .insert(target, (entry_id, compared_text.to_owned()));
        }
        is_added
    }

    /// Puts the briefing update of a start before every waiting entry of
    /// `target`, so it comes before a temp's objective and the entries kept
    /// for the agent (0068 D8). One that waits further back leaves for it, so
    /// at most one waits; a full queue or a failed build keeps it out, and
    /// the watch queues it through `push_unqueued_start` when there is room.
    pub fn push_briefing_update_first(&self, target: AgentId, start: StartBriefing) -> bool {
        // Held across the push, so a delivery that drops the new entry marks
        // its start only after this.
        let mut unqueued = self.unqueued_starts();
        let is_added = self.push_start_at_head(target, start.clone());
        if is_added {
            unqueued.remove(&target);
        } else {
            unqueued.insert(target, start);
        }
        is_added
    }

    /// Puts the briefing of the last start of `target` into the queue again
    /// when the start could not, and says whether it went in (0068 D9); an
    /// agent asleep or going to sleep gets its briefing at its next start.
    pub fn push_unqueued_start(&self, target: AgentId) -> bool {
        if self.targets.is_asleep(target) {
            return false;
        }
        let unqueued = self.unqueued_starts().get(&target).cloned();
        unqueued.is_some_and(|start| self.push_briefing_update_first(target, start))
    }

    fn push_start_at_head(&self, target: AgentId, start: StartBriefing) -> bool {
        let Some(briefing) = self
            .briefing_texts
            .as_ref()
            .and_then(|texts| texts.current(target, start.holds))
        else {
            return false;
        };
        let _settled = self.settled_briefings();
        let waiting_updates = self
            .queue
            .waiting_of(target)
            .into_iter()
            .filter(|waiting| waiting.origin.is_briefing_update());
        for waiting in waiting_updates {
            let _already_gone = self.queue.remove_by_office(target, waiting.entry_id);
        }
        // A row the store could not remove keeps its update, so at most one
        // waits; it stays where it was and carries the briefing of now.
        if self.has_briefing_update_waiting(target) {
            return false;
        }
        let entry = self.briefing_update_entry(target, &briefing.text);
        let entry_id = entry.entry_id;
        let is_added = matches!(self.queue.push_at_head(entry), DirectivePush::Added { .. });
        if is_added {
            self.start_briefings().insert(target, (entry_id, start));
            self.queued_briefings()
                .insert(target, (entry_id, briefing.compared_text));
        }
        is_added
    }

    /// Forgets the briefing that needed no update and the queued briefing of
    /// the last start: a new session of `target` started, which holds `holds`
    /// (0068/D8).
    pub fn briefing_session_started(&self, target: AgentId, holds: StartHolds) {
        if holds == StartHolds::Given {
            self.sessions_without_given().remove(&target);
        } else {
            self.sessions_without_given().insert(target, holds);
        }
        self.settled_briefings().remove(&target);
        self.start_briefings().remove(&target);
        self.unqueued_starts().remove(&target);
    }

    /// Whether the given briefing of `target` reached the session that runs
    /// now. Without it, the row tells of an earlier session (0068/FR-005).
    #[must_use]
    pub fn holds_given_briefing(&self, target: AgentId) -> bool {
        self.session_holds(target) == StartHolds::Given
    }

    /// What the session of `target` holds. One that started before the server
    /// did not outlive it, so an agent without an entry holds the given one.
    fn session_holds(&self, target: AgentId) -> StartHolds {
        self.sessions_without_given()
            .get(&target)
            .copied()
            .unwrap_or(StartHolds::Given)
    }

    fn sessions_without_given(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, StartHolds>> {
        self.sessions_without_given
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn unqueued_starts(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, StartBriefing>> {
        self.unqueued_starts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn start_briefings(
        &self,
    ) -> std::sync::MutexGuard<'_, HashMap<AgentId, (EntryId, StartBriefing)>> {
        self.start_briefings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The start whose briefing `entry` carries, if any.
    fn start_of(&self, entry: &WaitingDirective) -> Option<StartBriefing> {
        self.start_briefings()
            .get(&entry.target)
            .filter(|(entry_id, _)| *entry_id == entry.entry_id)
            .map(|(_, start)| start.clone())
    }

    /// Forgets the start of `entry` once the entry left the queue.
    fn forget_start_of(&self, entry: &WaitingDirective) {
        let mut starts = self.start_briefings();
        if starts
            .get(&entry.target)
            .is_some_and(|(entry_id, _)| *entry_id == entry.entry_id)
        {
            starts.remove(&entry.target);
        }
    }

    fn briefing_update_entry(&self, target: AgentId, briefing: &str) -> WaitingDirective {
        self.entry(
            Sender::Office,
            String::new(),
            target,
            briefing,
            Origin::BriefingUpdate,
            false,
        )
    }

    fn compared_text_queued(&self, target: AgentId, entry_id: EntryId) -> Option<String> {
        self.queued_briefings()
            .get(&target)
            .filter(|(queued_id, _)| *queued_id == entry_id)
            .map(|(_, compared_text)| compared_text.clone())
    }

    fn queued_briefings(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, (EntryId, String)>> {
        self.queued_briefings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn settled_briefings(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, String>> {
        self.settled_briefings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The targets that have an entry waiting or being typed.
    #[must_use]
    pub fn waiting_targets(&self) -> Vec<AgentId> {
        self.queue.targets()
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
    /// types, withdraws, or keeps the head. Rounds of different targets may
    /// run at the same time.
    pub fn deliver_next(&self, target: AgentId) {
        match self.targets.keeps_entries(target) {
            Err(_) => return,
            Ok(true) => return self.deliver_kept(target),
            Ok(false) => {}
        }
        // A target that runs again, or sleeps, lets the paused counts of its
        // entries run;
        // when the store cannot say so, the entries stay paused and the next
        // round tries again.
        if self.targets.counts_on(target) == Ok(true)
            && !self.queue.runs_again(target, self.clock.steady_now())
        {
            return;
        }
        let claim = self.queue.claim_head(target, self.clock.steady_now());
        let Some(head) = &claim.head else {
            return self.record_expired(&claim.expired);
        };
        let round = panic::catch_unwind(AssertUnwindSafe(|| {
            self.record_expired(&claim.expired);
            self.deliver_claimed(head);
        }));
        if let Err(fault) = round {
            self.end_broken_round(head, claim.number);
            panic::resume_unwind(fault);
        }
    }

    fn record_expired(&self, expired: &[WaitingDirective]) {
        for directive in expired {
            self.withdrawn(directive, EXPIRED);
        }
    }

    /// Ends what a round left when it panicked, so that the next texts of the
    /// target go on and a server stop does not wait for it. The entry leaves
    /// the queue with a record: a second try could break in the same way, or
    /// type the text twice.
    fn end_broken_round(&self, head: &WaitingDirective, claim: u64) {
        match self.queue.break_claim(head, claim) {
            BrokenAt::Untyped => {
                if self.queue.take_head_untyped(head) {
                    self.withdrawn(head, ROUND_BROKE);
                }
            }
            BrokenAt::Typing => self.settle_typed(head, Err(ROUND_BROKE.to_owned())),
            BrokenAt::Typed => self.queue.typed_settled(head.target, head.entry_id),
        }
    }

    /// Whether the target takes the head now.
    fn readiness_for(&self, head: &WaitingDirective) -> Result<Readiness, String> {
        let readiness = if self.delivers_in_steps(head) {
            self.targets.readiness_for_task(head.target)
        } else {
            self.targets.readiness(head.target)
        };
        self.after_failed_start(head, readiness)
    }

    /// Whether the round's checks of the head still hold: the target is free,
    /// and neither the tree nor a hold refuses the head.
    fn may_still_deliver(&self, head: &WaitingDirective) -> bool {
        self.readiness_for(head) == Ok(Readiness::Ready)
            && matches!(self.recheck(head), Recheck::Allowed)
    }

    fn deliver_claimed(&self, head: &WaitingDirective) {
        let target = head.target;
        if self.is_stale_answer(head) {
            return self.withdraw_head(head, SESSION_CHANGED);
        }
        match self.readiness_for(head) {
            Ok(Readiness::Ready) => self.deliver_head(head),
            Ok(Readiness::Gone) => {
                self.queue.release(target);
                self.drain_gone(target);
            }
            Ok(Readiness::Busy) | Err(_) => {
                self.queue.release(target);
                if head.origin.is_briefing_update() {
                    self.let_task_join_startup_prompt(target);
                }
            }
        }
    }

    /// An unsent startup prompt holds the briefing back until a person sends
    /// it, but a task joins that prompt (0052 D5). So the task that waits
    /// behind the briefing goes first; else neither would ever be typed.
    fn let_task_join_startup_prompt(&self, target: AgentId) {
        let is_held_by_the_prompt =
            self.targets.wait_cause(target, false) == Ok(WaitCause::PendingOfficeText);
        if self.task_opener.is_some()
            && is_held_by_the_prompt
            && self.targets.readiness_for_task(target) == Ok(Readiness::Ready)
        {
            self.queue.put_task_before_briefing(target);
        }
    }

    /// Withdraws every entry of a target whose session is gone, or whose
    /// agent is archived or no longer exists.
    fn drain_gone(&self, target: AgentId) {
        if self.targets.is_archived(target) {
            for directive in self.queue.drain(target) {
                self.withdrawn(&directive, ARCHIVED_WITHDRAWAL);
            }
            return;
        }
        if self.targets.is_deleted(target) {
            for directive in self.queue.drain(target) {
                self.withdrawn_kept(&directive, TARGET_DELETED);
            }
            return;
        }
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

    /// A round for a target that keeps its entries: nothing is claimed or
    /// typed and nothing drains. The entries that the tree or a hold no
    /// longer allows are withdrawn at once, then the ones kept for 24 hours
    /// (0063/D5).
    fn deliver_kept(&self, target: AgentId) {
        if self.recheck_is_due(target) {
            self.withdraw_refused_kept(target);
        }
        self.withdraw_kept_too_long(target);
    }

    /// Whether `KEPT_RECHECK_PERIOD` passed since the last recheck of the
    /// target; says yes and notes the time when it did.
    fn recheck_is_due(&self, target: AgentId) -> bool {
        let now = self.clock.steady_now();
        let mut last_rechecks = self
            .kept_rechecks
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let is_recent = last_rechecks
            .get(&target)
            .is_some_and(|last| !at_least(*last, now, KEPT_RECHECK_PERIOD));
        if !is_recent {
            last_rechecks.insert(target, now);
        }
        !is_recent
    }

    /// One tree read for the round, outside the queue lock, then every kept
    /// entry of the target is checked against it.
    fn withdraw_refused_kept(&self, target: AgentId) {
        let Ok(snapshot) = self.store.snapshot() else {
            return;
        };
        for entry in self.queue.waiting_of(target) {
            if let Recheck::Refused(reason) = self.recheck_against(&entry, &snapshot.rows) {
                self.withdraw_kept_entry(&entry, &reason);
            }
        }
    }

    fn withdraw_kept_too_long(&self, target: AgentId) {
        let wall_now = self.clock.wall_now();
        for entry in self.queue.waiting_of(target) {
            if entry.is_kept_too_long(wall_now) {
                self.withdraw_kept_entry(&entry, KEPT_TOO_LONG);
            }
        }
    }

    /// Removes the entry by id and records it only when this call found it,
    /// so a person's withdrawal and the office's never both record.
    fn withdraw_kept_entry(&self, entry: &WaitingDirective, reason: &str) {
        if let Some(removed) = self.queue.remove_by_office(entry.target, entry.entry_id) {
            self.withdrawn_kept(&removed, reason);
        }
    }

    fn deliver_head(&self, head: &WaitingDirective) {
        let target = head.target;
        match self.recheck(head) {
            Recheck::Unreadable => self.queue.release(target),
            Recheck::Refused(reason) => self.withdraw_head(head, &reason),
            Recheck::Allowed => {
                if let (Some(task), Some(opener)) = (head.origin.task(), &self.task_opener) {
                    self.deliver_task_step(head, task, opener.as_ref());
                    return;
                }
                if head.origin.is_briefing_update() {
                    self.deliver_briefing_update(head);
                    return;
                }
                if head.origin.rename().is_some() {
                    self.deliver_name_command(head);
                    return;
                }
                let Some(_line) = self.writer.hold_line(target, false) else {
                    self.queue.release(target);
                    return;
                };
                // Not taken: the person withdrew or edited it, so it stays
                // untyped.
                if !self.queue.take_head(head) {
                    self.queue.release(target);
                    return;
                }
                let typed = if head.origin.answer().is_some() {
                    self.type_answer(head)
                } else {
                    // A report and a message of the person are no task text
                    // (0015 PB-3, 0091/D12, 0101/FR-009).
                    let task_text = (head.origin.report_text().is_none()
                        && !head.origin.is_person_message())
                    .then_some(head.text.as_str());
                    self.type_claimed(target, &head.text, task_text)
                };
                self.settle_typed(head, typed);
            }
        }
    }

    /// Types the briefing the office would give now, which may be newer than
    /// the queued text: it is built outside the queue lock and swapped in
    /// under it (0068/D8). An update for an agent that takes none, one equal
    /// to the given or settled briefing, or one whose build failed, leaves
    /// untyped and unrecorded; the watch queues a new one when the briefing
    /// changes again. Nothing of its typing is recorded as a directive.
    fn deliver_briefing_update(&self, head: &WaitingDirective) {
        let target = head.target;
        let Some(texts) = &self.briefing_texts else {
            self.drop_briefing_update(head);
            return;
        };
        if !texts.takes_updates(target) {
            self.drop_briefing_update(head);
            return;
        }
        let start = self.start_of(head);
        let Some(briefing) = texts.current(target, self.session_holds(target)) else {
            texts.record_failure(target, BRIEFING_BUILD_FAILED.to_owned());
            self.drop_briefing_update(head);
            return;
        };
        // A store that cannot be read: the next round tries again.
        let Ok(is_given) = texts.is_given(target, &briefing) else {
            self.queue.release(target);
            return;
        };
        let is_settled = self
            .settled_briefings()
            .get(&target)
            .is_some_and(|settled| *settled == briefing.compared_text);
        let is_given = is_given && self.holds_given_briefing(target);
        if start.is_none() && (is_settled || is_given) {
            self.drop_briefing_update(head);
            return;
        }
        // A continued session that holds it already needs no text.
        let Some(text) = briefing.typed.clone() else {
            // Forgotten first, so the start is not queued again.
            self.forget_start_of(head);
            self.drop_briefing_update(head);
            return;
        };
        // Gone or changed since the claim: the next round builds again.
        let Some(current) = self.queue.refresh_office_text(head, &text) else {
            self.queue.release(target);
            return;
        };
        let Some(_line) = self.writer.hold_line(target, false) else {
            self.queue.release(target);
            return;
        };
        // Taken before the head leaves the list, so no watch pass queues the
        // same text while it is typed.
        let mut settled = self.settled_briefings();
        if !self.queue.take_head(&current) {
            drop(settled);
            self.queue.release(target);
            return;
        }
        settled.insert(target, briefing.compared_text.clone());
        drop(settled);
        let typed = self.type_claimed(target, &current.text, None);
        self.forget_start_of(&current);
        match typed {
            Ok(Delivery::Submitted) => {
                self.sessions_without_given().remove(&target);
                texts.record_given(target, briefing, start.as_ref());
            }
            // Nothing reached the agent, so the watch may queue it again,
            // unless the person withdrew that text meanwhile.
            Err(_) => {
                let mut settled = self.settled_briefings();
                if settled.get(&target) == Some(&briefing.compared_text) {
                    settled.remove(&target);
                }
            }
            // No Enter followed, so it is not given. The settled mark keeps
            // it from being typed again until the briefing changes, and the
            // section says why it waits.
            Ok(Delivery::Unsubmitted) => {
                texts.record_failure(target, BRIEFING_NOT_SHOWN.to_owned());
            }
            Ok(Delivery::Interrupted) => {
                texts.record_failure(target, BRIEFING_INTERRUPTED.to_owned());
            }
        }
        self.queue.typed_settled(target, current.entry_id);
    }

    /// Takes a briefing update out with no record: it carries no rights or
    /// words of anyone, so its leaving untyped is not a withdrawal (0068/D8).
    /// `None` from the queue means the person withdrew it first; the
    /// briefing of a start that the office took out waits for the watch.
    fn drop_briefing_update(&self, head: &WaitingDirective) {
        let is_removed = self
            .queue
            .remove_by_office(head.target, head.entry_id)
            .is_some();
        if let Some(start) = self.start_of(head).filter(|_| is_removed) {
            self.unqueued_starts().insert(head.target, start);
        }
        self.forget_start_of(head);
        self.queue.release(head.target);
    }

    /// Takes the head out of the queue and records why it was not typed.
    fn withdraw_head(&self, head: &WaitingDirective, reason: &str) {
        let taken = self.queue.take_head_untyped(head);
        self.queue.release(head.target);
        // Not taken: the person withdrew it and the record says why.
        if taken {
            self.withdrawn(head, reason);
        }
    }

    /// Records how the typing of a head that left the queue went.
    fn settle_typed(&self, head: &WaitingDirective, typed: Result<Delivery, String>) {
        if head.origin.answer().is_some() {
            self.settle_typed_answer(head, typed);
            self.queue.typed_settled(head.target, head.entry_id);
            return;
        }
        if head.origin.is_person_message() {
            self.settle_typed_message(head, typed);
            self.queue.typed_settled(head.target, head.entry_id);
            return;
        }
        if let (Some(task), Ok(delivery)) = (head.origin.task(), &typed) {
            self.task_typed(task, *delivery);
        }
        match typed {
            Ok(Delivery::Submitted) => self.settle(head, ScheduledOutcome::Submitted),
            Ok(Delivery::Unsubmitted) => self.settle_without_enter(head, UNSUBMITTED),
            Ok(Delivery::Interrupted) => self.settle_without_enter(head, INTERRUPTED),
            Err(message) => {
                self.withdrawn(head, &format!("the text could not be typed: {message}"));
            }
        }
        self.queue.typed_settled(head.target, head.entry_id);
    }

    fn settle_without_enter(&self, head: &WaitingDirective, reason: &str) {
        self.record_failure(head, reason);
        self.settle(head, ScheduledOutcome::Unsubmitted(reason.to_owned()));
    }

    /// Tells `AnswerOutcomes` how the typing of an answer went, before the
    /// kept row goes (0055/D6 crash order).
    fn settle_typed_answer(&self, answer: &WaitingDirective, typed: Result<Delivery, String>) {
        let Some(outcomes) = &self.answer_outcomes else {
            return;
        };
        match typed {
            Ok(Delivery::Submitted) => outcomes.submitted(answer),
            Ok(Delivery::Unsubmitted) => outcomes.unsubmitted(answer, TYPED_NOT_SHOWN),
            Ok(Delivery::Interrupted) => outcomes.unsubmitted(answer, TYPED_INTERRUPTED),
            Err(message) => {
                outcomes.withdrawn(answer, &format!("the text could not be typed: {message}"));
            }
        }
    }

    /// Tells `PersonMessageOutcomes` how the typing of a references message went.
    fn settle_typed_message(&self, message: &WaitingDirective, typed: Result<Delivery, String>) {
        let Some(outcomes) = &self.person_message_outcomes else {
            return;
        };
        match typed {
            Ok(Delivery::Submitted) => outcomes.submitted(message),
            Ok(Delivery::Unsubmitted) => outcomes.unsubmitted(message, TYPED_NOT_SHOWN),
            Ok(Delivery::Interrupted) => outcomes.unsubmitted(message, TYPED_INTERRUPTED),
            Err(error) => {
                outcomes.withdrawn(message, &format!("the text could not be typed: {error}"));
            }
        }
    }

    /// Runs the tree rule and the hold check again for a directive that
    /// waited. The hold check counts nothing (0012 A6). A report's tree rule
    /// is that its sender is still a child of the target (0015/FR-005). The
    /// objective of a temp the person created is the person's own action,
    /// which no hold stops (0007/PB-1).
    fn recheck(&self, head: &WaitingDirective) -> Recheck {
        if self.is_archiving(head) {
            return Recheck::Unreadable;
        }
        let Ok(snapshot) = self.store.snapshot() else {
            return Recheck::Unreadable;
        };
        self.recheck_against(head, &snapshot.rows)
    }

    /// `recheck` against a tree that the caller read. An entry of an
    /// archived agent is refused before any other rule, so one that the
    /// archive's own withdrawal missed is never typed (0044/FR-002).
    fn recheck_against(&self, head: &WaitingDirective, rows: &[TreeRow]) -> Recheck {
        if self.involves_archived(head) {
            return Recheck::Refused(ARCHIVED_WITHDRAWAL.to_owned());
        }
        if matches!(head.sender, Sender::Office) {
            return Recheck::Allowed;
        }
        if let Some(reason) = self
            .tree_refusal(head, rows)
            .or_else(|| self.owner_refusal(head))
        {
            return Recheck::Refused(reason);
        }
        if head.is_person_entry() {
            return Recheck::Allowed;
        }
        let hold_reason = self
            .hold_guard
            .as_ref()
            .and_then(|guard| match head.sender {
                Sender::Agent(sender) => guard.refusal(sender, head.target, rows),
                Sender::Schedule(_) => guard.scheduled_refusal(head.target, rows),
                Sender::Person | Sender::Office => None,
            });
        hold_reason.map_or(Recheck::Allowed, Recheck::Refused)
    }

    /// True when the target of the entry or, for an agent's directive or
    /// report, its sender is archived.
    fn involves_archived(&self, head: &WaitingDirective) -> bool {
        self.targets.is_archived(head.target)
            || matches!(head.sender, Sender::Agent(sender) if self.targets.is_archived(sender))
    }

    /// True while an archive names the target of the directive or, for an
    /// agent's directive or report, its sender.
    fn is_archiving(&self, head: &WaitingDirective) -> bool {
        let Some(archiving) = &self.archiving else {
            return false;
        };
        archiving.contains(head.target)
            || matches!(head.sender, Sender::Agent(sender) if archiving.contains(sender))
    }

    /// Why the schedule that made a waiting directive no longer allows it
    /// (0035/FR-009), or why the host no longer allows a name command (0102
    /// D4), or `None`.
    fn owner_refusal(&self, head: &WaitingDirective) -> Option<String> {
        if head.origin.rename().is_some() {
            return self.name_commands.as_ref().map_or_else(
                || Some(NO_NAME_COMMANDS.to_owned()),
                |commands| commands.refusal(head),
            );
        }
        let Origin::Scheduled { run_id, .. } = head.origin else {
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
            Origin::Objective { .. }
            | Origin::Scheduled { .. }
            | Origin::Answer(_)
            | Origin::References
            | Origin::MemoryReview
            | Origin::OfficeNotice { .. }
            | Origin::StartupReport { .. }
            | Origin::BriefingUpdate => None,
            Origin::Directive | Origin::TaskDirective(_) | Origin::SessionRename(_) => {
                check_descendant(rows, sender, head.target)
                    .err()
                    .map(|error| error.to_string())
            }
            Origin::Report { .. } | Origin::EndNotice { .. } => {
                // A lead that arrives between them leaves the receiver above
                // the sender, so its report still waits for it (0098).
                let is_below = is_descendant_of(rows, sender, head.target);
                let is_removed_temp =
                    head.from_temp && !rows.iter().any(|row| row.agent_id == sender);
                (!is_below && !is_removed_temp).then(|| {
                    format!(
                        "the sender is no longer below {}",
                        self.name_of(head.target)
                    )
                })
            }
        }
    }

    /// Records a directive that left the queue untyped, in the sender's and
    /// the target's records (0012/FR-005). A briefing update carries no one's
    /// words, so only the person's withdraw of it is recorded (0068/D8).
    fn withdrawn(&self, directive: &WaitingDirective, reason: &str) {
        self.withdrawn_with(
            directive,
            reason,
            ScheduledOutcome::Withdrawn(reason.to_owned()),
        );
    }

    /// As `withdrawn`, with the outcome that the run of a scheduled entry
    /// settles: the wake that failed settles `WakeFailed`, not `Withdrawn`
    /// (0059/D8). An answer goes to `AnswerOutcomes` with the reason.
    fn withdrawn_with(
        &self,
        directive: &WaitingDirective,
        reason: &str,
        outcome: ScheduledOutcome,
    ) {
        if directive.origin.is_briefing_update() || self.person_message_withdrawn(directive, reason)
        {
            return;
        }
        if directive.origin.rename().is_some() {
            self.withdrawn_kept(directive, reason);
            return;
        }
        if let Some(task) = directive.origin.task() {
            self.task_withdrawn(directive.target, task);
        }
        self.record_failure(directive, &format!("withdrawn before typing: {reason}"));
        self.settle(directive, outcome);
    }

    /// Records an entry that the office withdrew while it was kept, for a
    /// reason that the restart gives (0063/D11): the delivery of a task
    /// directive ends, the action record shows it at the targets of the kind,
    /// and the run of a scheduled entry settles. A briefing update has no
    /// record (0068/D8).
    fn withdrawn_kept(&self, directive: &WaitingDirective, reason: &str) {
        if directive.origin.is_briefing_update() || self.person_message_withdrawn(directive, reason)
        {
            return;
        }
        if let Some(task) = directive.origin.task() {
            self.task_withdrawn(directive.target, task);
        }
        self.journal
            .record_kept(directive, KeptChange::Withdrawn(reason.to_owned()));
        self.name_command_ended(directive, reason);
        self.settle(directive, ScheduledOutcome::Withdrawn(reason.to_owned()));
    }

    /// Sends an answer that left the queue untyped to `AnswerOutcomes`, the
    /// one place that records it (0055/D6), and says whether `directive` was
    /// an answer. An answer never reaches the directive journal.
    fn answer_withdrawn(&self, directive: &WaitingDirective, reason: &str) -> bool {
        if directive.origin.answer().is_none() {
            return false;
        }
        if let Some(outcomes) = &self.answer_outcomes {
            outcomes.withdrawn(directive, reason);
        }
        true
    }

    /// Sends an answer or a references message that left the queue untyped to
    /// its outcome port, and says whether `directive` was one of them.
    fn person_message_withdrawn(&self, directive: &WaitingDirective, reason: &str) -> bool {
        self.answer_withdrawn(directive, reason) || self.person_message_left(directive, reason)
    }

    /// Sends a references message or a review request that left the queue
    /// untyped to
    /// `PersonMessageOutcomes`, the one place that records it (0091/D12), and says
    /// whether `directive` was one. It never reaches the directive journal.
    fn person_message_left(&self, directive: &WaitingDirective, reason: &str) -> bool {
        if !directive.origin.is_person_message() {
            return false;
        }
        if let Some(outcomes) = &self.person_message_outcomes {
            outcomes.withdrawn(directive, reason);
        }
        true
    }

    /// Tells the schedule module how a scheduled entry ended; any other
    /// entry has no run to tell. A restored entry that no run settles for
    /// writes the record of a submitted run itself (0063/D10).
    fn settle(&self, directive: &WaitingDirective, outcome: ScheduledOutcome) {
        let Origin::Scheduled { run_id, .. } = &directive.origin else {
            return;
        };
        if self.take_orphan_run(*run_id) && outcome == ScheduledOutcome::Submitted {
            self.journal.record_kept(directive, KeptChange::Typed);
            return;
        }
        if let Some(outcomes) = &self.scheduled_outcomes {
            outcomes.settled(*run_id, outcome);
        }
    }

    /// Forgets the run of an entry that left the queue; says whether it was
    /// one that no run settles for.
    fn take_orphan_run(&self, run_id: i64) -> bool {
        self.orphan_runs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&run_id)
    }

    /// Records what went wrong with a waiting entry: a directive in the
    /// directive journal, a report in the report journal with its record
    /// text (0015/FR-009). A task directive's entry names its task (0052
    /// D12).
    fn record_failure(&self, directive: &WaitingDirective, failure: &str) {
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
            // An answer reports through `AnswerOutcomes`, never the journal
            // of directives (0055/D6).
            Sender::Person | Sender::Office => return,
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

#[path = "task_steps.rs"]
mod task_steps;

#[path = "waiting_list.rs"]
mod waiting_list;

#[path = "name_command.rs"]
mod name_command;

#[path = "receiver_wake.rs"]
mod receiver_wake;

#[cfg(test)]
#[path = "send_directive_handler.tests.rs"]
mod tests;
