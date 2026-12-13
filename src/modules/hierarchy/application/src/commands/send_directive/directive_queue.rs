// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, VecDeque};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use hierarchy_domain::{EntryId, HierarchyError, ReportKind};
use kernel::{Actor, AgentId, ScheduleId, Timestamp};

/// How many directives may wait for one target (0012/FR-004).
pub const QUEUE_LIMIT: usize = 20;

/// How many of a target's waiting entries may be reports, so directives from
/// above always keep the rest of the queue (0015/FR-010).
pub const REPORT_SHARE: usize = 10;

/// How long a directive may wait before it is withdrawn (0012/FR-005).
pub const WAIT_LIMIT: Duration = Duration::from_mins(10);

/// The least time between two deliveries to one target, so the target's
/// status has left `waiting for input` for the previous one before the gate
/// reads it again (0012/FR-001, plan D8).
pub const SETTLE_AFTER_TYPING: Duration = Duration::from_secs(2);

/// The rule of `EntryRefusal::Invalid` for a text past `DIRECTIVE_MAX_CHARS`,
/// worded with the limit as the person reads it (contracts section 4).
const TOO_LONG_RULE: &str = "the text is longer than 8,192 characters";

/// Who put an entry in a queue. A schedule is no agent: its entry never
/// names the target or an agent as the sender (0025/A11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sender {
    Agent(AgentId),
    Schedule(ScheduleId),
}

/// Why an entry waits, which decides how it is recorded and when the tree
/// still allows it (0015/FR-004, 0020/FR-001, FR-007).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// A directive from a sender to a descendant.
    Directive,
    /// A report to a parent; `text` is what its record entries show, which
    /// starts with the `kind` of the report.
    Report { text: String, kind: ReportKind },
    /// The objective of a temporary agent, queued by its creator for the
    /// temp itself.
    Objective { by: Actor },
    /// The line a parent reads when its temp ended; `text` is the record
    /// text.
    EndNotice { text: String },
    /// A directive of a schedule; `run_id` is the run of the schedule module
    /// that the settle of the entry is reported for (0025/FR-009). `objective`
    /// says it is the objective of a temp that the run created (0034/FR-002).
    Scheduled { run_id: i64, objective: bool },
    /// A directive that a sender sent as a task (0052/FR-001).
    TaskDirective(QueuedTask),
}

/// The task of a task directive in a queue (0052): the task as stored, and
/// the delivery that the task registry keeps until the directive ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedTask {
    pub task_id: String,
    pub name: String,
    pub delivery_id: String,
}

impl Origin {
    /// The record text of a report or an end notice, which share the
    /// report share of a queue and the one place per sender.
    #[must_use]
    pub fn report_text(&self) -> Option<&str> {
        match self {
            Self::Report { text, .. } | Self::EndNotice { text } => Some(text),
            Self::Directive
            | Self::Objective { .. }
            | Self::Scheduled { .. }
            | Self::TaskDirective(_) => None,
        }
    }

    /// What the waiting list shows of a report or an end notice: the
    /// report's own words, without the `<kind>: ` start of its record text,
    /// because the list shows the kind and the sender in fields of their own
    /// (0058/D5).
    #[must_use]
    pub fn report_words(&self) -> Option<&str> {
        match self {
            Self::Report { text, kind } => {
                let record_start = format!("{kind}: ");
                Some(text.strip_prefix(&record_start).unwrap_or(text))
            }
            Self::EndNotice { text } => Some(text),
            Self::Directive
            | Self::Objective { .. }
            | Self::Scheduled { .. }
            | Self::TaskDirective(_) => None,
        }
    }

    /// The task of a task directive.
    #[must_use]
    pub fn task(&self) -> Option<&QueuedTask> {
        match self {
            Self::TaskDirective(task) => Some(task),
            _ => None,
        }
    }
}

