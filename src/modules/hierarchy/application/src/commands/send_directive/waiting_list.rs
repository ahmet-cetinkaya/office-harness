// SPDX-License-Identifier: AGPL-3.0-or-later

//! The waiting list the person reads (0058/D5, FR-001): one line per entry of
//! a target's queue, with its place, kind, sender, and the reason it waits.

use hierarchy_domain::{EntryId, ReportKind};
use kernel::{Actor, AgentId, ScheduleId, Timestamp};

use super::{Origin, SendDirectiveHandler, Sender, WaitingDirective};
use crate::common::errors::HierarchyApplicationError;
use crate::common::ports::WaitCause;

/// What a waiting entry is, in the words of contracts section 2. A kind that a
/// later change adds must name itself here: the map from `Origin` has no
/// catch-all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Directive,
    TaskDirective,
    Report,
    TempObjective,
    EndNotice,
    ScheduledDirective,
    Answer,
    References,
    MemoryReview,
    OfficeNotice,
    StartupReport,
    BriefingUpdate,
    SessionRename,
}

impl EntryKind {
    fn of(origin: &Origin) -> Self {
        match origin {
            Origin::Directive => Self::Directive,
            Origin::TaskDirective(_) => Self::TaskDirective,
            Origin::Report { .. } => Self::Report,
            Origin::Objective { .. }
            | Origin::Scheduled {
                objective: true, ..
            } => Self::TempObjective,
            Origin::EndNotice { .. } => Self::EndNotice,
            Origin::Answer(_) => Self::Answer,
            Origin::References => Self::References,
            Origin::MemoryReview => Self::MemoryReview,
            Origin::OfficeNotice { .. } => Self::OfficeNotice,
            Origin::StartupReport { .. } => Self::StartupReport,
            Origin::BriefingUpdate => Self::BriefingUpdate,
            Origin::SessionRename(_) => Self::SessionRename,
            Origin::Scheduled {
                objective: false, ..
            } => Self::ScheduledDirective,
        }
    }

    /// The word that the wire carries for this kind.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Directive => "directive",
            Self::TaskDirective => "task_directive",
            Self::Report => "report",
            Self::TempObjective => "temp_objective",
            Self::EndNotice => "end_notice",
            Self::ScheduledDirective => "scheduled_directive",
            Self::Answer => "answer",
            Self::References => "references",
            Self::MemoryReview => "memory_review",
            Self::OfficeNotice => "office_notice",
            Self::StartupReport => "startup_report",
            Self::BriefingUpdate => "briefing_update",
            Self::SessionRename => "session_rename",
        }
    }
}

/// Who the list shows as the sender of an entry (contracts section 1). The
/// person and the office have no id and no name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplaySender {
    Agent { id: AgentId, name: String },
    Schedule { id: ScheduleId, name: String },
    Person,
    Office,
}

impl DisplaySender {
    /// The sender of a temp objective is whoever created it, not the temp
    /// that the queue names as its sender.
    fn of(entry: &WaitingDirective) -> Self {
        let name = entry.sender_name.clone();
        match (&entry.origin, entry.sender) {
            (_, Sender::Person) => Self::Person,
            (_, Sender::Office) => Self::Office,
            (Origin::Objective { by }, _) => match *by {
                Actor::User => Self::Person,
                Actor::Office => Self::Office,
                Actor::Agent(id) => Self::Agent { id, name },
                Actor::Schedule(id) => Self::Schedule { id, name },
            },
            (_, Sender::Agent(id)) => Self::Agent { id, name },
            (_, Sender::Schedule(id)) => Self::Schedule { id, name },
        }
    }
}

/// Why an entry waits: the head by the cause of its target, or while it is
/// typed; every other entry behind the ones before it (contracts section 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListedReason {
    BeingTyped,
    Cause(WaitCause),
    Behind { count: usize },
}

/// The task a task directive carries, as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedTask {
    pub id: String,
    pub name: String,
}

