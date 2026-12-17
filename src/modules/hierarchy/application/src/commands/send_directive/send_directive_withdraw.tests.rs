// SPDX-License-Identifier: AGPL-3.0-or-later

//! Withdraw by the person (0058/D7, FR-003, FR-005): which entry goes, which
//! refusal comes first, and who writes the records.

use std::sync::Barrier;

use super::*;

/// How often the race between the person and the delivery runs.
const RACE_ROUNDS: usize = 200;

pub(super) fn queued(harness: &Harness, family: &Family, texts: &[&str]) -> Vec<WaitingDirective> {
    harness.set_readiness(Readiness::Busy);
    for text in texts {
        send(harness, family, text);
    }
    harness.handler.queue.entries(family.member)
}

fn withdraw(
    harness: &Harness,
    target: AgentId,
    entry: &WaitingDirective,
) -> Result<(), EntryRefusal> {
    harness
        .handler
        .withdraw_by_person(target, entry.entry_id, entry.version)
}

#[test]
fn a_withdrawn_entry_leaves_the_queue_untyped_and_the_later_ones_move_up() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one", "two", "three"]);

    withdraw(&harness, family.member, &entries[1]).expect("waits with this version");

    let texts: Vec<_> = harness
        .handler
        .queue
        .entries(family.member)
        .into_iter()
        .map(|entry| entry.text)
        .collect();
    assert_eq!(texts, ["one", "three"]);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert_eq!(harness.texts_written(), ["one", "three"]);
}

#[test]
fn the_withdrawal_is_one_record_by_the_person_and_never_a_failure() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one"]);

    withdraw(&harness, family.member, &entries[0]).expect("waits");

    assert_eq!(
        harness.journal.by_person(),
        [(entries[0].clone(), PersonChange::Withdrawn)]
    );
    assert_eq!(harness.journal.attempts().len(), 1, "only the accept");
    assert_eq!(harness.failures(), Vec::<String>::new());
    let scheduled = harness.journal.scheduled();
    assert!(scheduled.is_empty(), "{scheduled:?}");
}

#[test]
fn of_two_entries_with_one_text_the_withdrawn_second_leaves_the_first_typed_once() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["same", "same"]);

    withdraw(&harness, family.member, &entries[1]).expect("waits");
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), ["same"]);
    assert_eq!(harness.journal.by_person().len(), 1);
    assert_eq!(
        harness.journal.by_person()[0].0.entry_id,
        entries[1].entry_id
    );
}

#[test]
fn the_refusals_come_in_the_order_typing_begun_left_queue_changed() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one", "two"]);
    let stale = WaitingDirective {
        version: entries[1].version + 1,
        ..entries[1].clone()
    };
    assert_eq!(
        withdraw(&harness, family.member, &stale),
        Err(EntryRefusal::Changed)
    );
    let unknown = WaitingDirective {
        entry_id: EntryId::generate(),
        ..entries[1].clone()
    };
    assert_eq!(
        withdraw(&harness, family.member, &unknown),
        Err(EntryRefusal::LeftQueue)
    );

    harness.set_readiness(Readiness::Ready);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    assert!(harness.handler.queue.take_head(&claimed));
    let wrong_version = WaitingDirective {
        version: claimed.version + 1,
        ..claimed.clone()
    };
    for typing in [&claimed, &wrong_version] {
        assert_eq!(
            withdraw(&harness, family.member, typing),
            Err(EntryRefusal::TypingBegun)
        );
    }

    assert_eq!(harness.handler.queue.entries(family.member).len(), 2);
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
}

#[test]
fn an_entry_of_another_target_is_not_found() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one"]);

    assert_eq!(
        withdraw(&harness, family.lead, &entries[0]),
        Err(EntryRefusal::LeftQueue)
    );
}

