// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::{AgentAction, AnswerEvent};
use hierarchy_application::commands::send_directive::WaitingDirective;
use hierarchy_application::common::ports::AnswerOutcomes;
use hierarchy_domain::services::answer_heading::{
    LocalDate, LocalMoment, QuotedReport, answer_line, time_of,
};
use hierarchy_domain::visible_text;
use hierarchy_domain::{DIRECTIVE_MAX_CHARS, EntryId};
use jiff::tz::TimeZone;
use kernel::{Actor, AgentId, Timestamp};
use notification_application::commands::needs_you::AnswerOutcome;
use notification_application::commands::read_agent_notifications::ReadAgentNotificationsHandler;

use super::directive_bridges::{DirectiveJournalBridge, capped_at, escape_control_characters};
use super::needs_you_bridge::NeedsYouBridge;

/// The most characters that one character of the answer text takes in its
/// visible form: a bidirectional format character shows as `\uXXXX`.
const VISIBLE_FORM_MAX_FACTOR: usize = 6;

/// The words around the text in the detail of an answer: the fixed words,
/// the reason, the quoted kind and time, and the place. The longest of them
/// stays below it, which a test checks.
pub(super) const ANSWER_FRAME_MAX_CHARS: usize = 512;

/// The most characters of a reason in a detail; a reason may carry an
/// outside error message, and the cut of a long one must never reach the
/// text after it (0055/D10).
const REASON_MAX_CHARS: usize = 256;

/// An answer record keeps the text whole in its visible form, so its bound
/// is that form's longest length plus the frame, not the cut of the
/// directive journal (0055/D10).
const ANSWER_DETAIL_MAX_CHARS: usize =
    VISIBLE_FORM_MAX_FACTOR * DIRECTIVE_MAX_CHARS + ANSWER_FRAME_MAX_CHARS;

/// Writes the action record of every event of an answer from Needs you
/// (0055/FR-007): the person is the actor, the target's record holds it, and
/// the detail says which event. It owns a failed record write, as the
/// journal does. Each outcome then shows on the agent's item (0055/D9): the
/// record comes first, so a crash between the two leaves a record and an
/// item that the start reconciles (0055/D6). It takes the needs-you turn lock
/// and the database; the republish then also reads the waiting list (queue
/// lock) and the leaf locks (sessions, wait cause). Never `StatusOrder` or
/// `TaskOrder`, and no caller holds the queue lock (0055/D10).
#[derive(Clone)]
pub struct AnswerOutcomesBridge {
    journal: DirectiveJournalBridge,
    needs_you: NeedsYouBridge,
    read_agent: ReadAgentNotificationsHandler,
}

impl AnswerOutcomesBridge {
    #[must_use]
    pub fn new(
        journal: DirectiveJournalBridge,
        needs_you: NeedsYouBridge,
        read_agent: ReadAgentNotificationsHandler,
    ) -> Self {
        Self {
            journal,
            needs_you,
            read_agent,
        }
    }

    /// Records the accept of `entry` at `position`, counted from 1.
    pub fn accepted(&self, entry: &WaitingDirective, position: usize) {
        let zone = TimeZone::system();
        let today = local_date_of(jiff::Timestamp::now().as_millisecond(), &zone);
        let detail = accepted_detail(entry, position, today, &zone);
        self.record(entry.target, AnswerEvent::Accepted, &detail);
    }

    /// Records an answer that was refused before it became an entry.
    pub fn refused(&self, target: AgentId, reason: &str) {
        let reason = bounded_reason(reason);
        self.record(
            target,
            AnswerEvent::Refused,
            &format!("answer refused: {reason}"),
        );
    }

    /// Records an answer that the start could not find any more, and shows
    /// it on the item that still names it.
    pub fn lost(&self, target: AgentId, entry: &str) {
        self.record(target, AnswerEvent::Lost, "answer lost at the start");
        self.needs_you
            .settle_answer(target, entry, AnswerOutcome::Lost);
    }

    fn settle(&self, target: AgentId, entry_id: EntryId, outcome: AnswerOutcome) {
        self.needs_you
            .settle_answer(target, &entry_id.as_uuid_text(), outcome);
    }

    /// Marks read what the agent said before the answer was accepted, whether
    /// or not its item is still there (0055/FR-005).
    fn mark_read_before_accept(&self, entry: &WaitingDirective) {
        if let Err(error) = self
            .read_agent
            .handle(entry.target, Some(entry.accepted_wall))
        {
            self.needs_you.report(
                "the notifications of an answered agent were not marked read",
                &error,
            );
        }
    }

