// SPDX-License-Identifier: AGPL-3.0-or-later

//! The references entry in the queue (0091/D12): where it sits, when it is
//! typed, what a hold and a full queue do to it, and the one outcome of every
//! way it ends.

use hierarchy_domain::{DIRECTIVE_MAX_CHARS, HoldScope};

use super::hold_guard::guarded;
use super::wake_accept::sleeping_harness;
use super::*;
use crate::common::ports::PersonMessageOutcomes;

const REFERENCES_TEXT: &str = "Look at src/lib.rs:3-9 (the loop)";
const NOT_SHOWN: &str = "the text did not show at the input line";
const WITHDRAWN_BY_PERSON_REASON: &str = "withdrawn by the person";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    Submitted,
    Unsubmitted(String),
    Withdrawn(String),
    CutOff,
}

/// Keeps every outcome of a references message in call order.
#[derive(Default)]
struct ReferenceLog {
    outcomes: Mutex<Vec<Outcome>>,
}

impl ReferenceLog {
    fn outcomes(&self) -> Vec<Outcome> {
        locked(&self.outcomes).clone()
    }
}

impl PersonMessageOutcomes for ReferenceLog {
    fn submitted(&self, _entry: &WaitingDirective) {
        locked(&self.outcomes).push(Outcome::Submitted);
    }

    fn unsubmitted(&self, _entry: &WaitingDirective, reason: &str) {
        locked(&self.outcomes).push(Outcome::Unsubmitted(reason.to_owned()));
    }

    fn withdrawn(&self, _entry: &WaitingDirective, reason: &str) {
        locked(&self.outcomes).push(Outcome::Withdrawn(reason.to_owned()));
    }

    fn cut_off(&self, _entry: &WaitingDirective) {
        locked(&self.outcomes).push(Outcome::CutOff);
    }
}

fn with_log(mut harness: Harness) -> (Harness, Arc<ReferenceLog>) {
    let log = Arc::new(ReferenceLog::default());
    harness.handler = harness.handler.with_person_message_outcomes(log.clone());
    (harness, log)
}

fn references_to(harness: &Harness, target: AgentId) -> QueuedAnswer {
    harness
        .handler
        .queue_references(target, REFERENCES_TEXT)
        .expect("accepted")
}

fn deliver(harness: &Harness) {
    harness.clock.advance(SETTLE_AFTER_TYPING);
    harness.handler.deliver_waiting();
}

fn assert_no_directive_record(harness: &Harness) {
    let attempts = harness.journal.attempts();
    assert!(attempts.is_empty(), "{:?}", attempts.len());
    let kept = harness.journal.kept();
    assert!(kept.is_empty(), "{kept:?}");
    let received = harness.receipt.received();
    assert!(received.is_empty(), "{:?}", received.len());
}

#[test]
fn a_references_message_goes_to_the_end_of_the_queue_with_the_person_as_sender() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");

    let queued = references_to(&harness, family.member);

    assert_eq!(queued.position, 2);
    assert_eq!(queued.entry.sender, Sender::Person);
    assert_eq!(queued.entry.origin, Origin::References);
    assert_eq!(queued.entry.text, REFERENCES_TEXT);
    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(entries[1], queued.entry);
}

#[test]
fn a_references_message_is_typed_only_when_the_agent_is_ready_and_reported_submitted() {
    let family = family();
    let (harness, log) = with_log(named_harness(&family));
    let target = family.member;
    harness.set_readiness(Readiness::Busy);
    references_to(&harness, target);

    deliver(&harness);
    assert!(harness.writer.lines().is_empty());
    let outcomes = log.outcomes();
    assert!(outcomes.is_empty(), "{outcomes:?}");

    harness.set_readiness(Readiness::Ready);
    deliver(&harness);

    assert_eq!(harness.texts_written(), [REFERENCES_TEXT]);
    assert_eq!(log.outcomes(), [Outcome::Submitted]);
    assert_no_directive_record(&harness);
    assert_eq!(harness.handler.waiting_count(target), 0);
}

#[test]
fn a_references_message_whose_text_does_not_show_is_reported_unsubmitted_with_the_reason() {
    let family = family();
    let (harness, log) = with_log(named_harness(&family));
    *locked(&harness.writer.delivery) = Delivery::Unsubmitted;
    references_to(&harness, family.member);

    deliver(&harness);

    assert_eq!(log.outcomes(), [Outcome::Unsubmitted(NOT_SHOWN.to_owned())]);
    assert_no_directive_record(&harness);
}