/// One line of the waiting list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedEntry {
    pub entry_id: EntryId,
    pub version: u32,
    /// Counted from 1; the entry being typed is place 1.
    pub place: usize,
    pub kind: EntryKind,
    pub report_kind: Option<ReportKind>,
    /// When the office accepted the report that an answer quotes.
    pub quoted_at: Option<Timestamp>,
    pub task: Option<ListedTask>,
    pub sender: DisplaySender,
    /// The wall time the entry was accepted at.
    pub accepted_at: Timestamp,
    /// The raw text: what will be typed, or a report's own words.
    pub text: String,
    pub is_being_typed: bool,
    pub is_editable: bool,
    pub reason: ListedReason,
    /// An answer that waits for the wake of its agent: a wake runs or the
    /// agent is asleep (0055/D6, 0059/D9).
    pub waits_for_wake: bool,
}

/// The waiting entries of one target, in queue order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingList {
    pub entries: Vec<ListedEntry>,
}

impl SendDirectiveHandler {
    /// The waiting list of `target`. The head's reason comes from the same
    /// check that decides its delivery, so the list never disagrees with the
    /// delivery loop (0058/D4).
    ///
    /// # Errors
    /// `Storage` with the cause when the head's wait cause cannot be read.
    pub fn waiting_list(&self, target: AgentId) -> Result<WaitingList, HierarchyApplicationError> {
        let waiting = self.queue.entries(target);
        let head_reason = match waiting.first() {
            Some(head) if !head.typing_begun => Some(self.head_cause(head)?),
            _ => None,
        };
        let target_waits_for_wake = self.entries_wait_for_wake(target, head_reason.as_ref());
        let entries = waiting
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let reason = match (index, &head_reason) {
                    (0, Some(cause)) => ListedReason::Cause(cause.clone()),
                    (0, None) => ListedReason::BeingTyped,
                    _ => ListedReason::Behind { count: index },
                };
                let mut listed = listed(entry, index + 1, reason, target_waits_for_wake);
                listed.is_editable &= !self.has_fixed_text(entry);
                listed
            })
            .collect();
        Ok(WaitingList { entries })
    }

    /// Whether the entries of `target` wait for a wake: one runs or is going
    /// to sleep (the head's cause), or the agent is asleep and none was claimed
    /// yet (0059/D9).
    fn entries_wait_for_wake(&self, target: AgentId, head_cause: Option<&WaitCause>) -> bool {
        matches!(head_cause, Some(WaitCause::BeingWoken(_))) || self.targets.is_asleep(target)
    }

    /// The cause that holds the head, in the task form for a task directive
    /// as `deliver_next` reads it.
    fn head_cause(&self, head: &WaitingDirective) -> Result<WaitCause, HierarchyApplicationError> {
        self.targets
            .wait_cause(head.target, head.origin.task().is_some())
            .map_err(HierarchyApplicationError::Storage)
    }
}

fn listed(
    entry: &WaitingDirective,
    place: usize,
    reason: ListedReason,
    target_waits_for_wake: bool,
) -> ListedEntry {
    // `take_head` and `begin_steps` set the flag, so it alone tells (0058/D3).
    let is_being_typed = entry.typing_begun;
    ListedEntry {
        entry_id: entry.entry_id,
        version: entry.version,
        place,
        kind: EntryKind::of(&entry.origin),
        report_kind: match &entry.origin {
            Origin::Report { kind, .. } => Some(*kind),
            Origin::Answer(answer) => answer.quoted.as_ref().map(|quoted| quoted.kind),
            _ => None,
        },
        quoted_at: entry
            .origin
            .answer()
            .and_then(|answer| answer.quoted.as_ref())
            .map(|quoted| quoted.at),
        task: entry.origin.task().map(|task| ListedTask {
            id: task.task_id.clone(),
            name: task.name.clone(),
        }),
        sender: DisplaySender::of(entry),
        accepted_at: entry.accepted_wall,
        text: entry
            .origin
            .report_words()
            .unwrap_or(&entry.text)
            .to_owned(),
        is_being_typed,
        is_editable: entry.is_editable() && !is_being_typed,
        reason,
        waits_for_wake: target_waits_for_wake
            && (entry.origin.answer().is_some() || entry.origin.is_person_message()),
    }
}
