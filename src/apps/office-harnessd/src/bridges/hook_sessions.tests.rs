// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn agent() -> AgentId {
    AgentId::from_u128(1)
}

fn run() -> RunId {
    RunId(1)
}

fn sessions() -> HookSessions {
    let sessions = HookSessions::new(WaitTracker::default());
    sessions.session_started(agent(), Some(run()), None);
    sessions
}

fn report(kind: HookEventKind) -> HookReport {
    HookReport {
        agent_id: agent(),
        session: "s".to_owned(),
        kind,
        from_helper: false,
        session_title: None,
    }
}

fn apply(sessions: &HookSessions, kind: HookEventKind) -> ReportOutcome {
    sessions
        .apply_report(&report(kind), run())
        .expect("outcome")
}

#[test]
fn a_session_is_estimated_until_its_first_report() {
    let sessions = sessions();
    assert_eq!(
        sessions.state(agent()).expect("state").source,
        StatusSource::Estimated
    );
    assert_eq!(
        sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod),
        TerminalVerdict::Pass
    );
    apply(&sessions, HookEventKind::TurnStarted);
    assert_eq!(
        sessions.state(agent()).expect("state").source,
        StatusSource::Exact
    );
}

#[test]
fn a_turn_works_from_its_start_to_its_stop() {
    let sessions = sessions();
    let started = apply(&sessions, HookEventKind::TurnStarted);
    assert_eq!(started.status_event, StatusEvent::Output);
    assert_eq!(started.detail, None);
    let stopped = apply(&sessions, HookEventKind::TurnStopped);
    assert_eq!(stopped.status_event, StatusEvent::QuietPeriodElapsed);
    assert_eq!(stopped.detail, Some(DETAIL_TURN_STOPPED));
}

#[test]
fn a_failed_turn_waits_with_its_own_word() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    let failed = apply(&sessions, HookEventKind::TurnFailed);
    assert_eq!(failed.status_event, StatusEvent::QuietPeriodElapsed);
    assert_eq!(failed.detail, Some(DETAIL_TURN_FAILED));
}

#[test]
fn a_permission_ask_waits_inside_an_open_turn_and_ends_with_the_next_report() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    let asked = apply(&sessions, HookEventKind::PermissionAsked);
    assert_eq!(asked.status_event, StatusEvent::QuietPeriodElapsed);
    assert_eq!(asked.detail, Some(DETAIL_PERMISSION_ASKED));
    assert!(asked.ask_opened);
    assert!(sessions.ask_open(agent()));
    assert!(sessions.blocks_typing(agent()));
    let compacted = apply(&sessions, HookEventKind::CompactionStarted);
    assert_eq!(compacted.status_event, StatusEvent::Output);
    assert!(!sessions.ask_open(agent()));
}

#[test]
fn a_person_input_ends_an_open_ask_and_the_turn_goes_on() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    apply(&sessions, HookEventKind::PermissionAsked);
    assert_eq!(sessions.input_ends_ask(agent()), Some(StatusEvent::Output));
    assert!(!sessions.ask_open(agent()));
    assert_eq!(
        sessions.input_ends_ask(agent()),
        None,
        "only an open ask ends"
    );
}

#[test]
fn a_compaction_keeps_the_agent_working_and_a_stop_inside_it_does_not_end_the_work() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    apply(&sessions, HookEventKind::CompactionStarted);
    assert!(sessions.blocks_typing(agent()));
    let stopped = apply(&sessions, HookEventKind::TurnStopped);
    assert_eq!(
        stopped.status_event,
        StatusEvent::Output,
        "compaction still runs"
    );
    let ended = apply(&sessions, HookEventKind::CompactionEnded);
    assert_eq!(ended.status_event, StatusEvent::QuietPeriodElapsed);
    assert_eq!(ended.detail, Some(DETAIL_TURN_STOPPED));
    assert!(!sessions.blocks_typing(agent()));
}

#[test]
fn a_manual_compaction_with_no_turn_works_then_waits() {
    let sessions = sessions();
    assert_eq!(
        apply(&sessions, HookEventKind::CompactionStarted).status_event,
        StatusEvent::Output
    );
    assert_eq!(
        apply(&sessions, HookEventKind::CompactionEnded).status_event,
        StatusEvent::QuietPeriodElapsed
    );
}