#[test]
fn a_report_that_a_newer_report_replaced_is_refused_as_left_the_queue() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    let send_report = || {
        harness
            .handler
            .send_report(&parent_report(&family), &family.rows)
            .expect("queued");
    };
    send_report();
    let first = harness.handler.queue.entries(family.lead)[0].clone();
    send_report();

    assert_eq!(
        withdraw(&harness, family.lead, &first),
        Err(EntryRefusal::LeftQueue)
    );
}

#[test]
fn the_wire_words_of_the_refusals() {
    assert_eq!(EntryRefusal::TypingBegun.code(), "typing_begun");
    assert_eq!(EntryRefusal::LeftQueue.code(), "left_queue");
    assert_eq!(EntryRefusal::Changed.code(), "changed");
}

#[test]
fn a_report_is_recorded_once_by_the_person_with_its_own_entry() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    harness
        .handler
        .send_report(&parent_report(&family), &family.rows)
        .expect("queued");
    let report = harness.handler.queue.entries(family.lead)[0].clone();

    withdraw(&harness, family.lead, &report).expect("waits");

    assert_eq!(
        harness.journal.by_person(),
        [(report, PersonChange::Withdrawn)]
    );
    assert_eq!(harness.failures(), Vec::<String>::new());
}

pub(super) const RUN: i64 = 7;
pub(super) const SCHEDULED_TEXT: &str = "nightly check";

/// The handler of `harness` reports its scheduled outcomes to the returned
/// fake.
pub(super) fn with_outcomes(mut harness: Harness) -> (Harness, Arc<RecordingOutcomes>) {
    let outcomes = Arc::new(RecordingOutcomes::default());
    harness.handler = harness.handler.with_scheduled_outcomes(outcomes.clone());
    (harness, outcomes)
}

/// Queues the directive of a schedule run, or the objective of the temp that
/// the run made, behind a busy target.
pub(super) fn queue_scheduled(
    harness: &Harness,
    family: &Family,
    objective: bool,
) -> WaitingDirective {
    harness.set_readiness(Readiness::Busy);
    let directive = ScheduledDirective {
        schedule: ScheduleId::from_u128(90),
        schedule_name: "Nightly".to_owned(),
        target: family.member,
        text: SCHEDULED_TEXT.to_owned(),
        run_id: RUN,
    };
    let accepted = if objective {
        harness.handler.queue_scheduled_objective(&directive)
    } else {
        harness
            .handler
            .queue_scheduled(&directive, false)
            .map(|queued| match queued {
                ScheduledQueue::Outcome(outcome) => outcome,
                ScheduledQueue::Asleep => panic!("the target runs"),
            })
    };
    assert_eq!(accepted, Ok(DirectiveOutcome::Waiting { position: 1 }));
    harness.handler.queue.entries(family.member)[0].clone()
}

#[test]
fn a_scheduled_entry_is_written_by_the_run_result_only_when_the_run_stored_it() {
    for objective in [false, true] {
        let family = family();
        let (harness, outcomes) = with_outcomes(named_harness(&family));
        let entry = queue_scheduled(&harness, &family, objective);

        withdraw(&harness, family.member, &entry).expect("waits");

        assert_eq!(
            outcomes_of(&outcomes),
            [(
                RUN,
                ScheduledOutcome::WithdrawnByPerson {
                    text: SCHEDULED_TEXT.to_owned(),
                    objective
                }
            )]
        );
        let person_changes = harness.journal.by_person();
        assert!(person_changes.is_empty(), "{person_changes:?}");
        let scheduled = harness.journal.scheduled();
        assert!(scheduled.is_empty(), "{scheduled:?}");
        assert_eq!(harness.failures(), Vec::<String>::new());
    }
}

#[test]
fn a_scheduled_entry_whose_run_is_not_stored_is_written_by_the_handler_without_a_result() {
    for objective in [false, true] {
        let family = family();
        let (harness, outcomes) = with_outcomes(named_harness(&family));
        outcomes.stores_nothing();
        let entry = queue_scheduled(&harness, &family, objective);

        withdraw(&harness, family.member, &entry).expect("waits");

        assert_eq!(outcomes_of(&outcomes).len(), 1);
        assert_eq!(
            harness.journal.by_person(),
            [(entry, PersonChange::Withdrawn)]
        );
        let scheduled = harness.journal.scheduled();
        assert!(scheduled.is_empty(), "{scheduled:?}");
    }
}

