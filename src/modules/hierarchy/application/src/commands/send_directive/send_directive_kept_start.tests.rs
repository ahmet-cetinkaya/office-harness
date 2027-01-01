// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the handler gives the start step of the kept entries (0063/D9, D10):
//! the cut-off of a typed entry, the withdrawal of a refused one from one
//! tree read, and the entry of a run that no run settles for.

use super::task_directives::{named, send_task, with_registry};
use super::withdraw_by_person::with_outcomes;
use super::*;
use crate::common::ports::kept_entry_fake::KeptCall;
use crate::common::ports::{KeptChange, KeptRow, KeptRowKey};

const CUT_OFF_REASON: &str = "the background server ended during typing";
const ORPHAN_RUN: i64 = 41;
const ARCHIVED_REASON: &str = "the agent was archived";

fn scheduled_for(family: &Family, run_id: i64) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Schedule(ScheduleId::from_u128(90)),
        family.member,
        "nightly",
        wall_start(),
        Origin::Scheduled {
            run_id,
            objective: false,
        },
    )
}

fn row_of(entry: WaitingDirective) -> KeptRow {
    KeptRow {
        entry,
        typing_begun: false,
    }
}

#[test]
fn a_cut_off_scheduled_entry_is_recorded_and_its_run_settles_unsubmitted() {
    let family = family();
    let (harness, outcomes) = with_outcomes(named_harness(&family));
    let entry = scheduled_for(&family, 7);

    harness.handler.cut_off_at_start(&entry);

    assert_eq!(
        harness.journal.kept(),
        [(entry.clone(), KeptChange::CutOff)]
    );
    assert_eq!(
        outcomes_of(&outcomes),
        [(7, ScheduledOutcome::Unsubmitted(CUT_OFF_REASON.to_owned()))]
    );
}

#[test]
fn a_cut_off_task_directive_is_recorded_once_and_its_delivery_ends_as_cut_off() {
    let family = family();
    let (harness, registry) = with_registry(named_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    let entries = harness.handler.queue.entries(family.member);
    harness.handler.queue.drain(family.member);

    harness.handler.cut_off_at_start(&entries[0]);

    assert_eq!(harness.journal.kept().len(), 1);
    assert_eq!(harness.journal.kept()[0].1, KeptChange::CutOff);
    assert_eq!(*locked(&registry.cut_off), ["delivery-1"]);
    assert!(locked(&registry.withdrawn).is_empty());
}

#[test]
fn the_start_names_only_the_refused_entries_and_writes_when_it_withdraws_them() {
    let family = family();
    let (harness, outcomes) = with_outcomes(named_harness(&family));
    let moved = WaitingDirective::for_test(
        Sender::Agent(family.other_lead),
        family.member,
        "from a lead that no longer reaches the member",
        wall_start(),
        Origin::Directive,
    );
    let allowed = WaitingDirective::for_test(
        Sender::Agent(family.lead),
        family.member,
        "from the lead",
        wall_start(),
        Origin::Directive,
    );
    let scheduled = scheduled_for(&family, 8);
    let entries = [moved.clone(), allowed, scheduled];

    let refused = harness.handler.refused_at_start(&entries);

    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].0, moved);
    let before = harness.journal.kept();
    assert!(before.is_empty(), "{before:?}");
    harness
        .handler
        .withdraw_at_start(&refused[0].0, &refused[0].1);
    let kept = harness.journal.kept();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].0, moved);
    assert!(matches!(kept[0].1, KeptChange::Withdrawn(_)));
    let untouched = outcomes_of(&outcomes);
    assert!(untouched.is_empty(), "{untouched:?}");
}

/// The server was off for longer than the rest of the 24 hours.
#[test]
fn the_start_names_the_expired_entries_first_also_when_the_tree_cannot_be_read() {
    let family = family();
    let harness = named_harness(&family);
    let expired = WaitingDirective::for_test(
        Sender::Agent(family.lead),
        family.member,
        "old",
        wall_start(),
        Origin::Directive,
    );
    harness.clock.advance_wall_alone(WAIT_LIMIT);
    let fresh = WaitingDirective {
        text: "fresh".to_owned(),
        entry_id: EntryId::generate(),
        accepted_wall: harness.clock.wall_now(),
        ..expired.clone()
    };
    let entries = [fresh, expired.clone()];
    let named = [(expired, "not typed within 24 hours".to_owned())];

    assert_eq!(harness.handler.refused_at_start(&entries), named);
    harness.store.fails.store(true, AtomicOrdering::SeqCst);
    assert_eq!(harness.handler.refused_at_start(&entries), named);
}