#[test]
fn output_and_the_quiet_period_do_not_decide_in_an_exact_session() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    apply(&sessions, HookEventKind::TurnStopped);
    for event in [TerminalEvent::OutputResumed, TerminalEvent::QuietPeriod] {
        assert_eq!(
            sessions.judge_terminal_event(agent(), event),
            TerminalVerdict::Drop
        );
    }
    for event in [TerminalEvent::FirstOutput, TerminalEvent::Bell] {
        assert_eq!(
            sessions.judge_terminal_event(agent(), event),
            TerminalVerdict::Pass
        );
    }
}

#[test]
fn a_silent_open_turn_turns_the_session_late_and_the_next_report_makes_it_exact() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    assert_eq!(
        sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod),
        TerminalVerdict::Pass
    );
    let state = sessions.state(agent()).expect("state");
    assert_eq!(state.source, StatusSource::Late);
    assert_eq!(state.reason.as_deref(), Some(STALLED_TURN_REASON));
    assert_eq!(
        sessions.judge_terminal_event(agent(), TerminalEvent::OutputResumed),
        TerminalVerdict::Pass,
        "a late session follows the quiet period"
    );
    apply(&sessions, HookEventKind::TurnStarted);
    assert_eq!(
        sessions.state(agent()).expect("state").source,
        StatusSource::Exact
    );
}

#[test]
fn a_silent_open_ask_is_not_a_stalled_turn_but_a_silent_compaction_is() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    apply(&sessions, HookEventKind::PermissionAsked);
    assert_eq!(
        sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod),
        TerminalVerdict::Drop
    );
    apply(&sessions, HookEventKind::CompactionStarted);
    assert_eq!(
        sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod),
        TerminalVerdict::Pass,
        "the CLI draws a moving indicator while it compacts"
    );
}

fn counting_sessions() -> HookSessions {
    let sessions = HookSessions::new(WaitTracker::default());
    sessions.session_started_on(
        agent(),
        Some(run()),
        SessionStart {
            channel: StatusChannel::Hooks {
                helper_asks: HelperAsks::Counted,
            },
            reason: None,
            note: None,
        },
    );
    sessions
}

fn helper_report(kind: HookEventKind) -> HookReport {
    HookReport {
        from_helper: true,
        ..report(kind)
    }
}

#[test]
fn a_helper_ask_opens_an_ask_of_a_run_that_counts_helper_asks() {
    let sessions = counting_sessions();
    apply(&sessions, HookEventKind::TurnStarted);

    let asked = sessions
        .apply_report(&helper_report(HookEventKind::PermissionAsked), run())
        .expect("outcome");

    assert!(asked.ask_opened);
    assert_eq!(asked.detail, Some(DETAIL_PERMISSION_ASKED));
    assert!(sessions.ask_open(agent()));
}

#[test]
fn every_other_helper_report_changes_nothing_in_a_run_that_counts_helper_asks() {
    let sessions = counting_sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    let before = sessions.state(agent());
    for kind in [
        HookEventKind::TurnStopped,
        HookEventKind::TurnFailed,
        HookEventKind::TurnStarted,
        HookEventKind::CompactionStarted,
        HookEventKind::CompactionEnded,
    ] {
        assert_eq!(sessions.apply_report(&helper_report(kind), run()), None);
    }
    assert_eq!(sessions.state(agent()), before);
}

#[test]
fn a_helper_ask_changes_nothing_in_a_run_that_ignores_helper_asks() {
    for channel in [
        StatusChannel::None,
        StatusChannel::Hooks {
            helper_asks: HelperAsks::Ignored,
        },
    ] {
        let sessions = HookSessions::new(WaitTracker::default());
        sessions.session_started_on(
            agent(),
            Some(run()),
            SessionStart {
                channel,
                reason: None,
                note: None,
            },
        );
        assert_eq!(
            sessions.apply_report(&helper_report(HookEventKind::PermissionAsked), run()),
            None
        );
        assert!(!sessions.ask_open(agent()));
    }
}

