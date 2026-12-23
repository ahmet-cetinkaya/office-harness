// SPDX-License-Identifier: AGPL-3.0-or-later

//! Delivery while the target keeps its entries (0063/D5, D6): nothing is
//! typed or drained, the tree and the holds are rechecked at once, the 24
//! hours and the counts are measured from the kept time, and the checkpoint
//! of the counts and the write log.

use std::sync::Barrier;
use std::thread;
use std::time::Duration;

use super::hold_guard::guarded;
use super::task_directives::{named, send_task, with_registry};
use super::withdraw_by_person::{queue_scheduled, with_outcomes};
use super::*;
use crate::common::ports::kept_entry_fake::KeptCall;
use crate::common::ports::{KeptChange, KeptRow};
use hierarchy_domain::HoldScope;

const KEPT_TOO_LONG_REASON: &str = "the target did not run again within 24 hours";
const DELETED_REASON: &str = "the target was deleted";
const ARCHIVED_REASON: &str = "the agent was archived";
const ONE_SECOND: Duration = Duration::from_secs(1);
const HOURS_24: Duration = Duration::from_hours(24);
const MINUTE: Duration = Duration::from_mins(1);
const JUST_BEFORE_24_HOURS: Duration = Duration::from_mins(24 * 60 - 1);
const RACE_ROUNDS: usize = 100;

fn set_keeps(harness: &Harness, answer: Result<bool, String>) {
    *locked(&harness.targets.keeps) = answer;
}

/// A target that shows `interrupted`: it keeps its entries and does not run.
fn interrupted_harness(family: &Family) -> Harness {
    let harness = named_harness(family);
    set_keeps(&harness, Ok(true));
    harness.set_readiness(Readiness::Gone);
    harness
}

fn directive_for(family: &Family, text: &str) -> WaitingDirective {
    WaitingDirective::for_test(
        Sender::Agent(family.lead),
        family.member,
        text,
        Timestamp::from_unix_millis(0),
        Origin::Directive,
    )
}

/// Puts entries back as the start step does: their counts are paused and
/// their `kept_since` is the current wall time.
fn keep(harness: &Harness, entries: Vec<WaitingDirective>, counted: Duration) {
    let rows = entries
        .into_iter()
        .map(|entry| KeptRow {
            entry,
            typing_begun: false,
            counted,
            kept_since: None,
        })
        .collect();
    harness.handler.restore(rows, harness.clock.wall_now(), &[]);
}

fn keep_directives(harness: &Harness, family: &Family, texts: &[&str]) -> Vec<WaitingDirective> {
    let entries: Vec<_> = texts
        .iter()
        .map(|text| directive_for(family, text))
        .collect();
    keep(harness, entries.clone(), Duration::ZERO);
    entries
}

fn move_member_out_of_the_subtree(harness: &Harness, family: &Family) {
    for row in locked(&harness.store.rows).iter_mut() {
        if row.agent_id == family.member {
            row.parent_agent_id = Some(family.other_lead);
        }
    }
}

fn withdrawn_reasons(harness: &Harness) -> Vec<String> {
    harness
        .journal
        .kept()
        .into_iter()
        .filter_map(|(_, change)| match change {
            KeptChange::Withdrawn(reason) => Some(reason),
            KeptChange::CutOff | KeptChange::NameNotGiven(_) | KeptChange::Typed => None,
        })
        .collect()
}

fn count_calls(harness: &Harness, wanted: &KeptCall) -> usize {
    harness
        .kept_store
        .calls()
        .iter()
        .filter(|call| *call == wanted)
        .count()
}

#[test]
fn an_interrupted_target_keeps_its_entries_below_24_hours_types_nothing_and_drains_nothing() {
    let family = family();
    let harness = interrupted_harness(&family);
    keep_directives(&harness, &family, &["one", "two"]);

    harness.clock.advance(JUST_BEFORE_24_HOURS);
    harness.handler.deliver_waiting();
    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 2);
    assert!(harness.writer.lines().is_empty());
    let emptied = harness.journal.kept();
    assert!(emptied.is_empty(), "{emptied:?}");
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn entries_kept_for_24_hours_are_withdrawn_with_the_reason_and_their_runs_settle() {
    let family = family();
    let (harness, outcomes) = with_outcomes(interrupted_harness(&family));
    let scheduled = WaitingDirective::for_test(
        Sender::Schedule(ScheduleId::from_u128(90)),
        family.member,
        "nightly",
        Timestamp::from_unix_millis(0),
        Origin::Scheduled {
            run_id: 7,
            objective: false,
        },
    );
    keep(
        &harness,
        vec![directive_for(&family, "plain"), scheduled],
        Duration::ZERO,
    );

    harness.clock.advance(JUST_BEFORE_24_HOURS);
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 2);
    let emptied = outcomes_of(&outcomes);
    assert!(emptied.is_empty(), "{emptied:?}");

    harness.clock.advance(MINUTE);
    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        withdrawn_reasons(&harness),
        [KEPT_TOO_LONG_REASON, KEPT_TOO_LONG_REASON]
    );
    assert_eq!(
        outcomes_of(&outcomes),
        [(
            7,
            ScheduledOutcome::Withdrawn(KEPT_TOO_LONG_REASON.to_owned())
        )]
    );
    assert!(harness.writer.lines().is_empty());
}

