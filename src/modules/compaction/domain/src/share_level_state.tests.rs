// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const NOW: Timestamp = Timestamp::from_unix_millis(1_000);
const LATER: Timestamp = Timestamp::from_unix_millis(2_000);

fn level() -> ShareLevel {
    ShareLevel::new(60).expect("level")
}

fn due(may_ask: bool, held: bool) -> ShareLevelState {
    ShareLevelState::Due {
        since: NOW,
        reading: 61.0,
        may_ask,
        held,
    }
}

fn waits(result: RunResult) -> ShareLevelState {
    ShareLevelState::Waits {
        last_result: LastResult::Run(result),
    }
}

#[test]
fn a_rule_saved_with_a_share_level_arms_from_any_state() {
    assert_eq!(
        ShareLevelState::for_rule(Some(level())),
        ShareLevelState::Armed
    );
    assert_eq!(ShareLevelState::for_rule(None), ShareLevelState::Off);
}

#[test]
fn a_session_start_arms_every_state_but_off() {
    for state in [
        ShareLevelState::NotOffered,
        ShareLevelState::Armed,
        due(true, true),
        waits(RunResult::Done),
    ] {
        assert_eq!(state.session_started(), ShareLevelState::Armed);
    }
    assert_eq!(ShareLevelState::Off.session_started(), ShareLevelState::Off);
}

#[test]
fn a_reading_at_or_above_the_level_makes_an_armed_level_due() {
    let state = ShareLevelState::Armed.reading(level(), 61.5, true, NOW);
    assert_eq!(
        state,
        ShareLevelState::Due {
            since: NOW,
            reading: 61.5,
            may_ask: true,
            held: false
        }
    );
}

#[test]
fn a_reading_exactly_at_the_level_makes_it_due() {
    let state = ShareLevelState::Armed.reading(level(), 60.0, true, NOW);
    assert!(state.may_ask());
}

#[test]
fn a_reading_just_below_the_level_leaves_an_armed_level_armed() {
    let state = ShareLevelState::Armed.reading(level(), 59.9, true, NOW);
    assert_eq!(state, ShareLevelState::Armed);
}

#[test]
fn a_reading_below_the_level_arms_a_due_or_waiting_level() {
    assert_eq!(
        due(true, true).reading(level(), 59.0, true, LATER),
        ShareLevelState::Armed
    );
    assert_eq!(
        waits(RunResult::Done).reading(level(), 59.0, true, LATER),
        ShareLevelState::Armed
    );
}

#[test]
fn a_reading_at_or_above_the_level_changes_neither_due_nor_waiting() {
    assert_eq!(
        due(false, false).reading(level(), 80.0, true, LATER),
        due(false, false)
    );
    assert_eq!(
        waits(RunResult::Done).reading(level(), 80.0, true, LATER),
        waits(RunResult::Done)
    );
}

#[test]
fn a_reading_of_another_session_is_ignored() {
    assert_eq!(
        ShareLevelState::Armed.reading(level(), 90.0, false, NOW),
        ShareLevelState::Armed
    );
    assert_eq!(
        due(true, false).reading(level(), 10.0, false, NOW),
        due(true, false)
    );
    assert_eq!(
        ShareLevelState::NotOffered.reading(level(), 90.0, false, NOW),
        ShareLevelState::NotOffered
    );
}

#[test]
fn a_share_after_not_offered_arms_the_level_and_applies_the_same_reading() {
    let state = ShareLevelState::NotOffered.reading(level(), 70.0, true, NOW);
    assert!(state.may_ask());
    let below = ShareLevelState::NotOffered.reading(level(), 10.0, true, NOW);
    assert_eq!(below, ShareLevelState::Armed);
}

#[test]
fn a_share_blocked_makes_the_level_not_offered_unless_it_is_off() {
    assert_eq!(
        ShareLevelState::Armed.share_blocked(),
        ShareLevelState::NotOffered
    );
    assert_eq!(
        due(true, false).share_blocked(),
        ShareLevelState::NotOffered
    );
    assert_eq!(ShareLevelState::Off.share_blocked(), ShareLevelState::Off);
}

#[test]
fn a_compaction_report_moves_due_and_waiting_to_waits() {
    let reported = ShareLevelState::Waits {
        last_result: LastResult::Reported,
    };
    assert_eq!(due(true, false).compaction_reported(), reported);
    assert_eq!(waits(RunResult::Done).compaction_reported(), reported);
    assert_eq!(
        ShareLevelState::Armed.compaction_reported(),
        ShareLevelState::Armed
    );
}

#[test]
fn a_run_that_ends_done_sent_or_failed_moves_due_to_waits() {
    for result in [RunResult::Done, RunResult::Sent, RunResult::Failed] {
        assert_eq!(due(true, false).run_ended(result, None), waits(result));
    }
}

#[test]
fn a_run_skipped_as_already_compacted_moves_due_to_waits() {
    let state = due(true, false).run_ended(RunResult::Skipped, Some(reasons::ALREADY_COMPACTED));
    assert_eq!(state, waits(RunResult::Skipped));
}

#[test]
fn a_run_that_ends_without_compacting_keeps_the_level_due_and_stops_asking() {
    for (result, reason) in [
        (RunResult::Withdrawn, Some(reasons::SESSION_ENDED)),
        (RunResult::Unsubmitted, Some("not submitted")),
        (RunResult::Skipped, Some(reasons::QUEUE_FULL)),
    ] {
        assert_eq!(due(true, true).run_ended(result, reason), due(false, true));
    }
}

#[test]
fn a_run_that_ends_without_compacting_changes_nothing_when_not_due() {
    assert_eq!(
        ShareLevelState::Armed.run_ended(RunResult::Withdrawn, Some(reasons::SESSION_ENDED)),
        ShareLevelState::Armed
    );
    assert_eq!(
        waits(RunResult::Done).run_ended(RunResult::Withdrawn, Some(reasons::SESSION_ENDED)),
        waits(RunResult::Done)
    );
}

#[test]
fn a_prompted_wait_lets_a_due_level_ask_again_when_no_office_text_is_pending() {
    assert_eq!(due(false, false).prompted_wait(false), due(true, false));
    assert_eq!(due(false, false).prompted_wait(true), due(false, false));
    assert_eq!(
        ShareLevelState::Armed.prompted_wait(false),
        ShareLevelState::Armed
    );
}

#[test]
fn a_cover_marks_a_due_level_as_held() {
    assert_eq!(due(true, false).hold_changed(true), due(true, true));
    assert_eq!(due(false, false).hold_changed(true), due(false, true));
}

#[test]
fn the_end_of_a_cover_lets_a_held_level_ask_again() {
    assert_eq!(due(false, true).hold_changed(false), due(true, false));
}

#[test]
fn no_cover_and_not_held_changes_nothing() {
    assert_eq!(due(false, false).hold_changed(false), due(false, false));
    assert_eq!(
        ShareLevelState::Armed.hold_changed(true),
        ShareLevelState::Armed
    );
}

#[test]
fn asking_stops_further_asks() {
    assert!(due(true, false).may_ask());
    assert!(!due(true, false).asked().may_ask());
}