/// A directive the office accepted and has not typed yet. A report to a
/// parent waits the same way (0015/FR-004): its `text` is the line to type,
/// and `origin` holds the text its record entries show. `from_temp` says the
/// sender was a temporary agent when the entry was pushed, so the entry
/// outlives the sender's removal (0020/FR-007).
///
/// `entry_id` names the entry for good and `version` counts its edits from 1,
/// so a person's action on a stale view finds the entry changed instead of
/// acting on other text (0058/D2). `accepted_wall` is the time the person
/// reads, `accepted_at` the steady time the wait limit counts from.
/// `sender_name` is the name of the sender the list shows, at accept time, and
/// empty for the person and the office. `typing_begun` stays true once the
/// typing of the entry began (0058/D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingDirective {
    pub entry_id: EntryId,
    pub version: u32,
    pub sender: Sender,
    pub sender_name: String,
    pub target: AgentId,
    pub text: String,
    pub accepted_at: Timestamp,
    pub accepted_wall: Timestamp,
    pub origin: Origin,
    pub from_temp: bool,
    pub typing_begun: bool,
}

impl WaitingDirective {
    /// A report and an end notice share the report share and the one place
    /// per sender, so the person can only withdraw them (0058/D8).
    fn is_editable(&self) -> bool {
        self.origin.report_text().is_none()
    }

    fn is_report_of(&self, sender: Sender) -> bool {
        self.origin.report_text().is_some() && self.sender == sender
    }

    /// Whether `claimed` still names this entry in the text it had when the
    /// round claimed it: an edit raises the version (0058/D2).
    fn is_same_entry(&self, claimed: &Self) -> bool {
        self.entry_id == claimed.entry_id && self.version == claimed.version
    }
}

#[cfg(test)]
impl WaitingDirective {
    /// The one place tests build an entry: version 1, a new id, the wall time
    /// of the steady one, and no sender name.
    pub(crate) fn for_test(
        sender: Sender,
        target: AgentId,
        text: &str,
        accepted_at: Timestamp,
        origin: Origin,
    ) -> Self {
        Self {
            entry_id: EntryId::generate(),
            version: 1,
            sender,
            sender_name: String::new(),
            target,
            text: text.to_owned(),
            accepted_at,
            accepted_wall: accepted_at,
            origin,
            from_temp: false,
            typing_begun: false,
        }
    }
}

/// Why the person's action on a waiting entry is refused (0058/FR-005). The
/// queue decides it under its lock, so the refusal is true at the moment of
/// the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryRefusal {
    /// The entry is being typed, or a task directive began its steps.
    TypingBegun,
    /// No entry with this id waits in the target's queue.
    LeftQueue,
    /// The id waits with another version.
    Changed,
    /// A report or an end notice can only be withdrawn.
    NotEditable,
    /// The new text breaks a directive text rule; `rule` says which.
    Invalid { rule: String },
}

impl EntryRefusal {
    /// The word that the wire carries for this refusal.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::TypingBegun => "typing_begun",
            Self::LeftQueue => "left_queue",
            Self::Changed => "changed",
            Self::NotEditable => "not_editable",
            Self::Invalid { .. } => "invalid",
        }
    }

    /// The refusal for a text that `validate_directive_text` rejected, with
    /// the rule worded as contracts section 4 words it.
    #[must_use]
    pub fn invalid_text(error: &HierarchyError) -> Self {
        let rule = match error {
            HierarchyError::Empty { .. } => "the text is blank".to_owned(),
            HierarchyError::TooLong { .. } => TOO_LONG_RULE.to_owned(),
            HierarchyError::ControlCharacter { .. } => {
                "the text has a control character".to_owned()
            }
            other => other.to_string(),
        };
        Self::Invalid { rule }
    }
}

/// An entry after the person edited it, with the text it had before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditedEntry {
    pub old_text: String,
    pub entry: WaitingDirective,
}

/// Where a report may go in its parent's queue (0015/FR-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportRoom {
    /// The sender's waiting report is replaced in place.
    Replace,
    /// A new entry at the end.
    Add,
    /// `REPORT_SHARE` reports wait already.
    NoRoomForReports,
    /// `QUEUE_LIMIT` entries wait already.
    Full,
}