#[test]
fn a_references_message_whose_text_cannot_be_written_is_withdrawn_with_the_failure() {
    let family = family();
    let (harness, log) = with_log(named_harness(&family));
    *locked(&harness.writer.failing) = Some(family.member);
    references_to(&harness, family.member);

    deliver(&harness);

    assert_eq!(
        log.outcomes(),
        [Outcome::Withdrawn(
            "the text could not be typed: the session pipe is closed".to_owned()
        )]
    );
    assert_no_directive_record(&harness);
}

#[test]
fn a_references_message_is_not_editable_and_the_list_shows_its_kind() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    let queued = references_to(&harness, family.member);

    let refused =
        harness
            .handler
            .edit_by_person(family.member, queued.entry.entry_id, 1, "other text");

    assert_eq!(refused, Err(EntryRefusal::NotEditable));
    let list = harness.handler.waiting_list(family.member).expect("list");
    let shown = &list.entries[0];
    assert_eq!(shown.kind, EntryKind::References);
    assert_eq!(shown.kind.word(), "references");
    assert_eq!(shown.sender, DisplaySender::Person);
    assert_eq!(shown.text, REFERENCES_TEXT);
    assert!(!shown.is_editable);
}

#[test]
fn a_withdraw_reports_withdrawn_once_and_writes_no_directive_record() {
    let family = family();
    let (harness, log) = with_log(named_harness(&family));
    harness.set_readiness(Readiness::Busy);
    let queued = references_to(&harness, family.member);

    harness
        .handler
        .withdraw_by_person(family.member, queued.entry.entry_id, 1)
        .expect("withdrawn");

    assert_eq!(
        log.outcomes(),
        [Outcome::Withdrawn(WITHDRAWN_BY_PERSON_REASON.to_owned())]
    );
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
    assert_no_directive_record(&harness);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_hold_on_the_office_or_the_agent_does_not_stop_a_references_message() {
    let family = family();
    let guarded = guarded(&family, ToggledTargets::all_running());
    let harness = &guarded.harness;
    guarded.service.set_hold(HoldScope::Office).expect("hold");
    guarded
        .service
        .set_hold(HoldScope::Agent(family.member))
        .expect("hold");
    harness.set_readiness(Readiness::Busy);

    let queued = references_to(harness, family.member);

    assert!(matches!(
        harness.handler.recheck(&queued.entry),
        Recheck::Allowed
    ));
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert_eq!(harness.texts_written(), [REFERENCES_TEXT]);
}

#[test]
fn a_references_message_asks_the_wake_of_an_asleep_agent() {
    let family = family();
    let (harness, _wakes) = sleeping_harness(&family);
    harness.set_readiness(Readiness::Busy);

    let queued = references_to(&harness, family.member);

    assert!(queued.entry.wants_wake());
    assert!(queued.entry.is_person_entry());
    let wake_entries =
        harness
            .handler
            .queue
            .with_wake_entries(family.member, &[], <[WaitingDirective]>::to_vec);
    assert_eq!(wake_entries, [queued.entry]);
    let list = harness.handler.waiting_list(family.member).expect("list");
    assert_eq!(list.entries.len(), 1);
}

#[test]
fn the_21st_entry_is_refused_and_a_references_message_counts_in_the_limit() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT - 1 {
        send(&harness, &family, &format!("task {number}"));
    }
    references_to(&harness, family.member);

    let refused = harness
        .handler
        .queue_references(family.member, REFERENCES_TEXT);

    let reason = format!("the queue of Member is full: {QUEUE_LIMIT} directives wait");
    assert_eq!(
        refused.err(),
        Some(HierarchyApplicationError::Refused(reason))
    );
    assert_eq!(harness.handler.waiting_count(family.member), QUEUE_LIMIT);
}

#[test]
fn a_cut_off_references_message_goes_to_the_outcome_port_only() {
    let family = family();
    let (harness, log) = with_log(named_harness(&family));
    harness.set_readiness(Readiness::Busy);
    let queued = references_to(&harness, family.member);

    harness.handler.cut_off_at_start(&queued.entry);

    assert_eq!(log.outcomes(), [Outcome::CutOff]);
    assert_no_directive_record(&harness);
}

#[test]
fn a_references_text_that_breaks_the_directive_rules_is_refused_before_it_waits() {
    let family = family();
    let harness = ready_harness(&family);
    let too_long = "a".repeat(DIRECTIVE_MAX_CHARS + 1);

    for text in ["", "two\nlines", too_long.as_str()] {
        let refused = harness.handler.queue_references(family.member, text);

        assert!(
            matches!(refused, Err(HierarchyApplicationError::Invalid(_))),
            "{refused:?}"
        );
    }
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}