#[test]
fn a_report_that_names_an_earlier_session_changes_nothing_and_the_bound_one_counts() {
    let sessions = counting_sessions();
    sessions.bind_hook_session(agent(), "run-b");
    let late = HookReport {
        session: "run-a".to_owned(),
        ..report(HookEventKind::TurnStarted)
    };
    let current = HookReport {
        session: "run-b".to_owned(),
        ..report(HookEventKind::TurnStarted)
    };

    assert_eq!(sessions.apply_report(&late, run()), None);
    assert_eq!(
        sessions.state(agent()).expect("state").source,
        StatusSource::Estimated
    );
    assert!(sessions.apply_report(&current, run()).is_some());
}

#[test]
fn a_run_without_a_bound_session_takes_the_report_of_any_session() {
    let sessions = counting_sessions();

    assert!(
        sessions
            .apply_report(&report(HookEventKind::TurnStarted), run())
            .is_some()
    );
}

#[test]
fn a_tool_or_compaction_report_of_the_main_conversation_keeps_the_ask_of_a_helper_open() {
    for kind in [
        HookEventKind::TurnStarted,
        HookEventKind::CompactionStarted,
        HookEventKind::CompactionEnded,
    ] {
        let sessions = counting_sessions();
        let _ = sessions.apply_report(&helper_report(HookEventKind::PermissionAsked), run());

        let _ = apply(&sessions, kind);

        assert!(sessions.ask_open(agent()), "{kind:?}");
        assert_eq!(
            sessions.typing_block(agent()),
            Some(TypingBlock::PermissionAsk),
            "{kind:?}"
        );
    }
}

#[test]
fn the_end_of_the_turn_closes_the_ask_of_a_helper() {
    for kind in [HookEventKind::TurnStopped, HookEventKind::TurnFailed] {
        let sessions = counting_sessions();
        let _ = sessions.apply_report(&helper_report(HookEventKind::PermissionAsked), run());

        let _ = apply(&sessions, kind);

        assert!(!sessions.ask_open(agent()), "{kind:?}");
    }
}

#[test]
fn a_person_answering_closes_the_ask_of_a_helper_and_a_later_report_finds_none() {
    let sessions = counting_sessions();
    let _ = sessions.apply_report(&helper_report(HookEventKind::PermissionAsked), run());

    assert!(sessions.input_ends_ask(agent()).is_some());
    let _ = apply(&sessions, HookEventKind::TurnStarted);

    assert!(!sessions.ask_open(agent()));
}

#[test]
fn a_new_ask_of_the_main_conversation_replaces_the_ask_of_a_helper() {
    let sessions = counting_sessions();
    let _ = sessions.apply_report(&helper_report(HookEventKind::PermissionAsked), run());
    let _ = apply(&sessions, HookEventKind::PermissionAsked);

    let _ = apply(&sessions, HookEventKind::TurnStarted);

    assert!(
        !sessions.ask_open(agent()),
        "the main ask ended with the next report"
    );
}

#[test]
fn reports_of_helpers_earlier_runs_and_unknown_sessions_change_nothing() {
    let sessions = sessions();
    let helper = HookReport {
        from_helper: true,
        ..report(HookEventKind::TurnStarted)
    };
    assert_eq!(sessions.apply_report(&helper, run()), None);
    assert_eq!(
        sessions.apply_report(&report(HookEventKind::TurnStarted), RunId(2)),
        None
    );
    let other = HookReport {
        agent_id: AgentId::from_u128(9),
        ..report(HookEventKind::TurnStarted)
    };
    assert_eq!(sessions.apply_report(&other, run()), None);
    assert_eq!(
        sessions.state(agent()).expect("state").source,
        StatusSource::Estimated
    );
}

#[test]
fn an_ended_session_has_no_state() {
    let sessions = sessions();
    sessions.session_ended(agent());
    assert_eq!(sessions.state(agent()), None);
    assert!(!sessions.blocks_typing(agent()));
}

#[test]
fn a_late_session_forgets_its_open_work_so_a_later_compaction_ends_in_a_wait() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    let _ = sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod);
    let state = sessions.state(agent()).expect("state");
    assert_eq!(state.source, StatusSource::Late);
    assert!(!state.turn_open && !state.compacting);

    apply(&sessions, HookEventKind::CompactionStarted);
    let ended = apply(&sessions, HookEventKind::CompactionEnded);
    assert_eq!(ended.status_event, StatusEvent::QuietPeriodElapsed);
}

