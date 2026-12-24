// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, PoisonError};

use agent_application::common::interfaces::AgentStore;
use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, ListedReason, QueuedAnswer, QuotedAnswer, SendDirectiveHandler,
    TakeBackMiss,
};
use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_domain::{HierarchyError, ReportKind, validate_directive_text};
use kernel::AgentId;
use notification_application::commands::documents::SeenCopy;
use notification_domain::{AnswerState, ItemReport, NeedsYouItem};

use super::answer_outcomes::AnswerOutcomesBridge;
use super::answer_wake::AnswerWake;
use super::needs_you_bridge::{AnswerTurn, NeedsYouBridge};
use super::{CurrentSessions, SleepingAgents, StatusOrder};
use crate::bootstrap::{ServerLog, StorageAlerts};

/// The reason texts of a refused answer (0055 contracts section 2). The
/// desktop shows them as given.
pub const REASON_BLANK: &str = "the answer is blank";
pub const REASON_TOO_LONG: &str = "the answer has more than 8,192 characters";
pub const REASON_CONTROL_CHARACTER: &str =
    "the answer holds a line break or another control character";
pub const REASON_ITEM_GONE: &str = "the item is gone";
pub const REASON_NOT_ANSWERABLE: &str = "the item is no longer answerable";
pub const REASON_ITEM_CHANGED: &str = "the item changed";
pub const REASON_OTHER_SESSION: &str = "the agent shows another session";
pub const REASON_TYPED_NOT_SENT: &str = "an answer was typed but not sent; open the terminal";
/// The words of a store failure; the store's own message goes to the log and
/// the storage alert only (0063 OD-16).
pub const COULD_NOT_KEEP: &str = "the office could not keep the answer";

/// The statuses in which nothing can type the answer, and none will.
const UNANSWERABLE_STATUSES: [AgentStatus; 4] = [
    AgentStatus::Interrupted,
    AgentStatus::Stopped,
    AgentStatus::Exited,
    AgentStatus::Failed,
];

/// What `needs_you.answer` carries.
pub struct AnswerRequest {
    pub agent_id: AgentId,
    pub text: String,
    /// The report that the field showed, if the item held one.
    pub report_id: Option<String>,
    /// The latest event that the field showed.
    pub event_id: String,
}

/// An answer that the office took, with where it waits and why.
pub struct AcceptedAnswer {
    pub place: usize,
    pub reason: ListedReason,
    pub waits_for_wake: bool,
}

/// An answer that the queue holds, and whether its agent needs a wake first.
struct Accepted {
    queued: QueuedAnswer,
    wakes: bool,
    /// What the person's window got of the document of the answered item.
    seen_document: Option<SeenCopy>,
}

/// Why an answer was not taken: the wire error code follows from the kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerFailure {
    Refused(String),
    Internal(String),
}

impl AnswerFailure {
    fn could_not_keep() -> Self {
        Self::Internal(COULD_NOT_KEEP.to_owned())
    }

    /// The text of the refusal record.
    fn reason(&self) -> &str {
        match self {
            Self::Refused(reason) | Self::Internal(reason) => reason,
        }
    }
}

/// Accepts the person's answer from a Needs you item (0055/D10): checks it in
/// the order of the contract, puts it in the agent's queue, and sets the item
/// to waiting, all under `StatusOrder` and then the needs-you turn lock, so no
/// status, session, or item change and no second Send comes between them.
/// Each answer leaves one record: the accept, or the refusal.
#[derive(Clone)]
pub struct AnswerBridge {
    handler: Arc<SendDirectiveHandler>,
    needs_you: NeedsYouBridge,
    sessions: Arc<CurrentSessions>,
    agents: Arc<dyn AgentStore>,
    status_order: StatusOrder,
    outcomes: AnswerOutcomesBridge,
    wake: AnswerWake,
    sleeping: SleepingAgents,
    alerts: StorageAlerts,
    log: ServerLog,
}

/// The services that an answer joins.
pub struct AnswerServices {
    pub handler: Arc<SendDirectiveHandler>,
    pub needs_you: NeedsYouBridge,
    pub sessions: Arc<CurrentSessions>,
    pub agents: Arc<dyn AgentStore>,
    pub status_order: StatusOrder,
    pub outcomes: AnswerOutcomesBridge,
    pub wake: AnswerWake,
    pub sleeping: SleepingAgents,
    pub alerts: StorageAlerts,
    pub log: ServerLog,
}

impl AnswerBridge {
    #[must_use]
    pub fn new(services: AnswerServices) -> Self {
        Self {
            handler: services.handler,
            needs_you: services.needs_you,
            sessions: services.sessions,
            agents: services.agents,
            status_order: services.status_order,
            outcomes: services.outcomes,
            wake: services.wake,
            sleeping: services.sleeping,
            alerts: services.alerts,
            log: services.log,
        }
    }

