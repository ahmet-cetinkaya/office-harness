// SPDX-License-Identifier: AGPL-3.0-or-later

//! Compaction runs of the office as a sender (0060/FR-004): they wait like any
//! entry, are typed only when the target is ready, and end through the
//! compaction ports with no hierarchy record.

use hierarchy_domain::HoldScope;

use super::hold_guard::{Guarded, guarded};
use super::*;
use crate::commands::send_directive::CompactionPush;
use crate::common::ports::{CompactionGate, CompactionOutcome, CompactionOutcomes, GateAnswer};

const COMMAND: &str = "/compact";
const RUN: i64 = 11;
const SERVER_ENDED: &str = "background server ended";
const ASLEEP_TEXT: &str = "the agent is not running, it is asleep: Member";

/// Keeps every end of a run and the runs the gate was asked about, and
/// answers the gate with the answer the test sets.
struct RecordingCompaction {
    settled: Mutex<Vec<(i64, CompactionOutcome)>>,
    asked: Mutex<Vec<i64>>,
    answer: Mutex<GateAnswer>,
}

impl CompactionOutcomes for RecordingCompaction {
    fn settled(&self, run_id: i64, outcome: CompactionOutcome) {
        locked(&self.settled).push((run_id, outcome));
    }
}

impl CompactionGate for RecordingCompaction {
    fn before_typing(&self, run_id: i64) -> GateAnswer {
        locked(&self.asked).push(run_id);
        locked(&self.answer).clone()
    }
}

impl RecordingCompaction {
    fn settled(&self) -> Vec<(i64, CompactionOutcome)> {
        locked(&self.settled).clone()
    }

    fn asked(&self) -> Vec<i64> {
        locked(&self.asked).clone()
    }

    fn answer_with(&self, answer: GateAnswer) {
        *locked(&self.answer) = answer;
    }
}

fn compacting(family: &Family) -> (Guarded, Arc<RecordingCompaction>) {
    let mut guarded = guarded(
        family,
        ToggledTargets::with_names(vec![(family.member, "Member")]),
    );
    let compaction = Arc::new(RecordingCompaction {
        settled: Mutex::default(),
        asked: Mutex::default(),
        answer: Mutex::new(GateAnswer::Type),
    });
    guarded.harness.handler = guarded
        .harness
        .handler
        .with_compaction(compaction.clone(), compaction.clone());
    (guarded, compaction)
}

fn queue_run(guarded: &Guarded, family: &Family, run_id: i64, by: Actor) -> CompactionPush {
    guarded
        .harness
        .handler
        .queue_compaction(family.member, run_id, by, COMMAND)
}

fn assert_no_hierarchy_record(harness: &Harness) {
    assert_eq!(harness.journal.attempts().len(), 0);
    assert_eq!(harness.journal.scheduled().len(), 0);
    assert_eq!(harness.journal.objectives().len(), 0);
}

#[test]
fn a_run_for_a_ready_target_waits_and_is_typed_by_the_delivery_round_only() {
    let family = family();
    let (guarded, compaction) = compacting(&family);

    assert_eq!(
        queue_run(&guarded, &family, RUN, Actor::Office),
        CompactionPush::Waiting { position: 1 }
    );
    assert!(guarded.harness.writer.lines().is_empty());
    assert_eq!(compaction.settled().len(), 0);

    guarded.harness.deliver_all();

    assert_eq!(guarded.harness.texts_written(), [COMMAND]);
    assert_eq!(compaction.settled(), [(RUN, CompactionOutcome::Submitted)]);
    assert_eq!(compaction.asked(), [RUN]);
}

#[test]
fn a_run_is_typed_only_once_the_target_is_ready() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    guarded.harness.set_readiness(Readiness::Busy);
    queue_run(&guarded, &family, RUN, Actor::Office);

    guarded.harness.deliver_all();
    assert!(guarded.harness.writer.lines().is_empty());
    assert_eq!(compaction.settled().len(), 0);
    assert_eq!(guarded.harness.handler.waiting_count(family.member), 1);

    guarded.harness.set_readiness(Readiness::Ready);
    guarded.harness.deliver_all();
    assert_eq!(guarded.harness.texts_written(), [COMMAND]);
}

#[test]
fn a_run_counts_in_the_twenty_places_and_has_a_place() {
    let family = family();
    let (guarded, _compaction) = compacting(&family);
    guarded.harness.set_readiness(Readiness::Busy);

    for run_id in 1..=20 {
        let position = usize::try_from(run_id).expect("small");
        assert_eq!(
            queue_run(&guarded, &family, run_id, Actor::Office),
            CompactionPush::Waiting { position }
        );
    }

    assert_eq!(
        queue_run(&guarded, &family, 21, Actor::User),
        CompactionPush::Full
    );
    assert_eq!(
        guarded
            .harness
            .handler
            .handle(family.lead, family.member, "please deploy"),
        Err(HierarchyApplicationError::Refused(format!(
            "the queue of Member is full: {QUEUE_LIMIT} directives wait"
        )))
    );
    let handler = &guarded.harness.handler;
    assert_eq!(handler.compaction_place(family.member, 3), Some(3));
    assert_eq!(handler.compaction_place(family.member, 99), None);
}