mod program_status {
    use super::*;
    use std::time::Duration;

    fn program_status_sessions() -> HookSessions {
        let sessions = HookSessions::new(WaitTracker::default());
        sessions.session_started_on(
            agent(),
            Some(run()),
            SessionStart {
                channel: StatusChannel::ProgramStatus,
                reason: Some("no report has arrived yet".to_owned()),
                note: Some("the command holds --".to_owned()),
            },
        );
        sessions
    }

    fn report_state(sessions: &HookSessions, state: ProgramState) -> Option<ReportOutcome> {
        sessions.apply_program_status(agent(), run(), state, Instant::now())
    }

    #[test]
    fn the_first_report_makes_the_session_exact_and_clears_its_reason() {
        let sessions = program_status_sessions();
        assert_eq!(
            report_state(&sessions, ProgramState::Working).map(|o| o.status_event),
            Some(StatusEvent::Output)
        );
        let state = sessions.state(agent()).expect("state");
        assert_eq!(state.source, StatusSource::Exact);
        assert_eq!(state.reason, None);
        assert_eq!(state.note.as_deref(), Some("the command holds --"));
    }

    #[test]
    fn states_map_to_turn_events() {
        let sessions = program_status_sessions();
        let working = report_state(&sessions, ProgramState::Working).expect("working");
        assert_eq!(
            (working.status_event, working.detail),
            (StatusEvent::Output, None)
        );
        for (state, detail) in [
            (ProgramState::Done, DETAIL_TURN_STOPPED),
            (ProgramState::Idle, DETAIL_TURN_STOPPED),
        ] {
            report_state(&sessions, ProgramState::Working);
            let waiting = report_state(&sessions, state).expect("waiting");
            assert_eq!(waiting.status_event, StatusEvent::QuietPeriodElapsed);
            assert_eq!(waiting.detail, Some(detail));
        }
        report_state(&sessions, ProgramState::Working);
        let failed = report_state(&sessions, ProgramState::Error).expect("error");
        assert_eq!(failed.detail, Some(DETAIL_TURN_FAILED));
    }

    #[test]
    fn a_blocked_report_asks_permission_and_the_next_report_ends_the_ask() {
        let sessions = program_status_sessions();
        report_state(&sessions, ProgramState::Working);
        let asked = report_state(&sessions, ProgramState::Blocked).expect("blocked");
        assert_eq!(asked.detail, Some(DETAIL_PERMISSION_ASKED));
        assert!(asked.ask_opened);
        assert!(sessions.ask_open(agent()));
        assert!(sessions.blocks_typing(agent()));
        report_state(&sessions, ProgramState::Working);
        assert!(!sessions.ask_open(agent()));
    }

    #[test]
    fn a_run_on_another_channel_ignores_a_program_status_report() {
        for channel in [
            StatusChannel::None,
            StatusChannel::Hooks {
                helper_asks: HelperAsks::Ignored,
            },
        ] {
            let sessions = HookSessions::new(WaitTracker::default());
            sessions.session_started_on(
                agent(),
                Some(run()),
                SessionStart {
                    channel,
                    reason: None,
                    note: None,
                },
            );
            assert_eq!(report_state(&sessions, ProgramState::Working), None);
            assert_eq!(report_state(&sessions, ProgramState::Blocked), None);
            assert_eq!(
                sessions.state(agent()).expect("state").source,
                StatusSource::Estimated
            );
        }
    }

    #[test]
    fn a_program_status_run_ignores_a_hook_report() {
        let sessions = program_status_sessions();
        assert_eq!(
            sessions.apply_report(&report(HookEventKind::TurnStarted), run()),
            None
        );
    }

    #[test]
    fn a_report_of_an_earlier_run_changes_nothing() {
        let sessions = program_status_sessions();
        assert_eq!(
            sessions.apply_program_status(agent(), RunId(2), ProgramState::Working, Instant::now()),
            None
        );
    }