/// What became of a report put in its parent's queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportPush {
    /// It took the place of the sender's waiting report, which is returned.
    Replaced {
        position: usize,
        replaced: WaitingDirective,
    },
    Added {
        position: usize,
    },
    Refused(ReportRoom),
    Closed,
}

/// What became of a directive put at the end of its target's queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectivePush {
    /// Its place, counted from 1.
    Added {
        position: usize,
    },
    /// `QUEUE_LIMIT` entries wait already (0012/FR-004).
    Full,
    Closed,
}

/// What a delivery round found at the head of one target's queue.
#[derive(Debug, Default)]
pub struct HeadClaim {
    /// Entries anywhere in the queue that waited past the limit, taken out.
    pub expired: Vec<WaitingDirective>,
    /// The head the caller now owns the delivery of, still in the queue; the
    /// caller ends the claim with `take_head`, `finish`, or `release`.
    pub head: Option<WaitingDirective>,
}

#[derive(Default)]
struct TargetQueue {
    waiting: VecDeque<WaitingDirective>,
    /// The entry that `take_head` took out for typing, kept until `release`
    /// or `typed_settled`, so the list shows it as being typed until its
    /// outcome is recorded (0058/D3). It counts as place 1.
    typing: Option<WaitingDirective>,
    /// One delivery per target at a time, so its writes and receipts keep
    /// their order (0011 D2) without one lock across every target.
    delivering: bool,
    last_typed: Option<Timestamp>,
}

impl TargetQueue {
    /// The place, counted from 1, of the waiting entry at `index`: the entry
    /// being typed is place 1, so the place a sender is answered and the
    /// list agree (0058/D3).
    fn place_of(&self, index: usize) -> usize {
        index + 1 + usize::from(self.typing.is_some())
    }

    /// The sender's waiting report that a newer one may replace: never the
    /// head whose delivery is claimed, which a delivery may be typing.
    fn replaceable_report_of(&self, sender: Sender) -> Option<usize> {
        let first_free = usize::from(self.delivering);
        self.waiting
            .iter()
            .enumerate()
            .skip(first_free)
            .find(|(_, waiting)| waiting.is_report_of(sender))
            .map(|(index, _)| index)
    }

    /// The index in `waiting` of the entry that the person's action means, or
    /// the first refusal of contracts section 4: being typed, left the queue,
    /// changed.
    fn index_for_person(&self, entry_id: EntryId, version: u32) -> Result<usize, EntryRefusal> {
        if self
            .typing
            .as_ref()
            .is_some_and(|typing| typing.entry_id == entry_id)
        {
            return Err(EntryRefusal::TypingBegun);
        }
        let index = self
            .waiting
            .iter()
            .position(|waiting| waiting.entry_id == entry_id)
            .ok_or(EntryRefusal::LeftQueue)?;
        let entry = &self.waiting[index];
        if entry.typing_begun {
            return Err(EntryRefusal::TypingBegun);
        }
        if entry.version != version {
            return Err(EntryRefusal::Changed);
        }
        Ok(index)
    }

    fn report_room(&self, sender: Sender) -> ReportRoom {
        if self.replaceable_report_of(sender).is_some() {
            return ReportRoom::Replace;
        }
        if self.waiting.len() >= QUEUE_LIMIT {
            return ReportRoom::Full;
        }
        let reports = self
            .waiting
            .iter()
            .filter(|waiting| waiting.origin.report_text().is_some())
            .count();
        if reports >= REPORT_SHARE {
            return ReportRoom::NoRoomForReports;
        }
        ReportRoom::Add
    }

    fn settled(&self, now: Timestamp) -> bool {
        self.last_typed
            .is_none_or(|typed| at_least(typed, now, SETTLE_AFTER_TYPING))
    }
}

/// The queue of every target, and whether a server stop closed them all.
#[derive(Default)]
struct Queues {
    by_target: HashMap<AgentId, TargetQueue>,
    /// Set by `close`: no directive enters after it, so none waits without
    /// an outcome (0012/FR-005).
    closed: bool,
}

