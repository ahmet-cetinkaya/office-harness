// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};
use uuid::Uuid;

use super::item_answer::{
    AfterSubmit, AnswerState, ItemAnswer, REASON_CUT_OFF, REASON_LOST_AT_START,
};
use super::item_document::ItemDocument;
use crate::value_objects::{AttentionEvent, AttentionKind, NotificationId};

const FAILED_GROUP: u8 = 0;
const WAITING_GROUP: u8 = 1;
const EXITED_GROUP: u8 = 2;
/// The wire name of the report kind that asks the person something.
const QUESTION_REPORT: &str = "question";

/// One agent that waits for the user. There is one item per agent: a second
/// event changes `latest` and leaves the wait time alone (0008 D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedsYouItem {
    pub agent_id: AgentId,
    /// When the agent began to wait; the longest wait comes first.
    pub first_event_at: Timestamp,
    pub latest: AttentionEvent,
    /// The notification that created the item, if one was created. A read of
    /// it clears the item.
    pub origin: Option<NotificationId>,
    /// The agent's latest report for the person, kept through later events
    /// until the item leaves (0015/FR-008).
    pub report: Option<ItemReport>,
    /// The item has recorded only waits for input and permission asks: no
    /// bell, end, hold, or report. Nothing sets it back to true (0022 D6,
    /// 0112).
    pub waits_only: bool,
    /// UUID v4 of the latest event; a new one at each recorded event, so an
    /// item that left and came back never repeats a shown state.
    pub latest_id: String,
    /// The session key when the latest event happened, if one was known.
    pub latest_session: Option<String>,
    /// The last answer given from this item.
    pub answer: Option<ItemAnswer>,
}

/// A report for the person as its item shows it: the kind's wire name and
/// the text in visible form, as the office accepted them (0015/FR-003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemReport {
    /// UUID v4; a new one for each report the office accepts.
    pub id: String,
    pub kind: String,
    pub text: String,
    pub at: Timestamp,
    /// The session key when the office accepted the report, if one was known.
    pub session: Option<String>,
    /// The short answers that the agent offers, in its order (0107).
    pub choices: Vec<String>,
    /// The document that the report named, if it named one (0107).
    pub document: Option<ItemDocument>,
}

impl ItemReport {
    /// A report that the office just accepted, with a new id and no session.
    #[must_use]
    pub fn new(kind: String, text: String, at: Timestamp) -> Self {
        Self {
            id: new_id(),
            kind,
            text,
            at,
            session: None,
            choices: Vec::new(),
            document: None,
        }
    }
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

impl NeedsYouItem {
    /// Records the session key of the latest event, and of the held report
    /// when the latest event is that report.
    #[must_use]
    pub fn in_session(mut self, session: Option<String>) -> Self {
        if self.latest.kind == AttentionKind::Report
            && let Some(report) = self.report.as_mut()
        {
            report.session.clone_from(&session);
        }
        self.latest_session = session;
        self
    }

    /// A waiting item (0022 Terms, changed by 0112): every ask that it
    /// recorded has ended, and the agent only waits. An idle sleep may pass
    /// over it.
    #[must_use]
    pub fn is_waiting_item(&self) -> bool {
        self.waits_only && self.latest.kind == AttentionKind::WaitingForInput
    }

    /// Whether the person may answer from this item: a report, or a wait for
    /// input with any detail (0055 D4). Every other kind says no.
    #[must_use]
    pub const fn answerable(&self) -> bool {
        match self.latest.kind {
            AttentionKind::Report | AttentionKind::WaitingForInput => true,
            AttentionKind::Failed
            | AttentionKind::Bell
            | AttentionKind::AutoHold
            | AttentionKind::ResumeHold
            | AttentionKind::LeftoverKept
            | AttentionKind::Exited
            | AttentionKind::PermissionAsked => false,
        }
    }

    /// The item holds a question that the agent asked the person in a report.
    /// A look at the agent does not answer it, so an open leaves the item
    /// (0008/FR-004).
    #[must_use]
    pub fn holds_question(&self) -> bool {
        self.report
            .as_ref()
            .is_some_and(|report| report.kind == QUESTION_REPORT)
    }

    /// The office typed the answer from this item without Enter.
    #[must_use]
    pub fn has_unsent_answer(&self) -> bool {
        self.answer
            .as_ref()
            .is_some_and(|answer| answer.state == AnswerState::TypedNotSent)
    }

    /// The session an answer belongs to: the report's when the item holds a
    /// report, else the latest event's.
    #[must_use]
    pub fn answer_session(&self) -> Option<&str> {
        match &self.report {
            Some(report) => report.session.as_deref(),
            None => self.latest_session.as_deref(),
        }
    }

    /// The item shows an answer that waits or was not delivered: only a
    /// terminal open, a stop, a deletion, and a dismiss clear it (0055 D9).
    #[must_use]
    pub fn keeps_answer(&self) -> bool {
        self.answer.as_ref().is_some_and(|answer| {
            matches!(answer.state, AnswerState::Waits | AnswerState::NotDelivered)
        })
    }