#[test]
fn a_task_directive_withdrawn_after_24_hours_ends_its_delivery() {
    let family = family();
    let (harness, registry) = with_registry(interrupted_harness(&family));
    harness.set_readiness(Readiness::Busy);
    send_task(&harness, &family, &named("fix login")).expect("queued");
    let task_entry = harness.handler.queue.entries(family.member);
    harness.handler.queue.drain(family.member);
    keep(&harness, task_entry, Duration::ZERO);

    harness.clock.advance(HOURS_24);
    harness.handler.deliver_waiting();

    assert_eq!(*locked(&registry.withdrawn), ["delivery-1"]);
    assert_eq!(withdrawn_reasons(&harness), [KEPT_TOO_LONG_REASON]);
}

#[test]
fn a_sender_moved_while_kept_withdraws_at_once_and_the_24_hours_do_not_delay_it() {
    let family = family();
    let harness = interrupted_harness(&family);
    keep_directives(&harness, &family, &["one"]);
    move_member_out_of_the_subtree(&harness, &family);

    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    let reasons = withdrawn_reasons(&harness);
    assert_eq!(reasons.len(), 1);
    assert_ne!(reasons[0], KEPT_TOO_LONG_REASON);
    assert!(harness.writer.lines().is_empty());
}

#[test]
fn a_hold_set_while_kept_withdraws_at_once_with_the_hold_reason() {
    let family = family();
    let held = guarded(
        &family,
        ToggledTargets::with_names(vec![(family.member, "Member")]),
    );
    let harness = held.harness;
    set_keeps(&harness, Ok(true));
    keep_directives(&harness, &family, &["one"]);
    held.service.set_hold(HoldScope::Office).expect("hold");

    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(withdrawn_reasons(&harness), ["the office is on hold"]);
}

#[test]
fn the_kept_recheck_runs_at_most_once_per_second_per_target() {
    let family = family();
    let harness = interrupted_harness(&family);
    keep_directives(&harness, &family, &["one"]);
    harness.handler.deliver_waiting();
    move_member_out_of_the_subtree(&harness, &family);

    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 1);

    harness.clock.advance(ONE_SECOND);
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_continue_that_the_cli_refuses_keeps_every_entry_through_the_fallback_start() {
    let family = family();
    let harness = named_harness(&family);
    keep_directives(&harness, &family, &["one", "two"]);
    // The guard holds: the agent runs, then shows exited, then runs again in
    // the new session, and none of that drains or types.
    set_keeps(&harness, Ok(true));
    for readiness in [Readiness::Ready, Readiness::Gone, Readiness::Busy] {
        harness.set_readiness(readiness);
        harness.handler.deliver_waiting();
    }
    assert_eq!(harness.handler.waiting_count(family.member), 2);
    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.failures(), Vec::<String>::new());
    let emptied = harness.journal.kept();
    assert!(emptied.is_empty(), "{emptied:?}");

    set_keeps(&harness, Ok(false));
    *locked(&harness.targets.runs) = Some(true);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), ["one", "two"]);
}