#[test]
fn a_run_for_a_stopped_target_or_after_a_server_stop_is_not_queued() {
    let family = family();
    let (guarded, compaction) = compacting(&family);

    *locked(&guarded.harness.targets.stopped) = Some(family.member);
    assert_eq!(
        queue_run(&guarded, &family, RUN, Actor::Office),
        CompactionPush::NotRunning
    );
    *locked(&guarded.harness.targets.stopped) = None;

    guarded
        .harness
        .handler
        .withdraw_all("the office server is stopping");
    assert_eq!(
        queue_run(&guarded, &family, RUN, Actor::Office),
        CompactionPush::Closed
    );
    assert_eq!(compaction.settled().len(), 0);
}

#[test]
fn a_hold_refuses_the_push_of_a_rule_run_with_its_reason_and_not_of_the_persons_run() {
    let family = family();
    let (guarded, _compaction) = compacting(&family);
    guarded
        .service
        .hold_by_office(family.member, "breaker: loop")
        .expect("hold");

    assert_eq!(
        queue_run(&guarded, &family, RUN, Actor::Office),
        CompactionPush::Held(format!(
            "the agent {} is on hold: breaker: loop",
            family.member
        ))
    );
    assert_eq!(
        queue_run(&guarded, &family, RUN, Actor::User),
        CompactionPush::Waiting { position: 1 }
    );
}

#[test]
fn a_hold_that_starts_while_a_rule_run_waits_withdraws_it_and_not_the_persons_run() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    guarded.harness.set_readiness(Readiness::Busy);
    queue_run(&guarded, &family, RUN, Actor::Office);
    guarded.service.set_hold(HoldScope::Office).expect("hold");
    guarded.harness.set_readiness(Readiness::Ready);

    guarded.harness.deliver_all();

    assert!(guarded.harness.writer.lines().is_empty());
    assert_eq!(
        compaction.settled(),
        [(
            RUN,
            CompactionOutcome::Withdrawn("the office is on hold".to_owned())
        )]
    );
    assert_eq!(compaction.asked().len(), 0);

    queue_run(&guarded, &family, RUN + 1, Actor::User);
    guarded.harness.deliver_all();
    assert_eq!(guarded.harness.texts_written(), [COMMAND]);
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn the_gate_can_skip_a_run_which_types_nothing() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    compaction.answer_with(GateAnswer::Skip("already compacted".to_owned()));
    queue_run(&guarded, &family, RUN, Actor::Office);

    guarded.harness.deliver_all();

    assert!(guarded.harness.writer.lines().is_empty());
    assert_eq!(
        compaction.settled(),
        [(
            RUN,
            CompactionOutcome::Skipped("already compacted".to_owned())
        )]
    );
    assert_eq!(guarded.harness.handler.waiting_count(family.member), 0);

    compaction.answer_with(GateAnswer::Type);
    queue_run(&guarded, &family, RUN + 1, Actor::Office);
    guarded.harness.deliver_all();
    assert_eq!(guarded.harness.texts_written(), [COMMAND]);
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn the_gate_can_withdraw_a_run_which_types_nothing() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    compaction.answer_with(GateAnswer::Withdraw("session ended".to_owned()));
    queue_run(&guarded, &family, RUN, Actor::User);

    guarded.harness.deliver_all();

    assert!(guarded.harness.writer.lines().is_empty());
    assert_eq!(
        compaction.settled(),
        [(
            RUN,
            CompactionOutcome::Withdrawn("session ended".to_owned())
        )]
    );
    assert_eq!(guarded.harness.handler.waiting_count(family.member), 0);
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn a_submitted_run_leaves_the_task_text_alone_and_writes_no_record() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    queue_run(&guarded, &family, RUN, Actor::Office);

    guarded.harness.deliver_all();

    assert_eq!(compaction.settled(), [(RUN, CompactionOutcome::Submitted)]);
    assert!(guarded.harness.receipt.received().is_empty());
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn a_run_whose_text_did_not_show_settles_unsubmitted_with_no_record() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    *locked(&guarded.harness.writer.delivery) = Delivery::Unsubmitted;
    queue_run(&guarded, &family, RUN, Actor::Office);

    guarded.harness.deliver_all();

    assert_eq!(guarded.harness.texts_written(), [COMMAND]);
    assert_eq!(
        compaction.settled(),
        [(RUN, CompactionOutcome::Unsubmitted(UNSUBMITTED.to_owned()))]
    );
    assert!(guarded.harness.receipt.received().is_empty());
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn a_run_that_cannot_be_typed_settles_withdrawn_with_no_record() {
    let family = family();
    let (mut guarded, compaction) = compacting(&family);
    guarded.harness.writer = Arc::new(RecordingWriter::new(Some(family.member)));
    guarded.harness.handler = SendDirectiveHandler::new(DirectivePorts {
        store: guarded.harness.store.clone(),
        targets: guarded.harness.targets.clone(),
        writer: guarded.harness.writer.clone(),
        journal: guarded.harness.journal.clone(),
        receipt: guarded.harness.receipt.clone(),
        clock: guarded.harness.clock.clone(),
    })
    .with_compaction(compaction.clone(), compaction.clone());
    queue_run(&guarded, &family, RUN, Actor::Office);

    guarded.harness.deliver_all();

    assert_eq!(
        compaction.settled(),
        [(
            RUN,
            CompactionOutcome::Withdrawn(
                "the text could not be typed: the session pipe is closed".to_owned()
            )
        )]
    );
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn a_run_that_waits_ten_minutes_is_withdrawn_with_the_expiry_text() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    guarded.harness.set_readiness(Readiness::Busy);
    queue_run(&guarded, &family, RUN, Actor::Office);

    guarded.harness.clock.advance(WAIT_LIMIT);
    guarded.harness.handler.deliver_waiting();

    assert_eq!(
        compaction.settled(),
        [(
            RUN,
            CompactionOutcome::Withdrawn("not typed within 10 minutes".to_owned())
        )]
    );
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn a_run_for_a_stopped_or_asleep_target_is_withdrawn_and_neither_retried_nor_typed() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    guarded.harness.set_readiness(Readiness::Busy);
    queue_run(&guarded, &family, 1, Actor::Office);
    guarded.harness.set_readiness(Readiness::Gone);
    guarded.harness.handler.deliver_waiting();

    queue_run(&guarded, &family, 2, Actor::User);
    *locked(&guarded.harness.targets.asleep) = Some(family.member);
    guarded.harness.handler.deliver_waiting();

    assert_eq!(
        compaction.settled(),
        [
            (
                1,
                CompactionOutcome::Withdrawn("Member is no longer running".to_owned())
            ),
            (2, CompactionOutcome::Withdrawn(ASLEEP_TEXT.to_owned())),
        ]
    );
    assert!(guarded.harness.writer.lines().is_empty());
    assert_eq!(compaction.asked().len(), 0);
    assert_no_hierarchy_record(&guarded.harness);
}