    /// An instant `millis` after a fixed start of the test.
    fn instant(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    fn report_at(sessions: &HookSessions, state: ProgramState, at: Instant) {
        let _ = sessions.apply_program_status(agent(), run(), state, at);
    }

    #[test]
    fn a_blocked_report_then_input_then_a_report_that_is_not_blocked_closes_the_hold() {
        let sessions = program_status_sessions();
        let start = Instant::now();
        report_at(&sessions, ProgramState::Blocked, instant(start, 0));
        assert!(sessions.question_hold_open(agent()));
        sessions.person_typed(agent(), instant(start, 10));
        // The key ended the ask, the hold stays.
        let _ = sessions.input_ends_ask(agent());
        assert!(sessions.blocks_typing(agent()));
        report_at(&sessions, ProgramState::Idle, instant(start, 20));
        assert!(!sessions.question_hold_open(agent()));
        assert!(!sessions.blocks_typing(agent()));
    }

    #[test]
    fn a_report_that_is_not_blocked_with_no_input_keeps_the_hold() {
        let sessions = program_status_sessions();
        let start = Instant::now();
        report_at(&sessions, ProgramState::Blocked, instant(start, 0));
        for (state, millis) in [
            (ProgramState::Idle, 10),
            (ProgramState::Done, 20),
            (ProgramState::Working, 30),
            (ProgramState::Error, 40),
        ] {
            report_at(&sessions, state, instant(start, millis));
            assert!(sessions.blocks_typing(agent()), "{state:?} closed the hold");
        }
    }

    #[test]
    fn input_alone_does_not_close_the_hold() {
        let sessions = program_status_sessions();
        let start = Instant::now();
        report_at(&sessions, ProgramState::Blocked, instant(start, 0));
        sessions.person_typed(agent(), instant(start, 10));
        assert!(sessions.question_hold_open(agent()));
    }

    #[test]
    fn a_new_blocked_report_after_input_moves_opened_at_so_that_input_no_longer_counts() {
        let sessions = program_status_sessions();
        let start = Instant::now();
        report_at(&sessions, ProgramState::Blocked, instant(start, 0));
        sessions.person_typed(agent(), instant(start, 10));
        report_at(&sessions, ProgramState::Blocked, instant(start, 20));
        report_at(&sessions, ProgramState::Idle, instant(start, 30));
        assert!(sessions.question_hold_open(agent()));
        sessions.person_typed(agent(), instant(start, 40));
        report_at(&sessions, ProgramState::Idle, instant(start, 50));
        assert!(!sessions.question_hold_open(agent()));
    }

    #[test]
    fn a_false_idle_read_before_a_key_but_applied_after_it_does_not_close_the_hold() {
        let sessions = program_status_sessions();
        let start = Instant::now();
        report_at(&sessions, ProgramState::Blocked, instant(start, 0));
        // The key is applied first, though the report was read before it.
        sessions.person_typed(agent(), instant(start, 20));
        report_at(&sessions, ProgramState::Idle, instant(start, 10));
        assert!(sessions.question_hold_open(agent()));
    }

    #[test]
    fn the_end_of_the_run_clears_the_hold() {
        let sessions = program_status_sessions();
        report_at(&sessions, ProgramState::Blocked, Instant::now());
        sessions.session_ended(agent());
        assert!(!sessions.blocks_typing(agent()));
        sessions.session_started_on(
            agent(),
            Some(RunId(2)),
            SessionStart {
                channel: StatusChannel::ProgramStatus,
                reason: None,
                note: None,
            },
        );
        assert!(!sessions.blocks_typing(agent()));
    }

    #[test]
    fn a_dropped_report_opens_the_hold_and_changes_nothing_else() {
        let sessions = program_status_sessions();
        let told = Arc::new(Mutex::new(0));
        let sink = Arc::clone(&told);
        sessions.on_change(move |_, _| *sink.lock().expect("lock") += 1);
        let before = sessions.state(agent()).expect("state");
        let start = Instant::now();

        sessions.open_question_hold(agent(), run(), start);

        assert!(sessions.blocks_typing(agent()));
        assert_eq!(sessions.state(agent()), Some(before));
        assert_eq!(*told.lock().expect("lock"), 0);
        sessions.person_typed(agent(), instant(start, 10));
        report_at(&sessions, ProgramState::Idle, instant(start, 20));
        assert!(!sessions.blocks_typing(agent()));
    }

    #[test]
    fn a_dropped_report_of_another_run_or_channel_opens_nothing() {
        let sessions = program_status_sessions();
        sessions.open_question_hold(agent(), RunId(2), Instant::now());
        assert!(!sessions.blocks_typing(agent()));
        let other = HookSessions::new(WaitTracker::default());
        other.session_started(agent(), Some(run()), None);
        other.open_question_hold(agent(), run(), Instant::now());
        assert!(!other.blocks_typing(agent()));
    }

    #[test]
    fn a_lag_opens_the_hold_of_program_status_runs_and_changes_no_status() {
        let sessions = program_status_sessions();
        sessions.session_started(AgentId::from_u128(2), Some(RunId(7)), None);
        let told = Arc::new(Mutex::new(0));
        let sink = Arc::clone(&told);
        sessions.on_change(move |_, _| *sink.lock().expect("lock") += 1);
        let before = sessions.state(agent()).expect("state");
        let start = Instant::now();

        sessions.open_question_holds_of_program_status_runs(start);

        assert!(sessions.blocks_typing(agent()));
        assert!(!sessions.blocks_typing(AgentId::from_u128(2)));
        assert_eq!(sessions.state(agent()), Some(before));
        assert!(!sessions.ask_open(agent()));
        assert_eq!(*told.lock().expect("lock"), 0);
        // A report alone does not end it.
        report_at(&sessions, ProgramState::Idle, instant(start, 10));
        assert!(sessions.blocks_typing(agent()));
        sessions.person_typed(agent(), instant(start, 20));
        report_at(&sessions, ProgramState::Idle, instant(start, 30));
        assert!(!sessions.blocks_typing(agent()));
    }

    #[test]
    fn a_hold_that_a_lag_opened_closes_once_the_screen_shows_no_question() {
        let sessions = program_status_sessions();
        sessions.open_question_holds_of_program_status_runs(Instant::now());

        sessions.release_hold_of_lost_report(agent(), || false);
        assert!(sessions.question_hold_open(agent()), "a question shows");
        sessions.release_hold_of_lost_report(agent(), || true);
        assert!(!sessions.question_hold_open(agent()));
        assert!(!sessions.blocks_typing(agent()));
    }

    #[test]
    fn a_hold_that_the_rate_limit_opened_closes_once_the_screen_shows_no_question() {
        let sessions = program_status_sessions();
        sessions.open_question_hold(agent(), run(), Instant::now());

        sessions.release_hold_of_lost_report(agent(), || true);

        assert!(!sessions.question_hold_open(agent()));
    }

    #[test]
    fn a_hold_that_a_blocked_report_opened_waits_for_a_person_on_a_clear_screen() {
        let sessions = program_status_sessions();
        let start = Instant::now();
        report_at(&sessions, ProgramState::Blocked, start);
        let mut screen_read = false;

        sessions.release_hold_of_lost_report(agent(), || {
            screen_read = true;
            true
        });

        assert!(sessions.question_hold_open(agent()));
        assert!(!screen_read, "the screen is not read for a blocked report");
        // A lag after the blocked report keeps the person rule.
        sessions.open_question_holds_of_program_status_runs(instant(start, 10));
        sessions.release_hold_of_lost_report(agent(), || true);
        assert!(sessions.question_hold_open(agent()));
    }

    #[test]
    fn a_blocked_report_after_a_lag_makes_the_hold_wait_for_a_person() {
        let sessions = program_status_sessions();
        let start = Instant::now();
        sessions.open_question_holds_of_program_status_runs(start);
        report_at(&sessions, ProgramState::Blocked, instant(start, 10));

        sessions.release_hold_of_lost_report(agent(), || true);

        assert!(sessions.question_hold_open(agent()));
    }

    #[test]
    fn a_silent_run_gives_up_after_one_quiet_period_when_the_rule_is_on() {
        let sessions = program_status_sessions();
        sessions.set_silent_channel_gives_up(true);
        assert_eq!(
            sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod),
            TerminalVerdict::Pass
        );
        let state = sessions.state(agent()).expect("state");
        assert_eq!(state.source, StatusSource::Estimated);
        assert_eq!(state.reason.as_deref(), Some(NO_REPORT_REASON));
        assert_eq!(report_state(&sessions, ProgramState::Working), None);
        assert_eq!(
            sessions.state(agent()).expect("state").source,
            StatusSource::Estimated
        );
    }

