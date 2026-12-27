// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use hierarchy_domain::{EntryId, HierarchyError, ReportKind};
use kernel::{Actor, AgentId, ScheduleId, Timestamp};

use crate::common::ports::{KeptEntryStore, KeptRow, KeptRowKey, KeptStoreAlerts};

/// How many directives may wait for one target (0012/FR-004).
pub const QUEUE_LIMIT: usize = 20;

/// How many of a target's waiting entries may be reports, so directives from
/// above always keep the rest of the queue (0015/FR-010).
pub const REPORT_SHARE: usize = 10;

/// How long a directive may wait before it is withdrawn (0012/FR-005).
pub const WAIT_LIMIT: Duration = Duration::from_mins(10);

/// How long the entries of a target that does not run stay kept, counted
/// from the first server start since the target last ran (0063/D5).
pub const KEPT_LIMIT: Duration = Duration::from_hours(24);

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
    /// The person, who sends an answer from Needs you (0055/D5) or a
    /// references message (0091/D12).
    Person,
    /// The office, which updates an agent's briefing (0068/D8).
    Office,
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
    /// The person's answer to a report from Needs you (0055/FR-002).
    Answer(AnswerEntry),
    /// The message that sends the person's line references to an agent
    /// (0091/D12); the `text` of the entry is the whole message.
    References,
    /// The person's request to review a memory (0101/FR-009). A restart ends
    /// the review, so it drops the entry.
    MemoryReview,
    /// The line that tells an agent the outcome of its confirmation request
    /// (0074 D4); `text` holds ids and fixed words only, never a name.
    OfficeNotice { text: String },
    /// The list of interrupted and asleep agents that a CEO reads after a
    /// server start (0088/FR-006). It wakes nobody, and a restart drops it.
    StartupReport { text: String },
    /// An update to the agent's briefing (0068/D8).
    BriefingUpdate,
    /// The name command of a renamed session (0102 D4). The entry holds no
    /// name: the host builds the line from the stored one when it types.
    SessionRename(QueuedRename),
}

/// The session that a name command belongs to, and whether it was typed once
/// and removed again, so the next failure ends it (0102/FR-003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedRename {
    /// The run that holds the renamed session, as the host names it.
    pub run_id: String,
    pub is_second_try: bool,
}

/// What an answer entry keeps besides its text (0055 data-model): the
/// report it replies to, the session it belongs to, and the item state that
/// Send carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerEntry {
    pub quoted: Option<QuotedAnswer>,
    /// The plain string of the session key of the agent's session at accept.
    pub session: String,
    pub item_state: AnswerItemState,
}

/// The report that an answer replies to, as the item held it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuotedAnswer {
    pub report_id: String,
    pub kind: ReportKind,
    /// The time the office accepted the report.
    pub at: Timestamp,
    /// The report text as the item stores it.
    pub quote: String,
}

/// The shown item state that Send carried: the held report, if any, and the
/// latest event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerItemState {
    pub report_id: Option<String>,
    pub event_id: String,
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
    /// Whether the office queued this entry to type the briefing of its
    /// target (0068/D8).
    #[must_use]
    pub const fn is_briefing_update(&self) -> bool {
        matches!(self, Self::BriefingUpdate)
    }

    /// The record text of a report or an end notice, which share the
    /// report share of a queue and the one place per sender.
    #[must_use]
    pub fn report_text(&self) -> Option<&str> {
        match self {
            Self::Report { text, .. } | Self::EndNotice { text } => Some(text),
            Self::Directive
            | Self::Objective { .. }
            | Self::Scheduled { .. }
            | Self::TaskDirective(_)
            | Self::Answer(_)
            | Self::References
            | Self::MemoryReview
            | Self::OfficeNotice { .. }
            | Self::StartupReport { .. }
            | Self::BriefingUpdate
            | Self::SessionRename(_) => None,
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
            | Self::TaskDirective(_)
            | Self::Answer(_)
            | Self::References
            | Self::MemoryReview
            | Self::OfficeNotice { .. }
            | Self::StartupReport { .. }
            | Self::BriefingUpdate
            | Self::SessionRename(_) => None,
        }
    }

    /// The answer attributes of an answer.
    #[must_use]
    pub fn answer(&self) -> Option<&AnswerEntry> {
        match self {
            Self::Answer(answer) => Some(answer),
            Self::Directive
            | Self::Report { .. }
            | Self::Objective { .. }
            | Self::EndNotice { .. }
            | Self::Scheduled { .. }
            | Self::TaskDirective(_)
            | Self::References
            | Self::MemoryReview
            | Self::OfficeNotice { .. }
            | Self::StartupReport { .. }
            | Self::BriefingUpdate
            | Self::SessionRename(_) => None,
        }
    }

    /// The renamed session of a name command.
    #[must_use]
    pub const fn rename(&self) -> Option<&QueuedRename> {
        match self {
            Self::SessionRename(rename) => Some(rename),
            _ => None,
        }
    }

    /// Whether this is the person's references message (0091/D12).
    #[must_use]
    pub const fn is_references(&self) -> bool {
        matches!(self, Self::References)
    }

    /// Whether the host records this entry through `PersonMessageOutcomes`.
    #[must_use]
    pub const fn is_person_message(&self) -> bool {
        matches!(self, Self::References | Self::MemoryReview)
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
/// reads. The wait limit counts `counted` plus the steady time since
/// `count_from`; `count_from` is `None` while the count is paused, which is
/// the case for an entry kept across a server restart until its target runs
/// again (0063/D5). `kept_since` is the wall time of the first server start
/// since the target last ran, `None` while the target runs.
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
    pub counted: Duration,
    pub count_from: Option<Timestamp>,
    pub kept_since: Option<Timestamp>,
    pub accepted_wall: Timestamp,
    pub origin: Origin,
    pub from_temp: bool,
    pub typing_begun: bool,
}

impl WaitingDirective {
    /// How long the entry has waited with its count running (0012/FR-005).
    #[must_use]
    pub fn waited(&self, now: Timestamp) -> Duration {
        let running = self.count_from.map_or(Duration::ZERO, |from| {
            let millis = now.as_unix_millis().saturating_sub(from.as_unix_millis());
            Duration::from_millis(u64::try_from(millis).unwrap_or(0))
        });
        self.counted.saturating_add(running)
    }