/// The waiting directives of every target, oldest first per target. It lives
/// in memory only (spec A4).
#[derive(Default)]
pub struct DirectiveQueue {
    queues: Mutex<Queues>,
    work: Condvar,
}

impl DirectiveQueue {
    fn locked(&self) -> MutexGuard<'_, Queues> {
        self.queues.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[must_use]
    pub fn waiting_count(&self, target: AgentId) -> usize {
        self.locked()
            .by_target
            .get(&target)
            .map_or(0, |queue| queue.waiting.len())
    }

    /// Claims the delivery to `target` for a directive that has not entered
    /// the queue: only when nothing waits or is being delivered there and
    /// the settle gap has passed, so a new directive never overtakes; never
    /// once the queue is closed.
    #[must_use]
    pub fn claim_empty(&self, target: AgentId, now: Timestamp) -> bool {
        let mut queues = self.locked();
        if queues.closed {
            return false;
        }
        let queue = queues.by_target.entry(target).or_default();
        let free = queue.waiting.is_empty() && !queue.delivering && queue.settled(now);
        if free {
            queue.delivering = true;
        }
        free
    }

    /// Adds a directive at the end of its target's queue under one lock, so
    /// two senders cannot both pass the queue limit (0012/FR-004).
    pub fn push(&self, directive: WaitingDirective) -> DirectivePush {
        let mut queues = self.locked();
        if queues.closed {
            return DirectivePush::Closed;
        }
        let queue = queues.by_target.entry(directive.target).or_default();
        if queue.waiting.len() >= QUEUE_LIMIT {
            return DirectivePush::Full;
        }
        queue.waiting.push_back(directive);
        let position = queue.place_of(queue.waiting.len() - 1);
        drop(queues);
        self.work.notify_all();
        DirectivePush::Added { position }
    }

    /// Where a report of `sender` would go in `target`'s queue now.
    #[must_use]
    pub fn report_room(&self, target: AgentId, sender: AgentId) -> ReportRoom {
        self.locked()
            .by_target
            .get(&target)
            .map_or(ReportRoom::Add, |queue| {
                queue.report_room(Sender::Agent(sender))
            })
    }

    /// Puts a report in its parent's queue under one lock: it replaces the
    /// sender's waiting report in place, or joins the end when the queue and
    /// the report share have room (0015/FR-010). The replacement keeps the
    /// place but its own acceptance time, so the wait limit counts from it.
    pub fn push_report(&self, report: WaitingDirective) -> ReportPush {
        let mut queues = self.locked();
        if queues.closed {
            return ReportPush::Closed;
        }
        let queue = queues.by_target.entry(report.target).or_default();
        let pushed = match queue.report_room(report.sender) {
            ReportRoom::Replace => {
                let index = queue
                    .replaceable_report_of(report.sender)
                    .unwrap_or_default();
                let replaced = std::mem::replace(&mut queue.waiting[index], report);
                ReportPush::Replaced {
                    position: queue.place_of(index),
                    replaced,
                }
            }
            ReportRoom::Add => {
                queue.waiting.push_back(report);
                ReportPush::Added {
                    position: queue.place_of(queue.waiting.len() - 1),
                }
            }
            refused => ReportPush::Refused(refused),
        };
        drop(queues);
        self.work.notify_all();
        pushed
    }

    /// Takes every expired entry out, wherever it waits: a replaced report
    /// keeps its place with a newer time, so an older entry behind it must
    /// not wait for it (0012/FR-005). Then, when the target is free and
    /// settled, claims the delivery of the next head. A closed queue holds
    /// no head.
    pub fn claim_head(&self, target: AgentId, now: Timestamp) -> HeadClaim {
        let mut queues = self.locked();
        let Some(queue) = queues.by_target.get_mut(&target) else {
            return HeadClaim::default();
        };
        let (expired, kept): (VecDeque<_>, VecDeque<_>) = queue
            .waiting
            .drain(..)
            .partition(|waiting| at_least(waiting.accepted_at, now, WAIT_LIMIT));
        queue.waiting = kept;
        let mut claim = HeadClaim {
            expired: expired.into(),
            head: None,
        };
        if !queue.delivering && queue.settled(now) {
            claim.head = queue.waiting.front().cloned();
            queue.delivering = claim.head.is_some();
        }
        claim
    }