    #[test]
    fn a_silent_run_keeps_its_channel_when_the_rule_is_off() {
        let sessions = program_status_sessions();
        sessions.set_silent_channel_gives_up(false);
        let _ = sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod);
        assert!(report_state(&sessions, ProgramState::Working).is_some());
    }

    #[test]
    fn a_run_that_reported_keeps_its_channel_after_a_quiet_period() {
        let sessions = program_status_sessions();
        sessions.set_silent_channel_gives_up(true);
        report_state(&sessions, ProgramState::Done);
        let _ = sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod);
        assert!(report_state(&sessions, ProgramState::Working).is_some());
        assert_eq!(
            sessions.state(agent()).expect("state").source,
            StatusSource::Exact
        );
    }

    #[test]
    fn the_note_is_set_later_and_each_change_is_told() {
        let sessions = program_status_sessions();
        let told = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&told);
        sessions.on_change(move |_, state| sink.lock().expect("lock").push(state));
        sessions.set_note(
            agent(),
            Some("pi no longer stores the earlier session".to_owned()),
        );
        sessions.set_note(
            agent(),
            Some("pi no longer stores the earlier session".to_owned()),
        );
        assert_eq!(told.lock().expect("lock").len(), 1);
        assert_eq!(
            sessions.state(agent()).expect("state").note.as_deref(),
            Some("pi no longer stores the earlier session")
        );
    }
}