    /// Whether the target of the entry did not run for the whole `KEPT_LIMIT`
    /// since the first start that kept it; `wall_now` is the wall time, as
    /// `kept_since` is.
    pub(super) fn is_kept_too_long(&self, wall_now: Timestamp) -> bool {
        self.kept_since
            .is_some_and(|since| at_least(since, wall_now, KEPT_LIMIT))
    }

    /// A name command has no wait limit (0102/FR-003).
    fn is_expired(&self, now: Timestamp) -> bool {
        self.origin.rename().is_none() && self.waited(now) >= WAIT_LIMIT
    }

    /// A report and an end notice share the report share and the one place
    /// per sender, so the person can only withdraw them (0058/D8). A
    /// references message is built from the tray and the office fixes the text
    /// of a review request, so they are not edited either (0091/D12,
    /// 0101/FR-009), and a name command shows the stored name (0102/FR-003).
    pub(super) fn is_editable(&self) -> bool {
        self.origin.report_text().is_none()
            && !self.origin.is_briefing_update()
            && !self.origin.is_person_message()
            && self.origin.rename().is_none()
    }

    fn is_report_of(&self, sender: Sender) -> bool {
        self.origin.report_text().is_some() && self.sender == sender
    }

    /// True when the entry waits for one of `agents` or was sent by one.
    fn involves(&self, agents: &HashSet<AgentId>) -> bool {
        agents.contains(&self.target)
            || matches!(self.sender, Sender::Agent(sender) if agents.contains(&sender))
    }

    /// Whether `claimed` still names this entry in the text it had when the
    /// round claimed it: an edit raises the version (0058/D2).
    fn is_same_entry(&self, claimed: &Self) -> bool {
        self.entry_id == claimed.entry_id && self.version == claimed.version
    }
}

#[cfg(test)]
impl AnswerEntry {
    /// An answer to a report of the shown item, for tests.
    pub(crate) fn for_test() -> Self {
        Self {
            quoted: Some(QuotedAnswer {
                report_id: "report-1".to_owned(),
                kind: ReportKind::Question,
                at: Timestamp::from_unix_millis(1_700_000_000_000),
                quote: "Use option A or B?".to_owned(),
            }),
            session: "session-1".to_owned(),
            item_state: AnswerItemState {
                report_id: Some("report-1".to_owned()),
                event_id: "event-1".to_owned(),
            },
        }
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
            counted: Duration::ZERO,
            count_from: Some(accepted_at),
            kept_since: None,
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
    /// The store could not write the change, so the entry is unchanged
    /// (0063/D3).
    NotKept,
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
            Self::NotKept => "not_kept",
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
#[allow(
    clippy::large_enum_variant,
    reason = "the replaced entry is returned by value once per push; boxing it would only add an allocation"
)]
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
    /// The store could not keep the report; nothing changed (0063/D3).
    NotKept,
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
    /// The store could not keep the entry; nothing changed (0063/D3).
    NotKept,
}

/// What became of a name command put in its target's queue.
#[allow(
    clippy::large_enum_variant,
    reason = "the replaced entry is returned by value once per push; boxing it would only add an allocation"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenamePush {
    /// It took the place of the one that waited, which is returned.
    Replaced(WaitingDirective),
    Added,
    /// The queue is full or closed, or the store could not keep the entry.
    Refused(DirectivePush),
}

/// What became of an answer put at the end of its target's queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerPush {
    /// Its place, counted from 1.
    Added {
        position: usize,
    },
    /// An answer to this target waits or is being typed already.
    AlreadyWaiting,
    Closed,
    /// The store could not keep the entry; nothing changed (0063/D3).
    NotKept,
}

/// Why a take-back removed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakeBackMiss {
    /// The entry does not wait any more: the delivery took it for typing, or
    /// a person or the office removed it.
    NotWaiting,
    /// The store could not delete the row, so the entry stays waiting.
    RowKept,
}

/// What a delivery round found at the head of one target's queue.
#[derive(Debug, Default)]
pub struct HeadClaim {
    /// Entries anywhere in the queue that waited past the limit, taken out.
    pub expired: Vec<WaitingDirective>,
    /// The head the caller now owns the delivery of, still in the queue; the
    /// caller ends the claim with `take_head`, `finish`, or `release`.
    pub head: Option<WaitingDirective>,
    /// Tells this claim from later ones of the same target.
    pub number: u64,
}

/// How far a delivery had come with its entry when it broke off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrokenAt {
    /// The entry was not taken for typing, so nothing of it is typed.
    Untyped,
    Typing,
    /// The typing had ended, and its outcome was being recorded.
    Typed,
}

#[derive(Default)]
struct TargetQueue {
    waiting: VecDeque<WaitingDirective>,
    /// The entry that `take_head` took out for typing, kept until
    /// `typed_settled`, so the list shows it as being typed until its
    /// outcome is recorded (0058/D3). It counts as place 1.
    typing: Option<WaitingDirective>,
    /// One delivery per target at a time, so its writes and receipts keep
    /// their order (0011 D2) without one lock across every target.
    delivering: bool,
    /// The number of the latest claim.
    claim: u64,
    last_typed: Option<Timestamp>,
    /// Entries that `take_head` took for typing whose outcome `typed_settled`
    /// has not recorded yet. A later round may overwrite `typing` before an
    /// earlier outcome is recorded, so `typing` alone cannot tell (0063/D8).
    unsettled: usize,
    /// Whether the current claim took an entry with `take_head`; its
    /// `release` then lowers `unsettled`, because no `typed_settled` follows.
    claim_took_entry: bool,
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

    /// How many waiting entries count toward `QUEUE_LIMIT`: an answer is
    /// outside it (0055/D5).
    fn limited_count(&self) -> usize {
        self.waiting
            .iter()
            .filter(|waiting| waiting.origin.answer().is_none())
            .count()
    }

    /// The place in `waiting` of the name command that waits. One that is
    /// being typed is not in `waiting`.
    fn waiting_rename(&self) -> Option<usize> {
        self.waiting
            .iter()
            .position(|waiting| waiting.origin.rename().is_some())
    }