    /// Takes the answer or refuses it, and records which.
    ///
    /// # Errors
    /// `Refused` with the reason of the contract, or `Internal` with the
    /// fixed words when a store could not keep the answer.
    pub fn answer(&self, request: &AnswerRequest) -> Result<AcceptedAnswer, AnswerFailure> {
        match self.check_and_queue(request) {
            Ok(Accepted {
                queued,
                wakes,
                seen_document,
            }) => {
                self.outcomes
                    .accepted(&queued.entry, queued.position, seen_document.as_ref());
                let shown = shown_place(&self.handler, request.agent_id, &queued);
                self.start_wake_if_waiting(&queued, wakes);
                Ok(shown)
            }
            Err(failure) => {
                self.record_refusal(request.agent_id, &failure);
                Err(failure)
            }
        }
    }

    fn check_and_queue(&self, request: &AnswerRequest) -> Result<Accepted, AnswerFailure> {
        check_text(&request.text)?;
        let _status = self
            .status_order
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let turn = self.needs_you.begin_answer();
        let session = self.sessions.key_of(request.agent_id);
        let (item, status) = self.checked_item(&turn, request, session.as_deref())?;
        let wakes = self.is_asleep_or_going_to_sleep(request.agent_id, status);
        let answer = answer_entry_of(request, &item, session.unwrap_or_default());
        let quoted = answer
            .quoted
            .as_ref()
            .map(|quoted| (quoted.kind.as_str().to_owned(), quoted.at));
        let queued = self.queue(request, answer)?;
        let entry = queued.entry.entry_id.as_uuid_text();
        let seen_document = item
            .report
            .as_ref()
            .and_then(|report| report.document.as_ref())
            .map(|document| self.needs_you.seen_copy(document));
        let queued = match turn.keep_waiting(item, entry, quoted) {
            Ok(()) => queued,
            Err(error) => self.settle_unsaved_item(&queued, &error.to_string())?,
        };
        Ok(Accepted {
            queued,
            wakes,
            seen_document,
        })
    }

    /// The checks of the contract after the text, in its order. The queue
    /// still refuses a second answer at the push, as the last guard.
    fn checked_item(
        &self,
        turn: &AnswerTurn<'_>,
        request: &AnswerRequest,
        current_session: Option<&str>,
    ) -> Result<(NeedsYouItem, AgentStatus), AnswerFailure> {
        let item = turn
            .item_of(request.agent_id)
            .map_err(|error| self.store_failure(&error.to_string()))?
            .ok_or_else(|| refused(REASON_ITEM_GONE))?;
        let status = self.check_status(request.agent_id)?;
        if !item.answerable() {
            return Err(refused(REASON_NOT_ANSWERABLE));
        }
        if shows_other_state(&item, request) {
            return Err(refused(REASON_ITEM_CHANGED));
        }
        if !is_in_answer_session(&item, current_session) {
            return Err(refused(REASON_OTHER_SESSION));
        }
        self.handler
            .check_no_answer_waits(request.agent_id)
            .map_err(failure_of)?;
        let is_typed_not_sent = item
            .answer
            .as_ref()
            .is_some_and(|answer| answer.state == AnswerState::TypedNotSent);
        if is_typed_not_sent {
            return Err(refused(REASON_TYPED_NOT_SENT));
        }
        Ok((item, status))
    }

    /// A deleted agent has no item, so it is `the item is gone` as well.
    fn check_status(&self, agent_id: AgentId) -> Result<AgentStatus, AnswerFailure> {
        let agent = self
            .agents
            .find(agent_id)
            .map_err(|error| self.store_failure(&error.to_string()))?
            .ok_or_else(|| refused(REASON_ITEM_GONE))?;
        if UNANSWERABLE_STATUSES.contains(&agent.status) {
            return Err(AnswerFailure::Refused(format!(
                "the agent is {}",
                agent.status
            )));
        }
        Ok(agent.status)
    }

    /// An asleep agent, or one that is going to sleep, needs a wake before it
    /// can take the answer (0055/D7). Read under `StatusOrder`, which
    /// `agent.sleep` holds from its check to the switch to asleep.
    fn is_asleep_or_going_to_sleep(&self, agent_id: AgentId, status: AgentStatus) -> bool {
        status == AgentStatus::Asleep || self.sleeping.contains(agent_id)
    }

    /// Starts the wake of an answer that waits for one. The locks of the
    /// accept are released by now, because `agent.wake` takes `StatusOrder`
    /// (0055/D10).
    fn start_wake_if_waiting(&self, queued: &QueuedAnswer, wakes: bool) {
        let entry = &queued.entry;
        if wakes {
            self.wake.start(entry.target, entry.entry_id);
        } else {
            self.needs_you.wake_stages().clear(entry.entry_id);
        }
    }