    fn record(&self, target: AgentId, event: AnswerEvent, detail: &str) {
        let detail = capped_at(&escape_control_characters(detail), ANSWER_DETAIL_MAX_CHARS);
        self.journal.record_as(
            Actor::User,
            None,
            target,
            AgentAction::Answer(event),
            None,
            Some(&detail),
        );
    }
}

impl AnswerOutcomes for AnswerOutcomesBridge {
    fn submitted(&self, entry: &WaitingDirective) {
        self.record(entry.target, AnswerEvent::Submitted, "answer submitted");
        self.mark_read_before_accept(entry);
        self.settle(entry.target, entry.entry_id, AnswerOutcome::Submitted);
    }

    fn unsubmitted(&self, entry: &WaitingDirective, reason: &str) {
        let reason = bounded_reason(reason);
        self.record(
            entry.target,
            AnswerEvent::Unsubmitted,
            &format!("answer typed but not sent: {reason}"),
        );
        self.settle(
            entry.target,
            entry.entry_id,
            AnswerOutcome::Unsubmitted { reason },
        );
    }

    fn withdrawn(&self, entry: &WaitingDirective, reason: &str) {
        let reason = bounded_reason(reason);
        let text = visible_text(&entry.text);
        self.record(
            entry.target,
            AnswerEvent::Withdrawn,
            &format!("answer withdrawn: {reason}: {text}"),
        );
        let outcome = AnswerOutcome::Withdrawn {
            reason,
            text: entry.text.clone(),
        };
        self.settle(entry.target, entry.entry_id, outcome);
    }

    fn cut_off(&self, entry: &WaitingDirective) {
        let text = visible_text(&entry.text);
        self.record(
            entry.target,
            AnswerEvent::CutOff,
            &format!("answer cut off, it may have reached the agent: {text}"),
        );
        let outcome = AnswerOutcome::CutOff {
            text: entry.text.clone(),
        };
        self.settle(entry.target, entry.entry_id, outcome);
    }
}

fn bounded_reason(reason: &str) -> String {
    capped_at(&escape_control_characters(reason), REASON_MAX_CHARS)
}

/// The detail of an accepted answer (contracts section 4).
fn accepted_detail(
    entry: &WaitingDirective,
    position: usize,
    today: LocalDate,
    zone: &TimeZone,
) -> String {
    let text = visible_text(&entry.text);
    let quoted = entry
        .origin
        .answer()
        .and_then(|answer| answer.quoted.as_ref())
        .map_or_else(String::new, |quoted| {
            let time = time_of(local_moment(quoted.at, zone), today);
            format!(", to the {} report of {time}", quoted.kind)
        });
    format!("answer accepted at place {position}{quoted}: {text}")
}

/// The one line that the office types for an answer, in the server's local
/// time (0055/FR-004). An entry that is no answer types its text as it is.
pub(super) fn typed_line_of(entry: &WaitingDirective, now_millis: i64, zone: &TimeZone) -> String {
    let Some(answer) = entry.origin.answer() else {
        return entry.text.clone();
    };
    let quoted = answer.quoted.as_ref().map(|quoted| QuotedReport {
        kind: quoted.kind,
        text: &quoted.quote,
        accepted_at: local_moment(quoted.at, zone),
    });
    answer_line(quoted, &entry.text, local_date_of(now_millis, zone))
}

/// The moment in the server's local time, as the heading of an answer
/// shows it.
fn local_moment(at: Timestamp, zone: &TimeZone) -> LocalMoment {
    let instant = jiff::Timestamp::from_millisecond(at.as_unix_millis())
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    let zoned = instant.to_zoned(zone.clone());
    LocalMoment {
        date: local_date(&zoned),
        hour: u8::try_from(zoned.hour()).unwrap_or_default(),
        minute: u8::try_from(zoned.minute()).unwrap_or_default(),
    }
}

/// The day of `at` in the server's local time.
fn local_date_of(at_millis: i64, zone: &TimeZone) -> LocalDate {
    local_moment(Timestamp::from_unix_millis(at_millis), zone).date
}

fn local_date(zoned: &jiff::Zoned) -> LocalDate {
    LocalDate {
        year: i32::from(zoned.year()),
        month: u8::try_from(zoned.month()).unwrap_or_default(),
        day: u8::try_from(zoned.day()).unwrap_or_default(),
    }
}

#[cfg(test)]
#[path = "answer_outcomes.tests.rs"]
mod tests;