    fn has_answer(&self) -> bool {
        self.typing
            .iter()
            .chain(&self.waiting)
            .any(|entry| entry.origin.answer().is_some())
    }

    fn report_room(&self, sender: Sender) -> ReportRoom {
        if self.replaceable_report_of(sender).is_some() {
            return ReportRoom::Replace;
        }
        if self.limited_count() >= QUEUE_LIMIT {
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

    fn start_claim(&mut self) {
        self.delivering = true;
        self.claim += 1;
        self.claim_took_entry = false;
    }

    /// Whether a delivery runs or a typed entry has no recorded outcome yet.
    fn is_in_flight(&self) -> bool {
        self.delivering || self.unsettled > 0
    }

    fn settled(&self, now: Timestamp) -> bool {
        self.last_typed
            .is_none_or(|typed| at_least(typed, now, SETTLE_AFTER_TYPING))
    }
}

/// The words that start every alert of a failed store write; the store's own
/// message follows.
const ALERT_PREFIX: &str = "the office could not update a kept waiting entry: ";

/// The entries whose failed store write was alerted already, so a retry every
/// round raises no second alert for the same entry (0063/D3).
#[derive(Default)]
struct AlertedEntries(HashSet<EntryId>);

impl AlertedEntries {
    /// Adds the alert text to `messages` when any of `entry_ids` has none yet.
    fn note(&mut self, entry_ids: &[EntryId], message: &str, messages: &mut Vec<String>) {
        let mut is_new = false;
        for entry_id in entry_ids {
            is_new |= self.0.insert(*entry_id);
        }
        if is_new {
            messages.push(format!("{ALERT_PREFIX}{message}"));
        }
    }

    /// A write for the entry went through, so a later failure alerts again.
    fn forgive(&mut self, entry_ids: &[EntryId]) {
        for entry_id in entry_ids {
            self.0.remove(entry_id);
        }
    }
}

/// The queue of every target, and whether a server stop closed them all.
#[derive(Default)]
struct Queues {
    by_target: HashMap<AgentId, TargetQueue>,
    /// Set by `close`: no directive enters and nothing is claimed after it,
    /// and the entries stay kept (0063/D7).
    closed: bool,
    /// Entries whose typing ended and whose row could not be removed; every
    /// pass of the delivery thread tries them again (0063/D3).
    unremoved: Vec<EntryId>,
    alerted: AlertedEntries,
}

/// The waiting directives of every target, oldest first per target. Every
/// change of an entry writes the store first, under the queue lock, so the
/// stored rows equal the queue (0063/D2, D3).
pub struct DirectiveQueue {
    queues: Mutex<Queues>,
    work: Condvar,
    store: Arc<dyn KeptEntryStore>,
    alerts: Arc<dyn KeptStoreAlerts>,
    /// Set when a row was removed, cleared by the write log checkpoint that
    /// follows (0063/D6).
    rows_deleted: AtomicBool,
    /// Set after a failed count checkpoint raised its alert, so a store that
    /// keeps failing alerts once, not every 30 seconds (0063/D3).
    counts_alerted: AtomicBool,
}

impl DirectiveQueue {
    #[must_use]
    pub fn with_store(store: Arc<dyn KeptEntryStore>, alerts: Arc<dyn KeptStoreAlerts>) -> Self {
        Self {
            queues: Mutex::default(),
            work: Condvar::new(),
            store,
            alerts,
            rows_deleted: AtomicBool::new(false),
            counts_alerted: AtomicBool::new(false),
        }
    }

    /// Removes one row and notes that the write log may hold its text.
    fn remove_row(&self, entry_id: EntryId) -> Result<(), String> {
        self.store.remove(entry_id)?;
        self.rows_deleted.store(true, Ordering::SeqCst);
        Ok(())
    }

    fn remove_rows(&self, entry_ids: &[EntryId]) -> Result<(), String> {
        self.store.remove_all(entry_ids)?;
        self.rows_deleted.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// Removes the rows with these keys, for the start step, and notes
    /// that the write log may hold their text.
    ///
    /// # Errors
    /// The storage message; then no row left.
    pub fn remove_raw_rows(&self, keys: &[KeptRowKey]) -> Result<(), String> {
        self.store.remove_raw(keys)?;
        self.rows_deleted.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// Removes every row, for the start of an unreadable table, and notes
    /// that the write log may hold their text.
    ///
    /// # Errors
    /// The storage message.
    pub fn clear_rows(&self) -> Result<(), String> {
        self.store.clear()?;
        self.rows_deleted.store(true, Ordering::SeqCst);
        Ok(())
    }

    fn locked(&self) -> MutexGuard<'_, Queues> {
        self.queues.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `work` under the queue lock and, once the lock is released,
    /// raises the alerts that `work` collected: the alert port never runs
    /// under the queue lock.
    fn locked_reporting<T>(&self, work: impl FnOnce(&mut Queues, &mut Vec<String>) -> T) -> T {
        let mut messages = Vec::new();
        let answer = work(&mut self.locked(), &mut messages);
        for message in messages {
            self.alerts.store_failed(&message);
        }
        answer
    }

    /// How many entries wait for `target`, an answer included.
    #[must_use]
    pub fn waiting_count(&self, target: AgentId) -> usize {
        self.locked()
            .by_target
            .get(&target)
            .map_or(0, |queue| queue.waiting.len())
    }

    /// How many waiting entries count toward `QUEUE_LIMIT`: all but an
    /// answer (0055/D5).
    #[must_use]
    pub fn limited_count(&self, target: AgentId) -> usize {
        self.locked()
            .by_target
            .get(&target)
            .map_or(0, TargetQueue::limited_count)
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
            queue.start_claim();
        }
        free
    }

    /// Adds a directive at the end of its target's queue under one lock, so
    /// two senders cannot both pass the queue limit (0012/FR-004). The store
    /// keeps it first; when it cannot, nothing is queued.
    pub fn push(&self, directive: WaitingDirective) -> DirectivePush {
        let pushed = self.locked_reporting(|queues, messages| {
            if queues.closed {
                return DirectivePush::Closed;
            }
            let queue = queues.by_target.entry(directive.target).or_default();
            if queue.limited_count() >= QUEUE_LIMIT {
                return DirectivePush::Full;
            }
            match self.append(queue, directive, messages) {
                Some(position) => DirectivePush::Added { position },
                None => DirectivePush::NotKept,
            }
        });
        self.work.notify_all();
        pushed
    }

    /// Puts `entry` before every waiting entry of its target, under the cap
    /// of `push` (0068 D8): a briefing typed at a start comes before the
    /// entries that waited for the agent, but after an entry whose typing
    /// began, such as a task directive between its two steps (0052/FR-002).
    /// The store keeps it in the same place, so a restart restores it there.
    pub fn push_at_head(&self, entry: WaitingDirective) -> DirectivePush {
        let pushed = self.locked_reporting(|queues, messages| {
            if queues.closed {
                return DirectivePush::Closed;
            }
            let queue = queues.by_target.entry(entry.target).or_default();
            if queue.limited_count() >= QUEUE_LIMIT {
                return DirectivePush::Full;
            }
            if let Err(message) = self.store.insert_at_head(&entry) {
                messages.push(format!("{ALERT_PREFIX}{message}"));
                return DirectivePush::NotKept;
            }
            let at = queue
                .waiting
                .iter()
                .take_while(|waiting| waiting.typing_begun)
                .count();
            queue.waiting.insert(at, entry);
            DirectivePush::Added {
                position: queue.place_of(at),
            }
        });
        self.work.notify_all();
        pushed
    }

    /// Adds an answer at the end of its target's queue under one lock: one
    /// answer per target, and it counts toward neither `QUEUE_LIMIT` nor
    /// `REPORT_SHARE` (0055/D5). The store keeps it first.
    pub fn push_answer(&self, answer: WaitingDirective) -> AnswerPush {
        let pushed = self.locked_reporting(|queues, messages| {
            if queues.closed {
                return AnswerPush::Closed;
            }
            let queue = queues.by_target.entry(answer.target).or_default();
            if queue.has_answer() {
                return AnswerPush::AlreadyWaiting;
            }
            match self.append(queue, answer, messages) {
                Some(position) => AnswerPush::Added { position },
                None => AnswerPush::NotKept,
            }
        });
        self.work.notify_all();
        pushed
    }

    /// Keeps `entry` in the store, then puts it at the end of `queue`; says
    /// its place, or `None` when the store could not keep it.
    fn append(
        &self,
        queue: &mut TargetQueue,
        entry: WaitingDirective,
        messages: &mut Vec<String>,
    ) -> Option<usize> {
        if let Err(message) = self.store.insert(&entry) {
            messages.push(format!("{ALERT_PREFIX}{message}"));
            return None;
        }
        queue.waiting.push_back(entry);
        Some(queue.place_of(queue.waiting.len() - 1))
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
    /// place but its own count, so the wait limit counts from it. The store
    /// keeps it first; when it cannot, nothing changes.
    pub fn push_report(&self, report: WaitingDirective) -> ReportPush {
        let pushed = self.locked_reporting(|queues, messages| {
            if queues.closed {
                return ReportPush::Closed;
            }
            let queue = queues.by_target.entry(report.target).or_default();
            let room = queue.report_room(report.sender);
            if !matches!(room, ReportRoom::Replace | ReportRoom::Add) {
                return ReportPush::Refused(room);
            }
            let replaced_at = (room == ReportRoom::Replace).then(|| {
                queue
                    .replaceable_report_of(report.sender)
                    .unwrap_or_default()
            });
            let stored = match replaced_at {
                Some(index) => self.store.replace(queue.waiting[index].entry_id, &report),
                None => self.store.insert(&report),
            };
            if let Err(message) = stored {
                messages.push(format!("{ALERT_PREFIX}{message}"));
                return ReportPush::NotKept;
            }
            if let Some(index) = replaced_at {
                // The replace deleted the old row, whose text the log holds.
                self.rows_deleted.store(true, Ordering::SeqCst);
                let replaced = std::mem::replace(&mut queue.waiting[index], report);
                return ReportPush::Replaced {
                    position: queue.place_of(index),
                    replaced,
                };
            }
            queue.waiting.push_back(report);
            ReportPush::Added {
                position: queue.place_of(queue.waiting.len() - 1),
            }
        });
        self.work.notify_all();
        pushed
    }

    /// Puts a name command in its target's queue under one lock: in the place
    /// of the one that waits, whose typing has not begun, or at the end
    /// (0102 D4). The store keeps it first; when it cannot, nothing changes.
    pub fn push_rename(&self, rename: WaitingDirective) -> RenamePush {
        let pushed = self.locked_reporting(|queues, messages| {
            if queues.closed {
                return RenamePush::Refused(DirectivePush::Closed);
            }
            let queue = queues.by_target.entry(rename.target).or_default();
            if let Some(index) = queue.waiting_rename() {
                if let Err(message) = self.store.replace(queue.waiting[index].entry_id, &rename) {
                    messages.push(format!("{ALERT_PREFIX}{message}"));
                    return RenamePush::Refused(DirectivePush::NotKept);
                }
                self.rows_deleted.store(true, Ordering::SeqCst);
                let replaced = std::mem::replace(&mut queue.waiting[index], rename);
                return RenamePush::Replaced(replaced);
            }
            if queue.limited_count() >= QUEUE_LIMIT {
                return RenamePush::Refused(DirectivePush::Full);
            }
            match self.append(queue, rename, messages) {
                Some(_) => RenamePush::Added,
                None => RenamePush::Refused(DirectivePush::NotKept),
            }
        });
        self.work.notify_all();
        pushed
    }

    /// Puts the name command that `take_head` took back at the head as
    /// `rename`, and ends the claim as `finish` does. Says no when a newer
    /// name command waits, when the queue is closed, or when the store cannot
    /// keep it; the caller then ends the entry and the claim (0102 D5a).
    pub fn return_rename(
        &self,
        taken: &WaitingDirective,
        rename: QueuedRename,
        now: Timestamp,
    ) -> bool {
        let is_returned = self.locked_reporting(|queues, messages| {
            let Queues {
                by_target,
                closed,
                alerted,
                ..
            } = queues;
            let Some(queue) = by_target.get_mut(&taken.target) else {
                return false;
            };
            if *closed || queue.waiting_rename().is_some() {
                return false;
            }
            if let Err(message) = self.store.mark_typing(taken.entry_id, false) {
                alerted.note(&[taken.entry_id], &message, messages);
                return false;
            }
            let mut entry = taken.clone();
            entry.typing_begun = false;
            entry.origin = Origin::SessionRename(rename);
            queue.waiting.push_front(entry);
            queue.typing = None;
            queue.unsettled = queue.unsettled.saturating_sub(1);
            queue.delivering = false;
            queue.claim_took_entry = false;
            queue.last_typed = Some(now);
            true
        });
        self.work.notify_all();
        is_returned
    }

    /// Takes every expired entry out, wherever it waits: a replaced report
    /// keeps its place with a newer count, so an older entry behind it must
    /// not wait for it (0012/FR-005). An entry with a paused count never
    /// expires. Then, when the target is free and settled, claims the
    /// delivery of the next head. A closed queue holds no head. When the
    /// store cannot remove an expired entry, it stays and nothing is claimed
    /// for the target in this round, so it is never typed after its limit.
    pub fn claim_head(&self, target: AgentId, now: Timestamp) -> HeadClaim {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target,
                closed,
                alerted,
                ..
            } = queues;
            if *closed {
                return HeadClaim::default();
            }
            let Some(queue) = by_target.get_mut(&target) else {
                return HeadClaim::default();
            };
            let mut claim = HeadClaim::default();
            let expired_ids: Vec<EntryId> = queue
                .waiting
                .iter()
                .filter(|waiting| waiting.is_expired(now))
                .map(|waiting| waiting.entry_id)
                .collect();
            if !expired_ids.is_empty() {
                if let Err(message) = self.remove_rows(&expired_ids) {
                    alerted.note(&expired_ids, &message, messages);
                    return claim;
                }
                alerted.forgive(&expired_ids);
                let (expired, kept): (VecDeque<_>, VecDeque<_>) = queue
                    .waiting
                    .drain(..)
                    .partition(|waiting| waiting.is_expired(now));
                queue.waiting = kept;
                claim.expired = expired.into();
            }
            if !queue.delivering && queue.settled(now) {
                claim.head = queue.waiting.front().cloned();
                if claim.head.is_some() {
                    queue.start_claim();
                    claim.number = queue.claim;
                }
            }
            claim
        })
    }

    /// Takes the claimed head out of the waiting entries for typing and says
    /// whether it was still there with the same version: a server stop may
    /// have kept it, a person's withdrawal may have taken it, and an edit may
    /// have changed it since the claim. The store marks the typing first, so
    /// a crash never types it again; when it cannot, the entry stays and
    /// nothing is typed. The entry moves to `typing` with `typing_begun` set.
    /// The claim stays until `finish` or `release`.
    #[must_use]
    pub fn take_head(&self, claimed: &WaitingDirective) -> bool {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target,
                closed,
                alerted,
                ..
            } = queues;
            if *closed {
                return false;
            }
            let Some(queue) = by_target.get_mut(&claimed.target) else {
                return false;
            };
            let Some(head) = queue
                .waiting
                .front()
                .filter(|head| head.is_same_entry(claimed))
            else {
                return false;
            };
            let entry_id = head.entry_id;
            if let Err(message) = self.store.mark_typing(entry_id, true) {
                alerted.note(&[entry_id], &message, messages);
                return false;
            }
            alerted.forgive(&[entry_id]);
            let Some(mut head) = queue.waiting.pop_front() else {
                return false;
            };
            head.typing_begun = true;
            queue.typing = Some(head);
            queue.unsettled += 1;
            queue.claim_took_entry = true;
            true
        })
    }

    /// As `take_head`, for an entry that leaves the queue untyped: the office
    /// withdraws it, so it never shows as being typed. The store removes the
    /// row first; when it cannot, the entry stays for the next round.
    #[must_use]
    pub fn take_head_untyped(&self, claimed: &WaitingDirective) -> bool {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let Some(queue) = by_target.get_mut(&claimed.target) else {
                return false;
            };
            let Some(head) = queue
                .waiting
                .front()
                .filter(|head| head.is_same_entry(claimed))
            else {
                return false;
            };
            let entry_id = head.entry_id;
            if let Err(message) = self.remove_row(entry_id) {
                alerted.note(&[entry_id], &message, messages);
                return false;
            }
            alerted.forgive(&[entry_id]);
            queue.waiting.pop_front().is_some()
        })
    }

    /// Marks the claimed task directive as typing begun when it is still at
    /// the head with the same version, and says whether it was. A task
    /// directive stays in the queue between its steps, so this is the moment
    /// a person's withdrawal or edit stops winning (0058/D3). The store
    /// marks it first; when it cannot, nothing begins.
    #[must_use]
    pub fn begin_steps(&self, target: AgentId, entry_id: EntryId, version: u32) -> bool {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target,
                closed,
                alerted,
                ..
            } = queues;
            if *closed {
                return false;
            }
            let Some(head) = by_target
                .get_mut(&target)
                .and_then(|queue| queue.waiting.front_mut())
                .filter(|head| head.entry_id == entry_id && head.version == version)
            else {
                return false;
            };
            if let Err(message) = self.store.mark_typing(entry_id, true) {
                alerted.note(&[entry_id], &message, messages);
                return false;
            }
            alerted.forgive(&[entry_id]);
            head.typing_begun = true;
            true
        })
    }

    /// Ends the typing begun of the waiting task directive `entry_id`, which
    /// a normal stop does for a directive between its two steps, so the entry
    /// is not cut off at the next start (0063/D8 step 3). The store writes
    /// first; when it cannot, `typing_begun` stays set in memory too, and the
    /// entry is cut off at the next start. Says whether it was cleared.
    pub fn end_typing_begun(&self, target: AgentId, entry_id: EntryId) -> bool {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let Some(entry) = by_target
                .get_mut(&target)
                .and_then(|queue| {
                    queue
                        .waiting
                        .iter_mut()
                        .find(|entry| entry.entry_id == entry_id)
                })
                .filter(|entry| entry.typing_begun)
            else {
                return false;
            };
            if let Err(message) = self.store.mark_typing(entry_id, false) {
                alerted.note(&[entry_id], &message, messages);
                return false;
            }
            alerted.forgive(&[entry_id]);
            entry.typing_begun = false;
            true
        })
    }

    /// Takes the entry `entry_id` of `version` out of `target`'s queue for the
    /// person who withdraws it, or says why not (0058/D7). It may be the
    /// claimed head: the claim's `take_head` then finds it gone, so nothing of
    /// it is typed. The store removes the row first, so a withdrawn entry
    /// never comes back.
    ///
    /// # Errors
    /// The first refusal of contracts section 4 that applies, or `NotKept`
    /// when the store cannot remove the row; the entry stays then.
    pub fn remove_by_person(
        &self,
        target: AgentId,
        entry_id: EntryId,
        version: u32,
    ) -> Result<WaitingDirective, EntryRefusal> {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let queue = by_target.get_mut(&target).ok_or(EntryRefusal::LeftQueue)?;
            let index = queue.index_for_person(entry_id, version)?;
            if let Err(message) = self.remove_row(entry_id) {
                alerted.note(&[entry_id], &message, messages);
                return Err(EntryRefusal::NotKept);
            }
            alerted.forgive(&[entry_id]);
            queue.waiting.remove(index).ok_or(EntryRefusal::LeftQueue)
        })
    }

    /// Takes the waiting entry `entry_id` out of `target`'s queue for the
    /// office, which withdraws it while the target keeps its entries
    /// (0063/D5). `None` when the entry is gone already, for example because
    /// the person withdrew it first, so one removal records once. The store
    /// removes the row first; when it cannot, the entry stays for the next
    /// round.
    pub fn remove_by_office(&self, target: AgentId, entry_id: EntryId) -> Option<WaitingDirective> {
        self.remove_waiting(target, entry_id).ok()
    }

    /// As `remove_by_office`, but says why nothing was removed: the entry did
    /// not wait any more, or its row would not go and it stays (0055/D10).
    pub fn take_back(&self, target: AgentId, entry_id: EntryId) -> Result<(), TakeBackMiss> {
        self.remove_waiting(target, entry_id).map(|_| ())
    }

    pub(super) fn remove_waiting(
        &self,
        target: AgentId,
        entry_id: EntryId,
    ) -> Result<WaitingDirective, TakeBackMiss> {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let queue = by_target.get_mut(&target).ok_or(TakeBackMiss::NotWaiting)?;
            let index = queue
                .waiting
                .iter()
                .position(|waiting| waiting.entry_id == entry_id)
                .ok_or(TakeBackMiss::NotWaiting)?;
            if let Err(message) = self.remove_row(entry_id) {
                alerted.note(&[entry_id], &message, messages);
                return Err(TakeBackMiss::RowKept);
            }
            alerted.forgive(&[entry_id]);
            queue.waiting.remove(index).ok_or(TakeBackMiss::NotWaiting)
        })
    }

    /// Whether an answer to `target` waits or is being typed.
    #[must_use]
    pub fn has_answer(&self, target: AgentId) -> bool {
        self.locked()
            .by_target
            .get(&target)
            .is_some_and(TargetQueue::has_answer)
    }

    /// The waiting entries of one target in order, without the one being
    /// typed.
    #[must_use]
    pub fn waiting_of(&self, target: AgentId) -> Vec<WaitingDirective> {
        self.locked()
            .by_target
            .get(&target)
            .map_or_else(Vec::new, |queue| queue.waiting.iter().cloned().collect())
    }

    /// Replaces the text of the entry `entry_id` of `version` in `target`'s
    /// queue for the person who edits it, and raises its version by 1, or says
    /// why not (0058/D8). `text_check` is the verdict on the new text, reported
    /// only after the kind check, so the order of contracts section 4 holds
    /// while the pure check ran before the lock. A claimed head that is edited
    /// is not typed: the claim's `take_head` finds another version. The store
    /// writes the new body first, so an old text is never typed after a crash.
    ///
    /// # Errors
    /// The first refusal of contracts section 4 that applies, or `NotKept`
    /// when the store cannot write the body; nothing changes then.
    pub fn replace_text_by_person(
        &self,
        target: AgentId,
        entry_id: EntryId,
        version: u32,
        text: &str,
        text_check: Result<(), EntryRefusal>,
    ) -> Result<EditedEntry, EntryRefusal> {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let queue = by_target.get_mut(&target).ok_or(EntryRefusal::LeftQueue)?;
            let index = queue.index_for_person(entry_id, version)?;
            if !queue.waiting[index].is_editable() {
                return Err(EntryRefusal::NotEditable);
            }
            text_check?;
            let mut edited = queue.waiting[index].clone();
            let old_text = std::mem::replace(&mut edited.text, text.to_owned());
            edited.version = edited.version.saturating_add(1);
            if let Err(message) = self.store.update_body(&edited) {
                alerted.note(&[entry_id], &message, messages);
                return Err(EntryRefusal::NotKept);
            }
            alerted.forgive(&[entry_id]);
            queue.waiting[index] = edited.clone();
            Ok(EditedEntry {
                old_text,
                entry: edited,
            })
        })
    }

    /// Puts `text` into the claimed office entry and raises its version when
    /// the text is new, so the briefing typed is the one built last
    /// (0068/D8). `None` when the entry left the queue or changed since the
    /// claim, or the store could not keep the new text; the caller then
    /// builds again on the next round.
    pub fn refresh_office_text(
        &self,
        claimed: &WaitingDirective,
        text: &str,
    ) -> Option<WaitingDirective> {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let queue = by_target.get_mut(&claimed.target)?;
            let index = queue
                .waiting
                .iter()
                .position(|waiting| waiting.is_same_entry(claimed))?;
            if queue.waiting[index].text == text {
                return Some(queue.waiting[index].clone());
            }
            let mut refreshed = queue.waiting[index].clone();
            text.clone_into(&mut refreshed.text);
            refreshed.version = refreshed.version.saturating_add(1);
            if let Err(message) = self.store.update_body(&refreshed) {
                alerted.note(&[refreshed.entry_id], &message, messages);
                return None;
            }
            alerted.forgive(&[refreshed.entry_id]);
            queue.waiting[index] = refreshed.clone();
            Some(refreshed)
        })
    }

    /// Ends a claim after a delivery: the next one waits the settle gap. The
    /// entry stays in `typing` until `typed_settled`.
    pub fn finish(&self, target: AgentId, now: Timestamp) {
        if let Some(queue) = self.locked().by_target.get_mut(&target) {
            queue.delivering = false;
            queue.claim_took_entry = false;
            queue.last_typed = Some(now);
        }
        self.work.notify_all();
    }

    /// Ends a claim that typed nothing. The entry in `typing` belongs to an
    /// earlier round whose outcome is not recorded yet, so it stays until
    /// `typed_settled`; an entry that this claim took and never typed has no
    /// outcome to wait for, so it stops counting as unsettled.
    pub fn release(&self, target: AgentId) {
        if let Some(queue) = self.locked().by_target.get_mut(&target) {
            queue.delivering = false;
            if std::mem::take(&mut queue.claim_took_entry) {
                queue.unsettled = queue.unsettled.saturating_sub(1);
            }
        }
        self.work.notify_all();
    }

    /// Ends the claim `number` of a delivery that broke off, unless it ended
    /// before, and says how far the delivery had come. An entry that was taken
    /// for typing stays in `typing` until `typed_settled`.
    pub fn break_claim(&self, head: &WaitingDirective, number: u64) -> BrokenAt {
        let mut queues = self.locked();
        let Some(queue) = queues.by_target.get_mut(&head.target) else {
            return BrokenAt::Untyped;
        };
        let is_taken = queue
            .typing
            .as_ref()
            .is_some_and(|typing| typing.entry_id == head.entry_id);
        let holds_claim = queue.delivering && queue.claim == number;
        if holds_claim {
            queue.delivering = false;
            queue.claim_took_entry = false;
        }
        drop(queues);
        self.work.notify_all();
        match (is_taken, holds_claim) {
            (false, _) => BrokenAt::Untyped,
            (true, true) => BrokenAt::Typing,
            (true, false) => BrokenAt::Typed,
        }
    }

    /// Puts the task directive that waits right behind a briefing update at the
    /// head before it, and says whether it did. Only the order in memory
    /// changes: after a restart of the server the next round does it again.
    pub(super) fn put_task_before_briefing(&self, target: AgentId) -> bool {
        let is_moved = self
            .locked()
            .by_target
            .get_mut(&target)
            .is_some_and(|queue| {
                let briefing_stands_before_a_task = !queue.delivering
                    && matches!(
                        (queue.waiting.front(), queue.waiting.get(1)),
                        (Some(first), Some(second))
                            if first.origin.is_briefing_update() && second.origin.task().is_some()
                    );
                if briefing_stands_before_a_task {
                    queue.waiting.swap(0, 1);
                }
                briefing_stands_before_a_task
            });
        if is_moved {
            self.work.notify_all();
        }
        is_moved
    }

    /// Ends the "being typed" state of `entry_id`, once its outcome is
    /// recorded, and removes its row, also when a later round moved the next
    /// head to `typing` already, which this leaves alone. Its outcome is
    /// recorded, so a failed removal goes on: the entry joins the retry list
    /// of `retry_unremoved` and one alert is raised.
    pub fn typed_settled(&self, target: AgentId, entry_id: EntryId) {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target,
                unremoved,
                alerted,
                ..
            } = queues;
            match self.remove_row(entry_id) {
                Ok(()) => alerted.forgive(&[entry_id]),
                Err(message) => {
                    if !unremoved.contains(&entry_id) {
                        unremoved.push(entry_id);
                    }
                    alerted.note(&[entry_id], &message, messages);
                }
            }
            let Some(queue) = by_target.get_mut(&target) else {
                return;
            };
            if queue
                .typing
                .as_ref()
                .is_some_and(|typing| typing.entry_id == entry_id)
            {
                queue.typing = None;
            }
            queue.unsettled = queue.unsettled.saturating_sub(1);
        });
        self.work.notify_all();
    }

    /// Tries again to remove the rows of typed entries whose removal failed.
    pub fn retry_unremoved(&self) {
        self.locked_reporting(|queues, messages| {
            let Queues {
                unremoved, alerted, ..
            } = queues;
            for entry_id in std::mem::take(unremoved) {
                match self.remove_row(entry_id) {
                    Ok(()) => alerted.forgive(&[entry_id]),
                    Err(message) => {
                        unremoved.push(entry_id);
                        alerted.note(&[entry_id], &message, messages);
                    }
                }
            }
        });
    }

    /// The entries of one target as the list shows them: the entry being
    /// typed first, then the waiting ones in order.
    #[must_use]
    pub fn entries(&self, target: AgentId) -> Vec<WaitingDirective> {
        self.locked()
            .by_target
            .get(&target)
            .map_or_else(Vec::new, |queue| {
                queue.typing.iter().chain(&queue.waiting).cloned().collect()
            })
    }

    /// Takes every waiting entry out that waits for one of `agents` or was
    /// sent by one, wherever it waits (0044/FR-002), in one store
    /// transaction. When the store cannot remove them, they all stay and the
    /// answer is `None`.
    pub fn take_involving(&self, agents: &HashSet<AgentId>) -> Option<Vec<WaitingDirective>> {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let entry_ids: Vec<EntryId> = by_target
                .values()
                .flat_map(|queue| queue.waiting.iter())
                .filter(|waiting| waiting.involves(agents))
                .map(|waiting| waiting.entry_id)
                .collect();
            if entry_ids.is_empty() {
                return Some(Vec::new());
            }
            if let Err(message) = self.remove_rows(&entry_ids) {
                alerted.note(&entry_ids, &message, messages);
                return None;
            }
            alerted.forgive(&entry_ids);
            let mut taken = Vec::new();
            for queue in by_target.values_mut() {
                let (involved, kept): (VecDeque<_>, VecDeque<_>) = queue
                    .waiting
                    .drain(..)
                    .partition(|waiting| waiting.involves(agents));
                queue.waiting = kept;
                taken.extend(involved);
            }
            Some(taken)
        })
    }

    /// The targets that have an entry waiting or being typed.
    #[must_use]
    pub fn targets(&self) -> Vec<AgentId> {
        self.locked()
            .by_target
            .iter()
            .filter(|(_, queue)| queue.typing.is_some() || !queue.waiting.is_empty())
            .map(|(target, _)| *target)
            .collect()
    }

    /// Takes every waiting directive of one target out of the queue, in one
    /// store transaction. When the store cannot remove them, they all stay
    /// and nothing is taken; the next round tries again.
    pub fn drain(&self, target: AgentId) -> Vec<WaitingDirective> {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let Some(queue) = by_target.get_mut(&target) else {
                return Vec::new();
            };
            let entry_ids: Vec<EntryId> =
                queue.waiting.iter().map(|entry| entry.entry_id).collect();
            if entry_ids.is_empty() {
                return Vec::new();
            }
            if let Err(message) = self.remove_rows(&entry_ids) {
                alerted.note(&entry_ids, &message, messages);
                return Vec::new();
            }
            alerted.forgive(&entry_ids);
            queue.waiting.drain(..).collect()
        })
    }

    /// Closes the queue for a server stop: from now on nothing enters or is
    /// claimed, and every waiting entry stays kept (0063/D7). Ends of
    /// deliveries wake the waiter of `wait_until_idle`.
    pub fn close(&self) {
        self.locked().closed = true;
        self.work.notify_all();
    }

    /// Whether the queue is closed.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.locked().closed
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

    /// Blocks until no target has a delivery in flight and no taken entry
    /// has an unrecorded outcome, or `timeout` passes, and says whether the
    /// queue is idle. A normal stop waits here after `close` (0063/D8).
    pub fn wait_until_idle(&self, timeout: Duration) -> bool {
        let queues = self.locked();
        let (queues, _) = self
            .work
            .wait_timeout_while(queues, timeout, |queues| {
                queues.by_target.values().any(TargetQueue::is_in_flight)
            })
            .unwrap_or_else(PoisonError::into_inner);
        !queues.by_target.values().any(TargetQueue::is_in_flight)
    }

    /// The counted time of every entry whose count runs, for the checkpoint
    /// of the stored counts (0063/D6).
    #[must_use]
    pub fn entries_counting(&self, now: Timestamp) -> Vec<(EntryId, Duration)> {
        self.locked()
            .by_target
            .values()
            .flat_map(|queue| queue.waiting.iter())
            .filter(|waiting| waiting.count_from.is_some())
            .map(|waiting| (waiting.entry_id, waiting.waited(now)))
            .collect()
    }

    /// Writes the counted time of every entry whose count runs, so a crash
    /// loses at most the time since the last call (0063/D6). Nothing is
    /// written when no count runs. A failure raises one storage alert until a
    /// later checkpoint succeeds.
    ///
    /// # Errors
    /// The storage message.
    pub fn save_counts(&self, now: Timestamp) -> Result<(), String> {
        let counts = self.entries_counting(now);
        if counts.is_empty() {
            return Ok(());
        }
        let saved = self.store.save_counts(&counts);
        match &saved {
            Ok(()) => self.counts_alerted.store(false, Ordering::SeqCst),
            Err(message) => {
                if !self.counts_alerted.swap(true, Ordering::SeqCst) {
                    self.alerts
                        .store_failed(&format!("{ALERT_PREFIX}{message}"));
                }
            }
        }
        saved
    }

    /// Truncates the write log when a row was removed since the last call, so
    /// the text of a removed entry leaves the disk. A failed truncation is
    /// tried again by the next call (0063/D6).
    ///
    /// # Errors
    /// The storage message, for example a reader that keeps the log busy.
    pub fn checkpoint_log_after_removal(&self) -> Result<(), String> {
        if !self.rows_deleted.swap(false, Ordering::SeqCst) {
            return Ok(());
        }
        self.store.checkpoint_log().inspect_err(|_| {
            self.rows_deleted.store(true, Ordering::SeqCst);
        })
    }

    /// The target runs again: its paused counts start from `now` and its
    /// `kept_since` ends. The store clears `kept_since` first, and only when
    /// the target has a paused entry or a `kept_since`. Says whether the
    /// entries run now; when the store cannot write, they stay paused and the
    /// next round tries again (0063/D5).
    pub fn runs_again(&self, target: AgentId, now: Timestamp) -> bool {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let Some(queue) = by_target.get_mut(&target) else {
                return true;
            };
            let needs_start = queue
                .waiting
                .iter()
                .any(|waiting| waiting.count_from.is_none() || waiting.kept_since.is_some());
            if !needs_start {
                return true;
            }
            if let Err(message) = self.store.runs_again(target) {
                let entry_ids: Vec<EntryId> = queue.waiting.iter().map(|w| w.entry_id).collect();
                alerted.note(&entry_ids, &message, messages);
                return false;
            }
            for waiting in &mut queue.waiting {
                waiting.count_from.get_or_insert(now);
                waiting.kept_since = None;
            }
            true
        })
    }

    /// Puts the entries that the start step kept back into their queues in
    /// the order given, with the count paused and no store write: the rows
    /// are there already. A row without `kept_since` gets `kept_since_default`,
    /// so the 24 hours of 0063/D5 run for the entries of a first restart too.
    pub fn restore(&self, rows: Vec<KeptRow>, kept_since_default: Timestamp) {
        let mut queues = self.locked();
        for row in rows {
            let mut entry = row.entry;
            entry.typing_begun = row.typing_begun;
            entry.counted = row.counted;
            entry.count_from = None;
            entry.kept_since = row.kept_since.or(Some(kept_since_default));
            queues
                .by_target
                .entry(entry.target)
                .or_default()
                .waiting
                .push_back(entry);
        }
        drop(queues);
        self.work.notify_all();
    }
}

/// True when at least `span` lies between `earlier` and `now`.
pub(super) fn at_least(earlier: Timestamp, now: Timestamp, span: Duration) -> bool {
    let span_millis = i64::try_from(span.as_millis()).unwrap_or(i64::MAX);
    now.as_unix_millis()
        .saturating_sub(earlier.as_unix_millis())
        >= span_millis
}

#[path = "directive_queue_wake.rs"]
mod wake_entries;

pub(super) use self::wake_entries::SettledEntries;

#[cfg(test)]
#[path = "directive_queue.tests.rs"]
mod tests;