/// The number of the open question of the agent's permission ask.
fn question_number(sessions: &HookSessions) -> Option<u64> {
    sessions.asked_question(agent()).map(|(asked_run, number)| {
        assert_eq!(asked_run, run());
        number
    })
}

#[test]
fn the_question_of_an_ask_outlives_the_first_key_and_a_silent_turn() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::TurnStarted);
    assert_eq!(question_number(&sessions), None);
    apply(&sessions, HookEventKind::PermissionAsked);
    assert_eq!(question_number(&sessions), Some(1));

    let _ = sessions.input_ends_ask(agent());
    assert!(!sessions.ask_open(agent()));
    assert_eq!(question_number(&sessions), Some(1));

    let _ = sessions.judge_terminal_event(agent(), TerminalEvent::QuietPeriod);
    let source = sessions.state(agent()).map(|state| state.source);
    assert_eq!(source, Some(StatusSource::Late));
    assert_eq!(question_number(&sessions), Some(1));
}

#[test]
fn every_other_applied_report_ends_the_question_of_an_ask() {
    for kind in [
        HookEventKind::TurnStarted,
        HookEventKind::TurnStopped,
        HookEventKind::TurnFailed,
        HookEventKind::CompactionStarted,
        HookEventKind::CompactionEnded,
    ] {
        let sessions = sessions();
        apply(&sessions, HookEventKind::PermissionAsked);
        apply(&sessions, kind);
        assert_eq!(question_number(&sessions), None, "{kind:?}");
    }
}

#[test]
fn a_second_ask_is_another_question() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::PermissionAsked);
    apply(&sessions, HookEventKind::PermissionAsked);
    assert_eq!(question_number(&sessions), Some(2));
    apply(&sessions, HookEventKind::TurnStarted);
    apply(&sessions, HookEventKind::PermissionAsked);
    assert_eq!(question_number(&sessions), Some(3));
}

#[test]
fn a_report_that_is_not_applied_leaves_the_question_of_an_ask() {
    let sessions = sessions();
    apply(&sessions, HookEventKind::PermissionAsked);
    let of_a_helper = helper_report(HookEventKind::TurnStopped);
    assert_eq!(sessions.apply_report(&of_a_helper, run()), None);
    let of_an_older_run = report(HookEventKind::TurnStopped);
    assert_eq!(sessions.apply_report(&of_an_older_run, RunId(9)), None);
    assert_eq!(question_number(&sessions), Some(1));
}

fn submits_of(sessions: &HookSessions) -> Arc<Mutex<Vec<(RunId, Instant)>>> {
    let submits = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&submits);
    sessions.on_submit(move |_, run, at| seen.lock().expect("lock").push((run, at)));
    submits
}