#[test]
fn withdrawing_compaction_takes_only_compaction_entries_and_leaves_a_claimed_head() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    let harness = &guarded.harness;
    harness.set_readiness(Readiness::Busy);
    send(harness, &family, "please deploy");
    queue_run(&guarded, &family, 1, Actor::Office);
    queue_run(&guarded, &family, 2, Actor::User);

    assert_eq!(
        harness
            .handler
            .withdraw_compaction(family.member, "session ended"),
        2
    );
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(
        compaction.settled(),
        [
            (1, CompactionOutcome::Withdrawn("session ended".to_owned())),
            (2, CompactionOutcome::Withdrawn("session ended".to_owned())),
        ]
    );

    harness.handler.deliver_waiting();
    harness.handler.queue.drain(family.member);
    queue_run(&guarded, &family, 3, Actor::Office);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claim = harness
        .handler
        .queue
        .claim_head(family.member, harness.clock.steady_now());
    assert!(claim.head.is_some());
    assert_eq!(
        harness
            .handler
            .withdraw_compaction(family.member, "session ended"),
        0
    );
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    // Only the acceptance of the one directive is journaled.
    assert_eq!(harness.journal.attempts().len(), 1);
}

#[test]
fn a_server_stop_withdraws_a_run_with_the_background_server_text_and_other_entries_as_before() {
    let family = family();
    let (guarded, compaction) = compacting(&family);
    guarded.harness.set_readiness(Readiness::Busy);
    send(&guarded.harness, &family, "please deploy");
    queue_run(&guarded, &family, RUN, Actor::Office);

    guarded.harness.handler.withdraw_all(WITHDRAWN_BY_STOP);

    assert_eq!(
        compaction.settled(),
        [(RUN, CompactionOutcome::Withdrawn(SERVER_ENDED.to_owned()))]
    );
    assert_eq!(
        guarded.harness.failures(),
        [format!("withdrawn before typing: {WITHDRAWN_BY_STOP}")]
    );
}

const WITHDRAWN_BY_STOP: &str = "the office server stopped";
