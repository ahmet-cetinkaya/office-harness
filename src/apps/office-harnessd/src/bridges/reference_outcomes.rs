// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::AgentAction;
use audit_application::queries::list_actions::ListActionsHandler;
use audit_domain::ActionKind;
use hierarchy_application::commands::send_directive::WaitingDirective;
use hierarchy_application::common::ports::ReferenceOutcomes;
use kernel::{Actor, AgentId};
use serde_json::{Map, Value};
use wire::Event;

use super::directive_bridges::{DirectiveJournalBridge, capped_at, escape_control_characters};
use crate::server::EventHub;

/// The event that tells every window how a references message ended; the
/// entry id is the one that the send answered with (0091/D13).
pub const SETTLED_EVENT: &str = "agent.references.settled";

const ACCEPTED: &str = "accepted";
const REFUSED: &str = "refused";
const SUBMITTED: &str = "submitted";
const NOT_SUBMITTED: &str = "not_submitted";
const WITHDRAWN: &str = "withdrawn";
const CUT_OFF: &str = "cut_off";
const CUT_OFF_REASON: &str = "cut off, it may have reached the agent";
/// The words that end a message, so a record with one of them settled it.
const SETTLING_WORDS: [&str; 4] = [SUBMITTED, NOT_SUBMITTED, WITHDRAWN, CUT_OFF];

/// The most characters of a reason in a record or an event; a reason may
/// carry an outside error message.
const REASON_MAX_CHARS: usize = 256;

/// Writes the action record of every event of a references message and
/// publishes how it ended (0091/FR-008): the person is the actor and the
/// target's record holds each event. The record comes first, so a crash
/// between the two leaves the record. It takes the database and the event hub
/// only, and no caller holds the queue lock (0091/D12). The message text goes
/// to no record: the paths and notes of a tray are the person's own words,
/// kept in the queue until typed.
#[derive(Clone)]
pub struct ReferenceOutcomesBridge {
    journal: DirectiveJournalBridge,
    events: EventHub,
    actions: ListActionsHandler,
}

impl ReferenceOutcomesBridge {
    #[must_use]
    pub fn new(
        journal: DirectiveJournalBridge,
        events: EventHub,
        actions: ListActionsHandler,
    ) -> Self {
        Self {
            journal,
            events,
            actions,
        }
    }

    /// Records a message that the queue took.
    pub fn accepted(&self, entry: &WaitingDirective) {
        self.record(entry.target, ACCEPTED, Some(entry), None);
    }

    /// Records a send that was refused before it became an entry.
    pub fn refused(&self, target: AgentId, reason: &str) {
        self.record(target, REFUSED, None, Some(&bounded_reason(reason)));
    }

    /// Whether the action record shows an outcome of `entry` already. A
    /// restart step asks it before it reports a cut-off: the stop may have
    /// come between the outcome and the removal of the kept row. A record
    /// that cannot be read says no, so the outcome is not lost.
    #[must_use]
    pub fn is_settled(&self, entry: &WaitingDirective) -> bool {
        let Ok(entries) = self.actions.handle(entry.target) else {
            return false;
        };
        let id = entry.entry_id.as_uuid_text();
        entries
            .iter()
            .filter(|logged| logged.record.action == ActionKind::References)
            .filter_map(|logged| logged.record.detail.as_deref())
            .filter_map(|detail| detail.split_once(' '))
            .any(|(word, rest)| SETTLING_WORDS.contains(&word) && rest.starts_with(&id))
    }

    fn settle(&self, entry: &WaitingDirective, outcome: &str, reason: Option<&str>) {
        let reason = reason.map(bounded_reason);
        self.record(entry.target, outcome, Some(entry), reason.as_deref());
        self.events
            .publish(&settled_event(entry, outcome, reason.as_deref()));
    }

    /// The detail is the word, the entry id when there is one, and the
    /// reason when there is one.
    fn record(
        &self,
        target: AgentId,
        word: &str,
        entry: Option<&WaitingDirective>,
        reason: Option<&str>,
    ) {
        let mut detail = word.to_owned();
        if let Some(entry) = entry {
            detail.push(' ');
            detail.push_str(&entry.entry_id.as_uuid_text());
        }
        if let Some(reason) = reason {
            detail.push_str(": ");
            detail.push_str(reason);
        }
        self.journal.record_as(
            Actor::User,
            None,
            target,
            AgentAction::References,
            None,
            Some(&detail),
        );
    }
}

impl ReferenceOutcomes for ReferenceOutcomesBridge {
    fn submitted(&self, entry: &WaitingDirective) {
        self.settle(entry, SUBMITTED, None);
    }

    fn unsubmitted(&self, entry: &WaitingDirective, reason: &str) {
        self.settle(entry, NOT_SUBMITTED, Some(reason));
    }

    fn withdrawn(&self, entry: &WaitingDirective, reason: &str) {
        self.settle(entry, WITHDRAWN, Some(reason));
    }

    fn cut_off(&self, entry: &WaitingDirective) {
        self.settle(entry, CUT_OFF, Some(CUT_OFF_REASON));
    }
}

fn bounded_reason(reason: &str) -> String {
    capped_at(&escape_control_characters(reason), REASON_MAX_CHARS)
}

fn settled_event(entry: &WaitingDirective, outcome: &str, reason: Option<&str>) -> Event {
    let mut fields = Map::new();
    fields.insert(
        "agent_id".to_owned(),
        Value::String(entry.target.to_string()),
    );
    fields.insert(
        "entry_id".to_owned(),
        Value::String(entry.entry_id.as_uuid_text()),
    );
    fields.insert("outcome".to_owned(), Value::String(outcome.to_owned()));
    fields.insert(
        "reason".to_owned(),
        reason.map_or(Value::Null, |reason| Value::String(reason.to_owned())),
    );
    Event::new(SETTLED_EVENT, fields)
}