#[test]
fn a_failing_keeps_entries_drains_nothing() {
    let family = family();
    let harness = named_harness(&family);
    keep_directives(&harness, &family, &["one"]);
    set_keeps(&harness, Err("the store failed".to_owned()));
    harness.set_readiness(Readiness::Gone);

    harness.deliver_all();

    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(harness.failures(), Vec::<String>::new());
    let emptied = harness.journal.kept();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_missing_agent_drains_with_the_deleted_reason_recorded_once_per_entry() {
    let family = family();
    let harness = named_harness(&family);
    keep_directives(&harness, &family, &["one", "two"]);
    harness.set_readiness(Readiness::Gone);
    harness.targets.deleted.store(true, AtomicOrdering::SeqCst);

    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        withdrawn_reasons(&harness),
        [DELETED_REASON, DELETED_REASON]
    );
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn a_kept_entry_of_an_archived_target_is_withdrawn_so_a_restore_and_resume_never_type_it() {
    let family = family();
    let (harness, _outcomes) = with_outcomes(interrupted_harness(&family));
    let scheduled = queue_scheduled(&harness, &family, false);
    harness.handler.queue.drain(family.member);
    keep(&harness, vec![scheduled], Duration::ZERO);
    harness.set_readiness(Readiness::Gone);
    // The archive's own withdrawal missed the entry.
    mark_archived(&harness, family.member);

    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(withdrawn_reasons(&harness), [ARCHIVED_REASON]);
    // Restored and resumed well within the 24 hours.
    locked(&harness.targets.archived).clear();
    set_keeps(&harness, Ok(false));
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert!(
        harness.writer.lines().is_empty(),
        "nothing typed after the restore"
    );
}

#[test]
fn a_stopped_agent_that_exists_still_drains_with_the_not_running_text() {
    let family = family();
    let harness = named_harness(&family);
    keep_directives(&harness, &family, &["one"]);
    harness.set_readiness(Readiness::Gone);

    harness.handler.deliver_waiting();

    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: Member is no longer running"]
    );
    let emptied = harness.journal.kept();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_directive_to_an_interrupted_target_is_refused_and_the_kept_entries_stay() {
    let family = family();
    let harness = harness_for(
        &family,
        ToggledTargets::with_stopped_and_names(family.member, vec![(family.member, "Member")]),
        RecordingWriter::new(None),
    );
    set_keeps(&harness, Ok(true));
    keep_directives(&harness, &family, &["one"]);

    let refused = harness
        .handler
        .handle(family.lead, family.member, "new")
        .expect_err("the target does not run");

    assert!(matches!(
        refused,
        HierarchyApplicationError::Invalid(HierarchyError::NotRunning { .. })
    ));
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

#[test]
fn with_20_kept_entries_a_new_directive_after_the_target_runs_again_is_refused_as_full() {
    let family = family();
    let harness = named_harness(&family);
    let texts: Vec<String> = (0..QUEUE_LIMIT)
        .map(|index| format!("entry {index}"))
        .collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    keep_directives(&harness, &family, &texts);
    harness.set_readiness(Readiness::Busy);

    let refused = harness
        .handler
        .handle(family.lead, family.member, "one too many")
        .expect_err("the queue is full");

    assert_eq!(
        refused,
        HierarchyApplicationError::Refused(
            "the queue of Member is full: 20 directives wait".to_owned()
        )
    );
}

#[test]
fn after_the_target_runs_again_the_count_continues_from_the_counted_time() {
    let family = family();
    let harness = named_harness(&family);
    keep(
        &harness,
        vec![directive_for(&family, "slow")],
        Duration::from_mins(8),
    );
    harness.set_readiness(Readiness::Busy);
    *locked(&harness.targets.runs) = Some(true);

    harness.handler.deliver_waiting();
    harness.clock.advance(Duration::from_secs(119));
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 1);

    harness.clock.advance(ONE_SECOND);
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: not typed within 10 minutes"]
    );
}

#[test]
fn a_paused_count_never_expires_while_the_target_is_kept() {
    let family = family();
    let harness = interrupted_harness(&family);
    keep(
        &harness,
        vec![directive_for(&family, "slow")],
        Duration::from_mins(9),
    );

    harness.clock.advance(JUST_BEFORE_24_HOURS);
    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn runs_again_writes_the_store_only_when_an_entry_was_paused_or_kept_since() {
    let family = family();
    let harness = named_harness(&family);
    *locked(&harness.targets.runs) = Some(true);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "running count");
    harness.handler.deliver_waiting();
    assert_eq!(
        count_calls(&harness, &KeptCall::RunsAgain(family.member)),
        0
    );

    keep_directives(&harness, &family, &["paused"]);
    harness.handler.deliver_waiting();
    harness.handler.deliver_waiting();

    assert_eq!(
        count_calls(&harness, &KeptCall::RunsAgain(family.member)),
        1
    );
}

#[test]
fn a_failed_runs_again_keeps_the_counts_paused_and_the_next_round_tries_again() {
    let family = family();
    let harness = named_harness(&family);
    *locked(&harness.targets.runs) = Some(true);
    harness.set_readiness(Readiness::Ready);
    keep_directives(&harness, &family, &["one"]);
    harness.kept_store.fail_on("runs_again");

    harness.deliver_all();
    assert!(harness.writer.lines().is_empty());

    harness.kept_store.stop_failing("runs_again");
    harness.deliver_all();
    assert_eq!(harness.texts_written(), ["one"]);
}