    /// Takes the claimed head out of the waiting entries for typing and says
    /// whether it was still there with the same version: a server stop or a
    /// person's withdrawal may have taken it, and an edit may have changed it
    /// since the claim. The entry moves to `typing` with `typing_begun` set.
    /// The claim stays until `finish` or `release`.
    #[must_use]
    pub fn take_head(&self, claimed: &WaitingDirective) -> bool {
        let mut queues = self.locked();
        let Some(queue) = queues.by_target.get_mut(&claimed.target) else {
            return false;
        };
        let Some(mut head) = queue
            .waiting
            .pop_front_if(|head| head.is_same_entry(claimed))
        else {
            return false;
        };
        head.typing_begun = true;
        queue.typing = Some(head);
        true
    }

    /// As `take_head`, for an entry that leaves the queue untyped: the office
    /// withdraws it, so it never shows as being typed.
    #[must_use]
    pub fn take_head_untyped(&self, claimed: &WaitingDirective) -> bool {
        self.locked()
            .by_target
            .get_mut(&claimed.target)
            .and_then(|queue| {
                queue
                    .waiting
                    .pop_front_if(|head| head.is_same_entry(claimed))
            })
            .is_some()
    }

    /// Marks the claimed task directive as typing begun when it is still at
    /// the head with the same version, and says whether it was. A task
    /// directive stays in the queue between its steps, so this is the moment
    /// a person's withdrawal or edit stops winning (0058/D3).
    #[must_use]
    pub fn begin_steps(&self, target: AgentId, entry_id: EntryId, version: u32) -> bool {
        let mut queues = self.locked();
        let Some(head) = queues
            .by_target
            .get_mut(&target)
            .and_then(|queue| queue.waiting.front_mut())
            .filter(|head| head.entry_id == entry_id && head.version == version)
        else {
            return false;
        };
        head.typing_begun = true;
        true
    }

    /// Takes the entry `entry_id` of `version` out of `target`'s queue for the
    /// person who withdraws it, or says why not (0058/D7). It may be the
    /// claimed head: the claim's `take_head` then finds it gone, so nothing of
    /// it is typed.
    ///
    /// # Errors
    /// The first refusal of contracts section 4 that applies.
    pub fn remove_by_person(
        &self,
        target: AgentId,
        entry_id: EntryId,
        version: u32,
    ) -> Result<WaitingDirective, EntryRefusal> {
        let mut queues = self.locked();
        let queue = queues
            .by_target
            .get_mut(&target)
            .ok_or(EntryRefusal::LeftQueue)?;
        let index = queue.index_for_person(entry_id, version)?;
        queue.waiting.remove(index).ok_or(EntryRefusal::LeftQueue)
    }

    /// Replaces the text of the entry `entry_id` of `version` in `target`'s
    /// queue for the person who edits it, and raises its version by 1, or says
    /// why not (0058/D8). `text_check` is the verdict on the new text, reported
    /// only after the kind check, so the order of contracts section 4 holds
    /// while the pure check ran before the lock. A claimed head that is edited
    /// is not typed: the claim's `take_head` finds another version.
    ///
    /// # Errors
    /// The first refusal of contracts section 4 that applies; nothing changes
    /// then.
    pub fn replace_text_by_person(
        &self,
        target: AgentId,
        entry_id: EntryId,
        version: u32,
        text: &str,
        text_check: Result<(), EntryRefusal>,
    ) -> Result<EditedEntry, EntryRefusal> {
        let mut queues = self.locked();
        let queue = queues
            .by_target
            .get_mut(&target)
            .ok_or(EntryRefusal::LeftQueue)?;
        let index = queue.index_for_person(entry_id, version)?;
        let entry = &mut queue.waiting[index];
        if !entry.is_editable() {
            return Err(EntryRefusal::NotEditable);
        }
        text_check?;
        let old_text = std::mem::replace(&mut entry.text, text.to_owned());
        entry.version = entry.version.saturating_add(1);
        Ok(EditedEntry {
            old_text,
            entry: entry.clone(),
        })
    }