fn submit_count(submits: &Mutex<Vec<(RunId, Instant)>>) -> usize {
    submits.lock().expect("lock").len()
}

#[test]
fn a_submit_to_an_exact_counting_session_with_no_open_turn_starts_a_deadline() {
    let sessions = counting_sessions();
    let submits = submits_of(&sessions);
    let _ = apply(&sessions, HookEventKind::TurnStopped);
    let at = Instant::now();
    sessions.person_submitted(agent(), at);
    assert_eq!(*submits.lock().expect("lock"), vec![(run(), at)]);
}

#[test]
fn a_submit_starts_no_deadline_while_a_turn_is_open_or_the_session_is_not_exact() {
    let sessions = counting_sessions();
    let submits = submits_of(&sessions);
    sessions.person_submitted(agent(), Instant::now());
    assert_eq!(
        submit_count(&submits),
        0,
        "estimated until the first report"
    );
    let _ = apply(&sessions, HookEventKind::TurnStarted);
    sessions.person_submitted(agent(), Instant::now());
    assert_eq!(submit_count(&submits), 0, "a turn is open");
}

#[test]
fn a_submit_to_a_session_that_ignores_helper_asks_starts_no_deadline() {
    let sessions = sessions();
    let submits = submits_of(&sessions);
    let _ = apply(&sessions, HookEventKind::TurnStopped);
    sessions.person_submitted(agent(), Instant::now());
    assert_eq!(submit_count(&submits), 0);
}

#[test]
fn a_deadline_with_no_report_after_the_submit_turns_the_session_estimated_with_its_reason() {
    let sessions = counting_sessions();
    let _ = apply(&sessions, HookEventKind::TurnStopped);
    let state = sessions
        .apply_submit_deadline(agent(), run(), Instant::now())
        .expect("changed");
    assert_eq!(state.source, StatusSource::Estimated);
    assert_eq!(state.reason.as_deref(), Some(WORK_WITHOUT_REPORT_REASON));
    assert_eq!(sessions.state(agent()), Some(state));
    assert_eq!(
        sessions.judge_terminal_event(agent(), TerminalEvent::OutputResumed),
        TerminalVerdict::Pass,
        "the quiet period rules apply again"
    );
}

#[test]
fn a_report_after_the_submit_keeps_the_session_exact() {
    let sessions = counting_sessions();
    let _ = apply(&sessions, HookEventKind::TurnStopped);
    let submitted_at = Instant::now();
    let _ = apply(&sessions, HookEventKind::TurnStarted);
    assert_eq!(
        sessions.apply_submit_deadline(agent(), run(), submitted_at),
        None
    );
    assert_eq!(
        sessions.state(agent()).map(|state| state.source),
        Some(StatusSource::Exact)
    );
}

#[test]
fn a_deadline_of_another_run_changes_nothing() {
    let sessions = counting_sessions();
    let _ = apply(&sessions, HookEventKind::TurnStopped);
    assert_eq!(
        sessions.apply_submit_deadline(agent(), RunId(2), Instant::now()),
        None
    );
}

#[test]
fn the_next_report_after_work_without_a_report_makes_the_session_exact_again() {
    let sessions = counting_sessions();
    let _ = apply(&sessions, HookEventKind::TurnStopped);
    let _ = sessions.apply_submit_deadline(agent(), run(), Instant::now());
    let _ = apply(&sessions, HookEventKind::TurnStarted);
    let state = sessions.state(agent()).expect("state");
    assert_eq!(state.source, StatusSource::Exact);
    assert_eq!(state.reason, None);
    assert_eq!(
        sessions.judge_terminal_event(agent(), TerminalEvent::OutputResumed),
        TerminalVerdict::Drop
    );
}

#[test]
fn an_open_ask_of_a_counting_session_blocks_typing_and_survives_a_deadline() {
    let sessions = counting_sessions();
    let _ = sessions.apply_report(&helper_report(HookEventKind::PermissionAsked), run());
    assert!(sessions.ask_open(agent()));
    assert!(sessions.blocks_typing(agent()));
    assert_eq!(
        sessions.apply_submit_deadline(agent(), run(), Instant::now()),
        None,
        "a session with an open turn does not wait for a report"
    );
    assert!(sessions.blocks_typing(agent()));
}
