// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::{ExitResult, OfficeAdditions, SessionId};

use super::*;

const CHECK_PERIOD: Duration = Duration::from_secs(20);
const STARTED: i64 = 1_000_000;
const SHORT: i64 = 5_000;
const LONG: i64 = 60_000;

fn run_of(ran_millis: i64) -> EndedRun {
    EndedRun {
        started_at: Timestamp::from_unix_millis(STARTED),
        ended_at: Timestamp::from_unix_millis(STARTED + ran_millis),
        is_office_start: false,
        held_since: None,
    }
}

fn office_run_of(ran_millis: i64) -> EndedRun {
    EndedRun {
        is_office_start: true,
        ..run_of(ran_millis)
    }
}

fn held_from(run: EndedRun, after_start: i64) -> EndedRun {
    EndedRun {
        held_since: Some(Timestamp::from_unix_millis(STARTED + after_start)),
        ..run
    }
}

#[test]
fn every_end_of_an_office_start_is_retried() {
    assert!(office_run_of(SHORT).is_retried(CHECK_PERIOD));
    assert!(office_run_of(LONG).is_retried(CHECK_PERIOD));
}

#[test]
fn a_start_of_someone_else_that_fails_in_the_check_period_is_theirs() {
    assert!(!run_of(SHORT).is_retried(CHECK_PERIOD));
    assert!(run_of(LONG).is_retried(CHECK_PERIOD));
}

#[test]
fn a_hold_at_the_end_keeps_the_office_from_a_retry() {
    assert!(!held_from(office_run_of(SHORT), 0).is_retried(CHECK_PERIOD));
    assert!(!held_from(run_of(LONG), 0).is_retried(CHECK_PERIOD));
}

/// The hold of a give-up follows the end, and may be stored before the end is
/// told.
#[test]
fn a_hold_that_came_with_the_end_does_not_make_the_end_loud() {
    assert!(held_from(office_run_of(SHORT), SHORT).is_retried(CHECK_PERIOD));
    assert!(held_from(office_run_of(SHORT), SHORT + 50).is_retried(CHECK_PERIOD));
}

fn session_from(started_at: i64) -> Session {
    Session::begin(
        SessionId::generate(),
        AgentId::generate(),
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(started_at),
    )
}

/// The person's continue ended at once, and its fallback already runs when the
/// end is told: the end is the one of the continue.
#[test]
fn the_judged_run_is_the_newest_one_that_has_ended() {
    let at = Timestamp::from_unix_millis;
    let mut older = session_from(STARTED - LONG);
    older.end(ExitResult::Code(0), at(STARTED - SHORT));
    let mut continued = session_from(STARTED);
    continued.end(ExitResult::Code(1), at(STARTED + SHORT));
    let fallback = session_from(STARTED + SHORT + 1);

    assert_eq!(
        newest_ended(&[fallback.clone(), continued, older]),
        Some((at(STARTED), at(STARTED + SHORT)))
    );
    assert_eq!(newest_ended(&[fallback]), None);
}

#[test]
fn only_a_session_inside_the_office_start_is_its_own() {
    let starts = OfficeStarts::default();
    let agent_id = AgentId::generate();
    let at = Timestamp::from_unix_millis;
    assert!(!starts.holds(agent_id, at(STARTED)));

    starts.begin(agent_id, at(STARTED));
    assert!(!starts.holds(agent_id, at(STARTED - 1)));
    assert!(starts.holds(agent_id, at(STARTED + LONG)));

    starts.answered(agent_id, at(STARTED + SHORT));
    assert!(starts.holds(agent_id, at(STARTED + SHORT)));
    assert!(!starts.holds(agent_id, at(STARTED + SHORT + 1)));

    starts.begin(agent_id, at(STARTED + LONG));
    assert!(
        starts.holds(agent_id, at(STARTED)),
        "the continue before it"
    );
    assert!(!starts.holds(agent_id, at(STARTED + LONG - 1)));
}