    /// Ends a claim after a delivery: the next one waits the settle gap. The
    /// entry stays in `typing` until `typed_settled`.
    pub fn finish(&self, target: AgentId, now: Timestamp) {
        if let Some(queue) = self.locked().by_target.get_mut(&target) {
            queue.delivering = false;
            queue.last_typed = Some(now);
        }
    }

    /// Ends a claim that typed nothing.
    pub fn release(&self, target: AgentId) {
        if let Some(queue) = self.locked().by_target.get_mut(&target) {
            queue.delivering = false;
            queue.typing = None;
        }
    }

    /// Ends the "being typed" state of `entry_id`, once its outcome is
    /// recorded. A later round may have moved the next head to `typing`
    /// already, which this leaves alone.
    pub fn typed_settled(&self, target: AgentId, entry_id: EntryId) {
        if let Some(queue) = self.locked().by_target.get_mut(&target)
            && queue
                .typing
                .as_ref()
                .is_some_and(|typing| typing.entry_id == entry_id)
        {
            queue.typing = None;
        }
    }

    /// The entries of one target as the list shows them: the entry being
    /// typed first, then the waiting ones in order.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the waiting list of 0058 reads it in a later task"
        )
    )]
    #[must_use]
    pub fn entries(&self, target: AgentId) -> Vec<WaitingDirective> {
        self.locked()
            .by_target
            .get(&target)
            .map_or_else(Vec::new, |queue| {
                queue.typing.iter().chain(&queue.waiting).cloned().collect()
            })
    }

    /// The targets that have an entry waiting or being typed.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the waiting list of 0058 reads it in a later task"
        )
    )]
    #[must_use]
    pub fn targets(&self) -> Vec<AgentId> {
        self.locked()
            .by_target
            .iter()
            .filter(|(_, queue)| queue.typing.is_some() || !queue.waiting.is_empty())
            .map(|(target, _)| *target)
            .collect()
    }

    /// Takes every waiting directive of one target out of the queue.
    pub fn drain(&self, target: AgentId) -> Vec<WaitingDirective> {
        self.locked()
            .by_target
            .get_mut(&target)
            .map_or_else(Vec::new, |queue| queue.waiting.drain(..).collect())
    }

    /// Closes the queue for a server stop and takes every waiting directive
    /// of every target out: from now on nothing enters or is claimed.
    pub fn close(&self) -> Vec<WaitingDirective> {
        let mut queues = self.locked();
        queues.closed = true;
        queues
            .by_target
            .values_mut()
            .flat_map(|queue| queue.waiting.drain(..))
            .collect()
    }

    /// The targets that have directives waiting.
    #[must_use]
    pub fn targets_with_waiting(&self) -> Vec<AgentId> {
        self.locked()
            .by_target
            .iter()
            .filter(|(_, queue)| !queue.waiting.is_empty())
            .map(|(target, _)| *target)
            .collect()
    }

    /// Blocks until a directive waits or `timeout` passes, and says whether
    /// one waits.
    pub fn wait_for_work(&self, timeout: Duration) -> bool {
        let queues = self.locked();
        let (queues, _) = self
            .work
            .wait_timeout_while(queues, timeout, |queues| {
                queues
                    .by_target
                    .values()
                    .all(|queue| queue.waiting.is_empty())
            })
            .unwrap_or_else(PoisonError::into_inner);
        queues
            .by_target
            .values()
            .any(|queue| !queue.waiting.is_empty())
    }
}

/// True when at least `span` lies between `earlier` and `now`.
fn at_least(earlier: Timestamp, now: Timestamp, span: Duration) -> bool {
    let span_millis = i64::try_from(span.as_millis()).unwrap_or(i64::MAX);
    now.as_unix_millis()
        .saturating_sub(earlier.as_unix_millis())
        >= span_millis
}

#[cfg(test)]
#[path = "directive_queue.tests.rs"]
mod tests;
