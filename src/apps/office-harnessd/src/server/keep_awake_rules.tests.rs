// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{KeepAwakeRow, SessionId};
use kernel::Timestamp;

use super::*;

const START: i64 = 1_000_000;
const SECOND: i64 = 1_000;
const MINUTE: i64 = 60 * SECOND;

fn timing() -> Timing {
    Timing {
        waits: [
            Duration::from_secs(10),
            Duration::from_secs(60),
            Duration::from_secs(300),
        ],
        healthy_run: Duration::from_secs(600),
        check_period: Duration::from_secs(20),
    }
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn input(status: AgentStatus, now: i64) -> Input {
    Input {
        status,
        keep_awake: true,
        is_archived: false,
        hold: None,
        row: KeepAwakeRow::default(),
        is_start_pass: false,
        latest_session: None,
        latest_session_started_at: None,
        last_end_at: None,
        may_still_run: false,
        now: at(now),
    }
}

fn start_pass(status: AgentStatus) -> Input {
    Input {
        is_start_pass: true,
        ..input(status, START)
    }
}

fn kind_of(outcome: &Outcome) -> StateKind {
    outcome.state.as_ref().expect("a state").kind
}

const CONTINUE_AT_SERVER_START: Action = Action::Start {
    kind: StartKind::Continue,
    reason: StartReason::ServerStart,
};
const CONTINUE_AFTER_AN_END: Action = Action::Start {
    kind: StartKind::Continue,
    reason: StartReason::EndedByItself,
};

/// Drives the rule tick by tick, as the loop does, with the row and the
/// memory that each tick hands to the next.
struct Run {
    row: KeepAwakeRow,
    memory: Memory,
    starts: Vec<i64>,
    gave_up_at: Option<i64>,
}

impl Run {
    fn new() -> Self {
        Self {
            row: KeepAwakeRow::default(),
            memory: Memory::default(),
            starts: Vec::new(),
            gave_up_at: None,
        }
    }

    fn tick(&mut self, status: AgentStatus, now: i64) -> Outcome {
        // Giving up holds the CEO, as the loop does through the hold service.
        let hold = self.row.gave_up.then(|| HoldCover::Agent {
            reason: Some(GAVE_UP_REASON.to_owned()),
            is_by_office: true,
        });
        let ticked = Input {
            row: self.row,
            hold,
            ..input(status, now)
        };
        let outcome = decide(&ticked, &self.memory, &timing());
        self.row = outcome.row;
        self.memory = outcome.memory.clone();
        match outcome.action {
            Action::Start { .. } => self.starts.push(now),
            Action::GiveUp => self.gave_up_at = Some(now),
            Action::Nothing | Action::WarnLeftover => {}
        }
        outcome
    }

    /// Ticks every second from `from` to `to` with one status.
    fn hold_status(&mut self, status: AgentStatus, from: i64, to: i64) {
        let mut now = from;
        while now <= to {
            self.tick(status, now);
            now += SECOND;
        }
    }
}

#[test]
fn the_start_pass_continues_an_interrupted_ceo_with_the_server_start_reason() {
    let outcome = decide(
        &start_pass(AgentStatus::Interrupted),
        &Memory::default(),
        &timing(),
    );

    assert_eq!(outcome.action, CONTINUE_AT_SERVER_START);
    assert_eq!(kind_of(&outcome), StateKind::Starting);
    assert_eq!(outcome.row.last_start_at, Some(at(START)));
}

#[test]
fn the_start_pass_wakes_an_asleep_ceo() {
    let outcome = decide(
        &start_pass(AgentStatus::Asleep),
        &Memory::default(),
        &timing(),
    );

    assert_eq!(
        outcome.action,
        Action::Start {
            kind: StartKind::Wake,
            reason: StartReason::ServerStart,
        }
    );
}

#[test]
fn the_start_pass_starts_a_ceo_whose_keep_awake_start_waited_and_keeps_its_count() {
    for status in [AgentStatus::Exited, AgentStatus::Failed] {
        let waited = Input {
            row: KeepAwakeRow {
                short_runs: 1,
                last_start_at: Some(at(START - 2 * MINUTE)),
                gave_up: false,
                is_in_flight: false,
            },
            ..start_pass(status)
        };

        let outcome = decide(&waited, &Memory::default(), &timing());

        assert_eq!(outcome.action, CONTINUE_AT_SERVER_START, "{status:?}");
        assert_eq!(outcome.row.short_runs, 1, "{status:?}");
    }
}

#[test]
fn a_stopped_ceo_is_stopped_by_the_person_and_never_started() {
    for is_start_pass in [true, false] {
        let stopped = Input {
            is_start_pass,
            ..input(AgentStatus::Stopped, START)
        };

        let outcome = decide(&stopped, &Memory::default(), &timing());

        assert_eq!(outcome.action, Action::Nothing);
        assert_eq!(kind_of(&outcome), StateKind::StoppedByPerson);
    }
}

#[test]
fn an_archived_ceo_shows_no_state_and_is_never_started() {
    let archived = Input {
        is_archived: true,
        ..start_pass(AgentStatus::Interrupted)
    };

    let outcome = decide(&archived, &Memory::default(), &timing());

    assert_eq!(outcome.action, Action::Nothing);
    assert_eq!(outcome.state, None);
}

#[test]
fn the_office_hold_and_an_agent_hold_keep_the_due_start_until_the_release() {
    let covers = [
        (
            HoldCover::Office {
                reason: Some("night".to_owned()),
            },
            StateKind::OfficeHeld,
        ),
        (
            HoldCover::Agent {
                reason: Some("check".to_owned()),
                is_by_office: false,
            },
            StateKind::Held,
        ),
    ];
    for (cover, kind) in covers {
        let held = Input {
            hold: Some(cover.clone()),
            ..start_pass(AgentStatus::Interrupted)
        };
        let outcome = decide(&held, &Memory::default(), &timing());
        assert_eq!(outcome.action, Action::Nothing, "{cover:?}");
        assert_eq!(kind_of(&outcome), kind, "{cover:?}");
        assert!(
            outcome
                .state
                .as_ref()
                .expect("a state")
                .hold_reason
                .is_some()
        );

        let released = input(AgentStatus::Interrupted, START + SECOND);
        let after = decide(&released, &outcome.memory, &timing());

        assert_eq!(after.action, CONTINUE_AT_SERVER_START, "{cover:?}");
    }
}

#[test]
fn a_leftover_process_warns_once_and_starts_nothing() {
    let leftover = Input {
        may_still_run: true,
        ..start_pass(AgentStatus::Interrupted)
    };

    let first = decide(&leftover, &Memory::default(), &timing());
    let later = decide(
        &input(AgentStatus::Interrupted, START + MINUTE),
        &first.memory,
        &timing(),
    );

    assert_eq!(first.action, Action::WarnLeftover);
    assert_eq!(kind_of(&first), StateKind::MayStillRun);
    assert_eq!(later.action, Action::Nothing);
    assert_eq!(kind_of(&later), StateKind::MayStillRun);
}

/// SC-002: a command that runs for 1 minute gets exactly 3 starts, after
/// 10 seconds, 60 seconds, and 5 minutes, and then the office gives up.
#[test]
fn three_short_runs_get_three_starts_after_the_three_waits_and_then_none() {
    let mut run = Run::new();
    run.tick(AgentStatus::Working, START);
    let mut ended = START + MINUTE;

    for expected_wait in [10 * SECOND, 60 * SECOND, 300 * SECOND] {
        run.hold_status(AgentStatus::Exited, ended, ended + expected_wait);
        let started = *run.starts.last().expect("a start");
        assert_eq!(started, ended + expected_wait);
        run.hold_status(AgentStatus::Working, started + SECOND, started + MINUTE);
        ended = started + MINUTE + SECOND;
    }
    run.hold_status(AgentStatus::Exited, ended, ended + 30 * MINUTE);

    assert_eq!(run.starts.len(), 3);
    assert_eq!(run.gave_up_at, Some(ended));
    assert!(run.row.gave_up);
}

#[test]
fn the_wait_shows_the_next_start_time_and_the_count() {
    let mut run = Run::new();
    run.tick(AgentStatus::Working, START);

    let outcome = run.tick(AgentStatus::Exited, START + MINUTE);

    let state = outcome.state.expect("a state");
    assert_eq!(state.kind, StateKind::RetryWait);
    assert_eq!(state.next_start_at, Some(at(START + MINUTE + 10 * SECOND)));
    assert_eq!(state.short_runs, 0);
}

#[test]
fn a_run_longer_than_the_healthy_time_starts_the_count_again() {
    let mut run = Run::new();
    run.row = KeepAwakeRow {
        short_runs: 2,
        last_start_at: Some(at(START)),
        gave_up: false,
        is_in_flight: false,
    };
    run.memory = Memory {
        last_status: Some(AgentStatus::Exited),
        pending_since: Some(at(START)),
        ..Memory::default()
    };

    run.tick(AgentStatus::Working, START + SECOND);
    run.tick(AgentStatus::Working, START + 11 * MINUTE);
    let outcome = run.tick(AgentStatus::Exited, START + 12 * MINUTE);

    assert_eq!(outcome.row.short_runs, 0);
    let state = outcome.state.expect("a state");
    assert_eq!(
        state.next_start_at,
        Some(at(START + 12 * MINUTE + 10 * SECOND))
    );
}

/// SC-012: a server stop within the healthy time of a keep-awake start is a
/// short run; the third one gives up at the next start pass.
#[test]
fn server_stops_soon_after_keep_awake_starts_count_and_the_third_gives_up() {
    let mut row = KeepAwakeRow::default();
    let mut actions = Vec::new();
    for pass in 0..4 {
        let now = START + pass * 10 * MINUTE;
        let restarted = Input {
            row,
            last_end_at: Some(at(now - 8 * MINUTE)),
            ..Input {
                is_start_pass: true,
                ..input(AgentStatus::Interrupted, now)
            }
        };
        let outcome = decide(&restarted, &Memory::default(), &timing());
        row = outcome.row;
        actions.push(outcome.action);
    }

    assert_eq!(
        actions,
        vec![
            CONTINUE_AT_SERVER_START,
            CONTINUE_AT_SERVER_START,
            CONTINUE_AT_SERVER_START,
            Action::GiveUp,
        ]
    );
    assert!(row.gave_up);
}

#[test]
fn a_start_that_never_runs_within_the_check_period_counts_as_a_short_run() {
    let mut run = Run::new();
    run.tick(AgentStatus::Working, START);
    run.hold_status(AgentStatus::Exited, START + SECOND, START + 11 * SECOND);
    assert_eq!(run.starts.len(), 1);

    let still = run.tick(AgentStatus::Failed, START + 20 * SECOND);
    let counted = run.tick(AgentStatus::Failed, START + 32 * SECOND);

    assert_eq!(kind_of(&still), StateKind::Starting);
    assert_eq!(counted.row.short_runs, 1);
    assert_eq!(kind_of(&counted), StateKind::RetryWait);
}

#[test]
fn a_start_by_the_person_after_short_runs_starts_the_count_again() {
    let mut run = Run::new();
    run.row = KeepAwakeRow {
        short_runs: 2,
        last_start_at: Some(at(START)),
        gave_up: false,
        is_in_flight: false,
    };
    run.memory = Memory {
        last_status: Some(AgentStatus::Exited),
        next_start_at: Some(at(START + 10 * MINUTE)),
        ..Memory::default()
    };

    let outcome = run.tick(AgentStatus::Working, START + MINUTE);

    assert_eq!(outcome.row, KeepAwakeRow::default());
    assert_eq!(kind_of(&outcome), StateKind::Awake);
}

#[test]
fn the_resume_hold_after_a_keep_awake_start_gives_up_without_more_starts() {
    let mut run = Run::new();
    run.tick(AgentStatus::Working, START);
    run.hold_status(AgentStatus::Exited, START + SECOND, START + 11 * SECOND);
    let held = Input {
        row: run.row,
        hold: Some(HoldCover::Agent {
            reason: Some("failed twice".to_owned()),
            is_by_office: true,
        }),
        ..input(AgentStatus::Failed, START + 12 * SECOND)
    };

    let outcome = decide(&held, &run.memory, &timing());

    assert_eq!(outcome.action, Action::GiveUp);
    assert!(outcome.row.gave_up);
}

/// FR-005: the resume hold comes before the third short run, so the CEO shows
/// that hold with its reason, at once and on every later tick.
#[test]
fn a_ceo_under_the_resume_hold_shows_the_hold_and_not_three_short_runs() {
    let mut run = Run::new();
    run.tick(AgentStatus::Working, START);
    run.hold_status(AgentStatus::Exited, START + SECOND, START + 11 * SECOND);
    let held = Input {
        row: run.row,
        hold: Some(HoldCover::Agent {
            reason: Some("failed twice".to_owned()),
            is_by_office: true,
        }),
        ..input(AgentStatus::Failed, START + 12 * SECOND)
    };

    let first = decide(&held, &run.memory, &timing());
    let later = Input {
        row: first.row,
        now: at(START + 13 * SECOND),
        ..held
    };
    let second = decide(&later, &first.memory, &timing());

    for outcome in [first, second] {
        let state = outcome.state.expect("a state");
        assert_eq!(state.kind, StateKind::Held);
        assert_eq!(state.hold_reason.as_deref(), Some("failed twice"));
        assert!(outcome.row.gave_up);
    }
}

#[test]
fn after_giving_up_the_release_of_the_hold_starts_again_from_zero() {
    let gave_up = KeepAwakeRow {
        short_runs: 3,
        last_start_at: Some(at(START)),
        gave_up: true,
        is_in_flight: false,
    };
    let held = Input {
        row: gave_up,
        hold: Some(HoldCover::Agent {
            reason: Some(GAVE_UP_REASON.to_owned()),
            is_by_office: true,
        }),
        ..input(AgentStatus::Exited, START + MINUTE)
    };
    let memory = Memory {
        last_status: Some(AgentStatus::Exited),
        ..Memory::default()
    };

    let still = decide(&held, &memory, &timing());
    let released = decide(
        &Input {
            hold: None,
            ..held.clone()
        },
        &still.memory,
        &timing(),
    );

    assert_eq!(still.action, Action::Nothing);
    assert_eq!(kind_of(&still), StateKind::GaveUp);
    assert_eq!(released.action, CONTINUE_AFTER_AN_END);
    assert_eq!(released.row.short_runs, 0);
    assert!(!released.row.gave_up);
}

const NOT_RUNNING: [AgentStatus; 3] = [
    AgentStatus::Interrupted,
    AgentStatus::Exited,
    AgentStatus::Failed,
];

/// FR-002: the switch turned on, which the loop saw turned off, starts the CEO.
#[test]
fn a_switch_turned_on_after_the_loop_saw_it_off_starts_the_ceo_at_once() {
    for status in NOT_RUNNING {
        let switched_off = Input {
            keep_awake: false,
            ..input(status, START)
        };
        let off = decide(&switched_off, &Memory::default(), &timing());

        let on = decide(&input(status, START + SECOND), &off.memory, &timing());

        assert_eq!(off.action, Action::Nothing, "{status:?}");
        assert_eq!(on.action, CONTINUE_AT_SERVER_START, "{status:?}");
    }
}

/// A CEO that the loop never saw (one that just got the role) is no switch
/// change, even with a session.
#[test]
fn a_ceo_with_no_memory_is_not_started_without_a_switch_change() {
    for status in NOT_RUNNING {
        let with_session = Input {
            latest_session: Some(new_session()),
            ..input(status, START)
        };
        let outcome = decide(&with_session, &Memory::default(), &timing());

        assert_eq!(outcome.action, Action::Nothing, "{status:?}");
        assert_eq!(outcome.memory.next_start_at, None, "{status:?}");
    }
}

fn exited_with_a_session_from(started_at: i64) -> Input {
    Input {
        latest_session: Some(new_session()),
        latest_session_started_at: Some(at(started_at)),
        ..input(AgentStatus::Exited, START)
    }
}

/// FR-003: a CEO that was made, started, and ended between two rounds had an
/// unexpected end, although the loop never saw it run.
#[test]
fn a_new_ceo_that_ended_between_two_rounds_is_started_after_the_first_wait() {
    let ended = exited_with_a_session_from(START - 500);

    let memory = Memory::of_first_meeting(&ended, Some(at(START - SECOND)));
    let outcome = decide(&ended, &memory, &timing());

    assert_eq!(kind_of(&outcome), StateKind::RetryWait);
    assert_eq!(outcome.memory.next_start_at, Some(at(START + 10 * SECOND)));
    assert_eq!(outcome.memory.next_reason, StartReason::EndedByItself);
}

#[test]
fn a_first_meeting_with_an_older_session_or_before_any_round_counts_no_end() {
    let ended = exited_with_a_session_from(START - MINUTE);

    for last_round_at in [Some(at(START - SECOND)), None] {
        let memory = Memory::of_first_meeting(&ended, last_round_at);

        assert_eq!(memory, Memory::default());
    }
}

/// The loop reads the status before the session, so a start between the two
/// shows the new session with the status `stopped`. Its end must still count.
#[test]
fn an_end_counts_when_the_start_came_between_the_reads_of_a_stopped_ceo() {
    let ended = exited_with_a_session_from(START);
    let read_during_the_start = Input {
        status: AgentStatus::Stopped,
        ..ended.clone()
    };

    let stopped = decide(&read_during_the_start, &Memory::default(), &timing());
    let outcome = decide(&ended, &stopped.memory, &timing());

    assert_eq!(kind_of(&stopped), StateKind::StoppedByPerson);
    assert_eq!(kind_of(&outcome), StateKind::RetryWait);
}

#[test]
fn a_restored_archived_ceo_is_not_started_at_once() {
    for status in NOT_RUNNING {
        let archived = Input {
            is_archived: true,
            ..input(status, START)
        };
        let while_archived = decide(&archived, &Memory::default(), &timing());

        let restored = decide(
            &input(status, START + SECOND),
            &while_archived.memory,
            &timing(),
        );

        assert_eq!(while_archived.state, None, "{status:?}");
        assert_eq!(restored.action, Action::Nothing, "{status:?}");
    }
}

/// B3: a server stop marks the CEO interrupted before the loop stops. The
/// start pass of the next server start counts that end, so the loop must not.
#[test]
fn an_interrupted_status_outside_the_start_pass_is_never_an_end() {
    let mut run = Run::new();
    run.row = KeepAwakeRow {
        last_start_at: Some(at(START)),
        is_in_flight: true,
        ..KeepAwakeRow::default()
    };
    run.memory = Memory {
        last_status: Some(AgentStatus::Working),
        is_own_run: true,
        ..Memory::default()
    };

    run.hold_status(AgentStatus::Interrupted, START + 5 * SECOND, START + MINUTE);

    assert_eq!(run.starts.len(), 0);
    assert_eq!(run.gave_up_at, None);
    assert_eq!(run.row.short_runs, 0);
    assert!(run.row.is_in_flight);
    assert_eq!(run.memory.next_start_at, None);
}

/// B4: a keep-awake start that ended by itself just before the server stop
/// is counted at the start pass from its end and its start time.
#[test]
fn the_start_pass_counts_an_end_by_itself_that_the_loop_did_not_count() {
    for status in [AgentStatus::Exited, AgentStatus::Failed] {
        let ended = Input {
            row: KeepAwakeRow {
                short_runs: 1,
                last_start_at: Some(at(START - MINUTE)),
                gave_up: false,
                is_in_flight: true,
            },
            last_end_at: Some(at(START - MINUTE + 5 * SECOND)),
            ..start_pass(status)
        };

        let outcome = decide(&ended, &Memory::default(), &timing());

        assert_eq!(outcome.action, CONTINUE_AT_SERVER_START, "{status:?}");
        assert_eq!(outcome.row.short_runs, 2, "{status:?}");
        assert!(outcome.row.is_in_flight, "the new start is in flight");
    }
}

#[test]
fn the_start_pass_gives_up_when_an_uncounted_end_is_the_third_short_run() {
    let ended = Input {
        row: KeepAwakeRow {
            short_runs: 2,
            last_start_at: Some(at(START - MINUTE)),
            gave_up: false,
            is_in_flight: true,
        },
        last_end_at: Some(at(START - MINUTE + 5 * SECOND)),
        ..start_pass(AgentStatus::Failed)
    };

    let outcome = decide(&ended, &Memory::default(), &timing());

    assert_eq!(outcome.action, Action::GiveUp);
    assert!(outcome.row.gave_up);
    assert!(!outcome.row.is_in_flight);
}

#[test]
fn the_start_pass_takes_a_healthy_uncounted_run_as_the_end_of_the_count() {
    let ended = Input {
        row: KeepAwakeRow {
            short_runs: 2,
            last_start_at: Some(at(START - 20 * MINUTE)),
            gave_up: false,
            is_in_flight: true,
        },
        last_end_at: Some(at(START - MINUTE)),
        ..start_pass(AgentStatus::Interrupted)
    };

    let outcome = decide(&ended, &Memory::default(), &timing());

    assert_eq!(outcome.action, CONTINUE_AT_SERVER_START);
    assert_eq!(outcome.row.short_runs, 0);
}

#[test]
fn a_start_is_in_flight_until_the_loop_counts_its_end() {
    let mut run = Run::new();
    run.tick(AgentStatus::Working, START);
    run.hold_status(AgentStatus::Exited, START + SECOND, START + 11 * SECOND);
    assert!(run.row.is_in_flight);
    run.hold_status(
        AgentStatus::Working,
        START + 12 * SECOND,
        START + 13 * SECOND,
    );
    assert!(run.row.is_in_flight);

    run.tick(AgentStatus::Exited, START + 14 * SECOND + 40 * SECOND);

    assert!(!run.row.is_in_flight);
}

fn new_session() -> SessionId {
    SessionId::generate()
}

/// B5: the person's start that fails within one tick leaves the status
/// `exited` before and after, so only the new session shows it.
#[test]
fn a_start_of_the_person_that_failed_within_a_tick_is_an_end_that_is_not_short() {
    let earlier = Some(new_session());
    let memory = Memory {
        last_status: Some(AgentStatus::Exited),
        session: earlier,
        ..Memory::default()
    };
    let ticked = Input {
        row: KeepAwakeRow {
            short_runs: 2,
            last_start_at: Some(at(START - 30 * MINUTE)),
            ..KeepAwakeRow::default()
        },
        latest_session: Some(new_session()),
        ..input(AgentStatus::Exited, START)
    };

    let outcome = decide(&ticked, &memory, &timing());

    assert_eq!(outcome.row, KeepAwakeRow::default());
    assert_eq!(outcome.action, Action::Nothing);
    let state = outcome.state.expect("a state");
    assert_eq!(state.kind, StateKind::RetryWait);
    assert_eq!(state.next_start_at, Some(at(START + 10 * SECOND)));
}

#[test]
fn a_running_session_that_the_loop_did_not_start_is_a_start_of_someone_else() {
    let memory = Memory {
        last_status: Some(AgentStatus::Working),
        session: Some(new_session()),
        is_own_run: true,
        ..Memory::default()
    };
    let ticked = Input {
        row: KeepAwakeRow {
            short_runs: 2,
            last_start_at: Some(at(START - 30 * MINUTE)),
            ..KeepAwakeRow::default()
        },
        latest_session: Some(new_session()),
        ..input(AgentStatus::Working, START)
    };

    let outcome = decide(&ticked, &memory, &timing());

    assert_eq!(outcome.row, KeepAwakeRow::default());
    assert!(!outcome.memory.is_own_run);
}

/// N2: the fallback of 0013 starts a second session inside the check period
/// of the office's own start.
#[test]
fn the_fallback_session_of_the_office_is_not_a_start_of_someone_else() {
    let own_row = KeepAwakeRow {
        short_runs: 1,
        last_start_at: Some(at(START)),
        is_in_flight: true,
        ..KeepAwakeRow::default()
    };
    let first = Some(new_session());
    let memory = Memory {
        last_status: Some(AgentStatus::Working),
        session: first,
        is_own_run: true,
        ..Memory::default()
    };
    let fallback = Input {
        row: own_row,
        latest_session: Some(new_session()),
        ..input(AgentStatus::Working, START + 25 * SECOND)
    };
    let ended = Input {
        row: own_row,
        latest_session: first,
        ..input(AgentStatus::Exited, START + 25 * SECOND)
    };

    let running = decide(&fallback, &memory, &timing());
    let waiting = decide(&ended, &memory, &timing());

    assert_eq!(running.row.short_runs, 1);
    assert!(running.memory.is_own_run);
    assert_eq!(
        waiting.row.short_runs, 1,
        "no end is counted before the fallback"
    );
    assert_eq!(waiting.memory.last_status, Some(AgentStatus::Working));
}

/// N8: the person's start under the give-up hold starts the count again.
#[test]
fn a_start_by_the_person_under_the_give_up_hold_starts_the_count_again() {
    let memory = Memory {
        last_status: Some(AgentStatus::Exited),
        ..Memory::default()
    };
    let started = Input {
        row: KeepAwakeRow {
            short_runs: 3,
            last_start_at: Some(at(START - 30 * MINUTE)),
            gave_up: true,
            is_in_flight: false,
        },
        hold: Some(HoldCover::Agent {
            reason: Some(GAVE_UP_REASON.to_owned()),
            is_by_office: true,
        }),
        ..input(AgentStatus::Working, START)
    };

    let outcome = decide(&started, &memory, &timing());

    assert_eq!(outcome.row, KeepAwakeRow::default());
    assert_eq!(kind_of(&outcome), StateKind::Awake);
}

#[test]
fn a_running_ceo_is_awake_or_starting() {
    let working = decide(
        &input(AgentStatus::Working, START),
        &Memory::default(),
        &timing(),
    );
    let starting = decide(
        &input(AgentStatus::Starting, START),
        &Memory::default(),
        &timing(),
    );

    assert_eq!(kind_of(&working), StateKind::Awake);
    assert_eq!(kind_of(&starting), StateKind::Starting);
    assert_eq!(working.action, Action::Nothing);
}

#[test]
fn each_reason_has_its_record_text() {
    assert_eq!(
        StartReason::ServerStart.detail(),
        "kept awake: server start"
    );
    assert_eq!(
        StartReason::EndedByItself.detail(),
        "kept awake: the CLI ended by itself"
    );
    assert_eq!(
        GAVE_UP_REASON,
        "kept awake: stopped trying after 3 short runs"
    );
}

/// N7: the give-up is stored before its hold is written, so a gave-up row
/// with no hold that the loop ever saw is a failed hold write, not a release.
#[test]
fn a_give_up_whose_hold_was_never_seen_is_not_a_release() {
    let gave_up = Input {
        row: KeepAwakeRow {
            short_runs: 3,
            last_start_at: Some(at(START)),
            gave_up: true,
            is_in_flight: false,
        },
        ..input(AgentStatus::Exited, START + MINUTE)
    };
    let memory = Memory {
        last_status: Some(AgentStatus::Exited),
        ..Memory::default()
    };

    let outcome = decide(&gave_up, &memory, &timing());

    assert_eq!(outcome.action, Action::Nothing);
    assert!(outcome.row.gave_up);
    assert_eq!(kind_of(&outcome), StateKind::GaveUp);
    assert!(!outcome.memory.saw_give_up_hold);
}

/// The person turned the switch off while the give-up hold covered the CEO,
/// released the hold, and turned the switch on: that switch-on starts the
/// CEO (FR-002), although the loop no longer knows about the hold.
#[test]
fn a_switch_turned_on_after_a_give_up_starts_the_ceo_when_no_hold_covers_it() {
    let gave_up = Input {
        row: KeepAwakeRow {
            short_runs: 3,
            last_start_at: Some(at(START)),
            gave_up: true,
            is_in_flight: false,
        },
        ..input(AgentStatus::Exited, START + MINUTE)
    };
    let memory = Memory {
        last_status: Some(AgentStatus::Exited),
        switch_was_off: true,
        ..Memory::default()
    };

    let outcome = decide(&gave_up, &memory, &timing());

    assert!(matches!(outcome.action, Action::Start { .. }));
    assert!(!outcome.row.gave_up);
    assert_eq!(outcome.row.short_runs, 0);
}

/// B3 for `asleep`: a CEO that fell asleep after it ran is not an end by
/// itself.
#[test]
fn an_asleep_status_after_a_running_status_is_never_an_end() {
    let mut run = Run::new();
    run.row = KeepAwakeRow {
        last_start_at: Some(at(START)),
        is_in_flight: true,
        ..KeepAwakeRow::default()
    };
    run.memory = Memory {
        last_status: Some(AgentStatus::Working),
        is_own_run: true,
        ..Memory::default()
    };

    run.hold_status(AgentStatus::Asleep, START + 5 * SECOND, START + MINUTE);

    assert_eq!(run.starts.len(), 0);
    assert_eq!(run.row.short_runs, 0);
    assert_eq!(run.memory.next_start_at, None);
}