#[test]
fn the_start_refuses_the_kept_entries_that_wait_for_or_come_from_an_archived_agent() {
    let family = family();
    let (harness, _outcomes) = with_outcomes(named_harness(&family));
    let scheduled = scheduled_for(&family, 9);
    let from_lead = WaitingDirective::for_test(
        Sender::Agent(family.lead),
        family.member,
        "from the lead",
        wall_start(),
        Origin::Directive,
    );
    let entries = [scheduled.clone(), from_lead.clone()];

    mark_archived(&harness, family.lead);
    assert_eq!(
        harness.handler.refused_at_start(&entries),
        [(from_lead, ARCHIVED_REASON.to_owned())]
    );

    mark_archived(&harness, family.member);
    let refused = harness.handler.refused_at_start(&entries);
    assert_eq!(refused.len(), 2);
    assert_eq!(refused[0], (scheduled, ARCHIVED_REASON.to_owned()));
}

#[test]
fn the_typed_entry_of_a_run_that_no_run_settles_for_writes_its_own_record_and_settles_nothing() {
    let family = family();
    let (harness, outcomes) = with_outcomes(named_harness(&family));
    harness.set_readiness(Readiness::Ready);
    let entry = scheduled_for(&family, ORPHAN_RUN);
    harness
        .handler
        .restore(vec![row_of(entry.clone())], &[ORPHAN_RUN]);

    harness.deliver_all();

    assert_eq!(harness.texts_written(), ["nightly"]);
    assert_eq!(harness.journal.kept().len(), 1);
    assert_eq!(harness.journal.kept()[0].1, KeptChange::Typed);
    let settled = outcomes_of(&outcomes);
    assert!(settled.is_empty(), "{settled:?}");
}

#[test]
fn a_run_that_no_run_settles_for_is_dropped_at_its_first_end_so_a_later_entry_settles_normally() {
    let family = family();
    let (harness, outcomes) = with_outcomes(named_harness(&family));
    harness.set_readiness(Readiness::Gone);
    let entry = scheduled_for(&family, ORPHAN_RUN);
    harness.handler.restore(vec![row_of(entry)], &[ORPHAN_RUN]);
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    let first = outcomes_of(&outcomes).len();

    // The same run id again, now with a run behind it: typed as any entry is.
    harness.set_readiness(Readiness::Ready);
    harness
        .handler
        .restore(vec![row_of(scheduled_for(&family, ORPHAN_RUN))], &[]);
    harness.deliver_all();

    let settled = outcomes_of(&outcomes);
    assert_eq!(first, 1, "the withdrawal is told to the run port");
    assert_eq!(settled.len(), 2);
    assert_eq!(settled[1], (ORPHAN_RUN, ScheduledOutcome::Submitted));
    let typed = harness
        .journal
        .kept()
        .into_iter()
        .filter(|(_, change)| *change == KeptChange::Typed)
        .count();
    assert_eq!(typed, 0);
}

#[test]
fn rows_removed_or_cleared_at_the_start_arm_the_write_log_checkpoint() {
    let family = family();
    let harness = named_harness(&family);
    let checkpoints = |harness: &Harness| {
        harness
            .kept_store
            .calls()
            .iter()
            .filter(|call| **call == KeptCall::CheckpointLog)
            .count()
    };

    harness.handler.checkpoint_log().expect("nothing to do");
    assert_eq!(checkpoints(&harness), 0);

    harness
        .handler
        .remove_kept_rows(&[KeptRowKey::EntryId("not an id".to_owned())])
        .expect("removed");
    harness.handler.checkpoint_log().expect("truncated");
    assert_eq!(checkpoints(&harness), 1);

    harness.handler.clear_kept_rows().expect("cleared");
    harness.handler.checkpoint_log().expect("truncated");
    assert_eq!(checkpoints(&harness), 2);

    harness.kept_store.fail_on("remove_raw");
    assert!(
        harness
            .handler
            .remove_kept_rows(&[KeptRowKey::EntryId("x".to_owned())])
            .is_err()
    );
    harness.handler.checkpoint_log().expect("nothing to do");
    assert_eq!(checkpoints(&harness), 2);
}