#[test]
fn a_scheduled_entry_of_a_host_without_outcomes_is_written_by_the_handler() {
    let family = family();
    let harness = named_harness(&family);
    let entry = queue_scheduled(&harness, &family, false);

    withdraw(&harness, family.member, &entry).expect("waits");

    assert_eq!(harness.journal.by_person().len(), 1);
}

#[test]
fn a_refused_withdrawal_tells_the_run_nothing_and_writes_nothing() {
    let family = family();
    let (harness, outcomes) = with_outcomes(named_harness(&family));
    let entry = queue_scheduled(&harness, &family, false);
    let stale = WaitingDirective {
        version: entry.version + 1,
        ..entry
    };

    assert_eq!(
        withdraw(&harness, family.member, &stale),
        Err(EntryRefusal::Changed)
    );

    let settled = outcomes_of(&outcomes);
    assert!(settled.is_empty(), "{settled:?}");
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
}

#[test]
fn the_objective_of_a_temp_is_recorded_by_the_person_for_every_creator() {
    let family = family();
    for creator in [Actor::User, Actor::Office, Actor::Agent(family.lead)] {
        let harness = temp_harness(&family, true);
        harness
            .handler
            .queue_objective(family.member, "build it", creator)
            .expect("queued");
        let entry = harness.handler.queue.entries(family.member)[0].clone();

        withdraw(&harness, family.member, &entry).expect("waits");

        assert_eq!(
            harness.journal.by_person(),
            [(entry, PersonChange::Withdrawn)]
        );
        assert_eq!(harness.failures(), Vec::<String>::new());
    }
}

#[test]
fn a_report_of_a_removed_temp_is_still_withdrawn_and_recorded() {
    let family = family();
    let harness = temp_harness(&family, true);
    harness
        .handler
        .send_report(&parent_report(&family), &family.rows)
        .expect("queued");
    locked(&harness.store.rows).retain(|row| row.agent_id != family.member);
    let report = harness.handler.queue.entries(family.lead)[0].clone();
    assert!(report.from_temp);

    withdraw(&harness, family.lead, &report).expect("waits");

    assert_eq!(
        harness.journal.by_person(),
        [(report, PersonChange::Withdrawn)]
    );
}

#[test]
fn a_withdraw_racing_the_take_never_both_types_and_records_a_withdrawal() {
    let family = family();
    for _ in 0..RACE_ROUNDS {
        let harness = named_harness(&family);
        queued(&harness, &family, &["race"]);
        harness.set_readiness(Readiness::Ready);
        harness.clock.advance(SETTLE_AFTER_TYPING);
        let claimed = claimed_head(&harness, family.member);
        let start = Barrier::new(2);

        let withdrawn = std::thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                harness.handler.deliver_head(&claimed);
            });
            start.wait();
            withdraw(&harness, family.member, &claimed)
        });

        let typed = harness.texts_written().len();
        let recorded = harness.journal.by_person().len();
        match withdrawn {
            Ok(()) => assert_eq!((typed, recorded), (0, 1)),
            Err(_) => assert_eq!((typed, recorded), (1, 0)),
        }
    }
}

#[test]
fn two_withdrawals_at_once_record_the_entry_once() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one"]);
    let start = Barrier::new(2);

    let answers: Vec<_> = std::thread::scope(|scope| {
        let both = [(); 2].map(|()| {
            scope.spawn(|| {
                start.wait();
                withdraw(&harness, family.member, &entries[0])
            })
        });
        Vec::from(both.map(|answer| answer.join().expect("no panic")))
    });

    assert_eq!(answers.iter().filter(|answer| answer.is_ok()).count(), 1);
    assert_eq!(harness.journal.by_person().len(), 1);
}