    /// An answer from this item waits in the queue. It replaces the item's
    /// last answer, so from now on only outcomes of `entry` change the item.
    pub fn answer_accepted(
        &mut self,
        entry: String,
        report_id: Option<String>,
        quoted_kind: Option<String>,
        quoted_at: Option<Timestamp>,
    ) {
        self.answer = Some(ItemAnswer {
            entry,
            state: AnswerState::Waits,
            reason: None,
            text: None,
            report_id,
            quoted_kind,
            quoted_at,
        });
    }

    /// The answer was taken for typing again and not sent.
    pub fn answer_unsubmitted(&mut self, entry: &str, reason: String) -> bool {
        self.change_answer(entry, |answer| {
            answer.state = AnswerState::TypedNotSent;
            answer.reason = Some(reason);
        })
    }

    /// The person or the office took the answer back before it was sent.
    pub fn answer_withdrawn(&mut self, entry: &str, reason: String, text: String) -> bool {
        self.change_answer(entry, |answer| {
            answer.state = AnswerState::NotDelivered;
            answer.reason = Some(reason);
            answer.text = Some(text);
        })
    }

    /// The answer was cut off while it was sent.
    pub fn answer_cut_off(&mut self, entry: &str, text: String) -> bool {
        self.answer_withdrawn(entry, REASON_CUT_OFF.to_owned(), text)
    }

    /// The answer was not kept through a start, so its text is gone.
    pub fn answer_lost(&mut self, entry: &str) -> bool {
        self.change_answer(entry, |answer| {
            answer.state = AnswerState::NotDelivered;
            answer.reason = Some(REASON_LOST_AT_START.to_owned());
            answer.text = None;
        })
    }

    /// The answer reached the agent. The item goes unless a report came after
    /// the answer was sent.
    pub fn answer_submitted(&mut self, entry: &str) -> AfterSubmit {
        let held_report_id = self.report.as_ref().map(|report| report.id.as_str());
        let Some(answer) = self.answer.as_mut().filter(|answer| answer.entry == entry) else {
            return AfterSubmit::Unchanged;
        };
        if held_report_id == answer.report_id.as_deref() {
            return AfterSubmit::Removed;
        }
        answer.state = AnswerState::Settled;
        AfterSubmit::Kept
    }

    fn change_answer(&mut self, entry: &str, change: impl FnOnce(&mut ItemAnswer)) -> bool {
        match self.answer.as_mut().filter(|answer| answer.entry == entry) {
            Some(answer) => {
                change(answer);
                true
            }
            None => false,
        }
    }

    const fn group_rank(&self) -> u8 {
        match self.latest.kind {
            AttentionKind::Failed => FAILED_GROUP,
            AttentionKind::WaitingForInput
            | AttentionKind::Bell
            | AttentionKind::AutoHold
            | AttentionKind::ResumeHold
            | AttentionKind::LeftoverKept
            | AttentionKind::Report
            | AttentionKind::PermissionAsked => WAITING_GROUP,
            AttentionKind::Exited => EXITED_GROUP,
        }
    }
}

/// The queue order: failed agents, then agents that wait, ring, or were held,
/// then exited agents. Inside a group the longest wait comes first, then the
/// agent name.
#[must_use]
pub fn order(
    mut items: Vec<NeedsYouItem>,
    agent_name: impl Fn(AgentId) -> String,
) -> Vec<NeedsYouItem> {
    items.sort_by_cached_key(|item| {
        (
            item.group_rank(),
            item.first_event_at,
            agent_name(item.agent_id),
        )
    });
    items
}

/// The item after an event: a new one when the agent has none, else the old
/// one with the new latest event. The old wait time, origin, and report
/// stay.
#[must_use]
pub fn record_event(
    existing: Option<NeedsYouItem>,
    agent_id: AgentId,
    event: AttentionEvent,
    origin: Option<NotificationId>,
) -> NeedsYouItem {
    let waits_or_asks = matches!(
        event.kind,
        AttentionKind::WaitingForInput | AttentionKind::PermissionAsked
    );
    match existing {
        Some(item) => NeedsYouItem {
            waits_only: item.waits_only && waits_or_asks,
            latest: event,
            latest_id: new_id(),
            latest_session: None,
            ..item
        },
        None => NeedsYouItem {
            agent_id,
            first_event_at: event.at,
            latest: event,
            origin,
            report: None,
            waits_only: waits_or_asks,
            latest_id: new_id(),
            latest_session: None,
            answer: None,
        },
    }
}

/// The item after a report for the person: the report is its latest event
/// and replaces any earlier report; the wait time and origin stay as
/// `record_event` keeps them (0015/FR-008).
#[must_use]
pub fn record_report(
    existing: Option<NeedsYouItem>,
    agent_id: AgentId,
    report: ItemReport,
    origin: Option<NotificationId>,
) -> NeedsYouItem {
    let event = AttentionEvent {
        kind: AttentionKind::Report,
        detail: Some(report.kind.clone()),
        at: report.at,
    };
    NeedsYouItem {
        report: Some(report),
        waits_only: false,
        ..record_event(existing, agent_id, event, origin)
    }
}