#[test]
fn a_person_withdrawal_racing_an_office_withdrawal_records_once() {
    let family = family();
    for _ in 0..RACE_ROUNDS {
        let harness = interrupted_harness(&family);
        let entries = keep_directives(&harness, &family, &["one"]);
        move_member_out_of_the_subtree(&harness, &family);
        let barrier = Barrier::new(2);

        thread::scope(|scope| {
            scope.spawn(|| {
                barrier.wait();
                let _ = harness.handler.withdraw_by_person(
                    family.member,
                    entries[0].entry_id,
                    entries[0].version,
                );
            });
            barrier.wait();
            harness.handler.deliver_waiting();
        });

        assert_eq!(
            harness.journal.by_person().len() + harness.journal.kept().len(),
            1
        );
    }
}

#[test]
fn a_failed_office_removal_records_nothing_and_the_next_round_records_it_once() {
    let family = family();
    let harness = interrupted_harness(&family);
    keep_directives(&harness, &family, &["one"]);
    move_member_out_of_the_subtree(&harness, &family);
    harness.kept_store.fail_on("remove");

    harness.handler.deliver_waiting();
    harness.clock.advance(ONE_SECOND);
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    let emptied = harness.journal.kept();
    assert!(emptied.is_empty(), "{emptied:?}");
    assert_eq!(harness.kept_alerts.messages().len(), 1);

    harness.kept_store.stop_failing("remove");
    harness.clock.advance(ONE_SECOND);
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.journal.kept().len(), 1);
}

#[test]
fn a_scheduled_entry_kept_for_24_hours_is_recorded_once_through_the_journal() {
    let family = family();
    let (harness, _outcomes) = with_outcomes(interrupted_harness(&family));
    harness.set_readiness(Readiness::Busy);
    let entry = queue_scheduled(&harness, &family, false);
    harness.handler.queue.drain(family.member);
    keep(&harness, vec![entry], Duration::ZERO);
    harness.set_readiness(Readiness::Gone);

    harness.clock.advance(HOURS_24);
    harness.handler.deliver_waiting();

    let kept = harness.journal.kept();
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0].1,
        KeptChange::Withdrawn(KEPT_TOO_LONG_REASON.to_owned())
    );
    let emptied = harness.journal.scheduled();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn the_count_checkpoint_writes_running_counts_only() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "running");
    keep_directives(&harness, &family, &["paused"]);
    let running = harness.handler.queue.entries(family.member)[0].entry_id;

    harness.clock.advance(Duration::from_secs(30));
    harness.handler.save_counts().expect("saved");

    let saved: Vec<_> = harness
        .kept_store
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            KeptCall::SaveCounts(counts) => Some(counts),
            _ => None,
        })
        .collect();
    assert_eq!(saved, [vec![(running, Duration::from_secs(30))]]);
}

#[test]
fn the_count_checkpoint_writes_nothing_when_no_count_runs() {
    let family = family();
    let harness = interrupted_harness(&family);
    keep_directives(&harness, &family, &["paused"]);

    harness.handler.save_counts().expect("saved");

    assert_eq!(count_calls(&harness, &KeptCall::CheckpointLog), 0);
    assert!(
        !harness
            .kept_store
            .calls()
            .iter()
            .any(|call| matches!(call, KeptCall::SaveCounts(_)))
    );
}

#[test]
fn the_write_log_is_truncated_only_after_a_removal_and_again_after_a_busy_checkpoint() {
    let family = family();
    let harness = interrupted_harness(&family);
    harness.handler.checkpoint_log().expect("nothing to do");
    assert_eq!(count_calls(&harness, &KeptCall::CheckpointLog), 0);

    keep_directives(&harness, &family, &["one"]);
    move_member_out_of_the_subtree(&harness, &family);
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 0);

    harness.kept_store.fail_on("checkpoint_log");
    assert!(harness.handler.checkpoint_log().is_err());
    harness.kept_store.stop_failing("checkpoint_log");
    harness.handler.checkpoint_log().expect("truncated");
    harness.handler.checkpoint_log().expect("nothing to do");

    assert_eq!(count_calls(&harness, &KeptCall::CheckpointLog), 2);
}

#[test]
fn an_unremoved_row_is_retried_while_no_entry_waits() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    harness.set_readiness(Readiness::Ready);
    harness.kept_store.fail_on("remove");
    harness.deliver_all();
    let emptied = harness.handler.waiting_targets();
    assert!(emptied.is_empty(), "{emptied:?}");
    harness.kept_store.stop_failing("remove");

    harness.handler.retry_unremoved();

    let calls = harness.kept_store.calls();
    assert!(
        matches!(calls.last(), Some(KeptCall::Remove(_))),
        "{calls:?}"
    );
}