    fn queue(
        &self,
        request: &AnswerRequest,
        answer: AnswerEntry,
    ) -> Result<QueuedAnswer, AnswerFailure> {
        match self
            .handler
            .queue_answer(request.agent_id, &request.text, answer)
        {
            Ok(queued) => Ok(queued),
            Err(HierarchyApplicationError::Refused(reason)) => Err(AnswerFailure::Refused(reason)),
            // The queue raised the storage alert of the failed push itself.
            Err(error) => {
                self.log.error(&format!("an answer was not kept: {error}"));
                Err(AnswerFailure::could_not_keep())
            }
        }
    }

    /// The item could not keep the answer that the queue holds: it is taken
    /// back, store first, and the Send fails. When it cannot be taken back
    /// (the delivery typed it already, or its row would not go), it is typed
    /// anyway, so the Send is not refused (0055/D10).
    fn settle_unsaved_item(
        &self,
        queued: &QueuedAnswer,
        cause: &str,
    ) -> Result<QueuedAnswer, AnswerFailure> {
        let entry = &queued.entry;
        let item_alert = format!("the item of an answer was not kept: {cause}");
        match self.handler.take_back_answer(entry.target, entry.entry_id) {
            Ok(()) => {
                self.alerts.report_disk_failure(&item_alert);
                Err(AnswerFailure::could_not_keep())
            }
            Err(TakeBackMiss::NotWaiting) => {
                self.alerts.report_disk_failure(&item_alert);
                Ok(queued.clone())
            }
            // The queue raised the alert of the row that would not go.
            Err(TakeBackMiss::RowKept) => {
                self.log.error(&item_alert);
                Ok(queued.clone())
            }
        }
    }

    fn store_failure(&self, cause: &str) -> AnswerFailure {
        self.log
            .error(&format!("an answer could not be checked: {cause}"));
        AnswerFailure::could_not_keep()
    }

    /// A refusal of an agent that exists is recorded in its action record; a
    /// deleted agent has none.
    fn record_refusal(&self, agent_id: AgentId, failure: &AnswerFailure) {
        let agent_exists = matches!(self.agents.find(agent_id), Ok(Some(_)));
        if agent_exists {
            self.outcomes.refused(agent_id, failure.reason());
        }
    }
}

/// The place and reason of a queued person message as the waiting list shows
/// them; one that is typed already has no more to wait for.
pub(super) fn shown_place(
    handler: &SendDirectiveHandler,
    agent_id: AgentId,
    queued: &QueuedAnswer,
) -> AcceptedAnswer {
    let listed = handler.waiting_list(agent_id).ok().and_then(|list| {
        list.entries
            .into_iter()
            .find(|listed| listed.entry_id == queued.entry.entry_id)
    });
    match listed {
        Some(listed) => AcceptedAnswer {
            place: listed.place,
            reason: listed.reason,
            waits_for_wake: listed.waits_for_wake,
        },
        None => AcceptedAnswer {
            place: queued.position,
            reason: ListedReason::BeingTyped,
            waits_for_wake: false,
        },
    }
}

fn failure_of(error: HierarchyApplicationError) -> AnswerFailure {
    match error {
        HierarchyApplicationError::Refused(reason) => AnswerFailure::Refused(reason),
        _ => AnswerFailure::could_not_keep(),
    }
}

/// The current session is the one that the item's answers belong to; none
/// known never matches.
pub(super) fn is_in_answer_session(item: &NeedsYouItem, current_session: Option<&str>) -> bool {
    current_session.is_some() && current_session == item.answer_session()
}

fn answer_entry_of(request: &AnswerRequest, item: &NeedsYouItem, session: String) -> AnswerEntry {
    AnswerEntry {
        quoted: item.report.as_ref().and_then(quoted_of),
        session,
        item_state: AnswerItemState {
            report_id: item.report.as_ref().map(|report| report.id.clone()),
            event_id: request.event_id.clone(),
        },
    }
}

fn refused(reason: &str) -> AnswerFailure {
    AnswerFailure::Refused(reason.to_owned())
}

/// The text rules, in the order of the contract: blank, too long, control
/// character.
fn check_text(text: &str) -> Result<(), AnswerFailure> {
    match validate_directive_text(text) {
        Ok(()) => Ok(()),
        Err(HierarchyError::Empty { .. }) => Err(refused(REASON_BLANK)),
        Err(HierarchyError::TooLong { .. }) => Err(refused(REASON_TOO_LONG)),
        Err(_) => Err(refused(REASON_CONTROL_CHARACTER)),
    }
}

/// The field showed another report or another latest event than the item
/// holds now.
fn shows_other_state(item: &NeedsYouItem, request: &AnswerRequest) -> bool {
    let held_report = item.report.as_ref().map(|report| report.id.as_str());
    held_report != request.report_id.as_deref() || item.latest_id != request.event_id
}

/// The report that the answer replies to; a kind the office does not know
/// quotes nothing.
fn quoted_of(report: &ItemReport) -> Option<QuotedAnswer> {
    let kind = ReportKind::from_wire(&report.kind).ok()?;
    Some(QuotedAnswer {
        report_id: report.id.clone(),
        kind,
        at: report.at,
        quote: report.text.clone(),
    })
}
