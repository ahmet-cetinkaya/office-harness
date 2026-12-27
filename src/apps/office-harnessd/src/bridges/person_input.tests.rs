// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const RUN: RunId = RunId(4);
const NEWER_RUN: RunId = RunId(5);

/// A person's keys that leave nothing unsent: one letter, then Enter.
const SENT: &[u8] = b"y\r";

fn agent() -> AgentId {
    AgentId::from_u128(9)
}

#[test]
fn a_terminal_nobody_typed_in_holds_nothing() {
    assert!(!PersonInput::default().holds_directives(agent(), Some(RUN)));
}

#[test]
fn a_person_holds_directives_for_the_typing_pause() {
    let input = PersonInput::default();
    let typed = Instant::now();
    input.stamp_at(agent(), SENT, typed);
    let almost = PERSON_TYPING_PAUSE
        .checked_sub(Duration::from_millis(1))
        .expect("the pause is longer than 1 ms");
    assert!(input.holds_directives_at(agent(), Some(RUN), typed + almost));
    assert!(!input.holds_directives_at(agent(), Some(RUN), typed + PERSON_TYPING_PAUSE));
}

#[test]
fn office_text_holds_directives_until_the_person_types() {
    let input = PersonInput::default();
    input.office_text_left(agent(), RUN);
    let later = Instant::now() + PERSON_TYPING_PAUSE * 10;
    assert!(input.holds_directives_at(agent(), Some(RUN), later));

    let typed = Instant::now();
    input.stamp_at(agent(), SENT, typed);
    assert!(!input.holds_directives_at(agent(), Some(RUN), typed + PERSON_TYPING_PAUSE));
}

#[test]
fn a_focus_or_mouse_report_leaves_the_office_text_waiting() {
    for report in [&b"\x1b[I"[..], b"\x1b[O", b"\x1b[<0;10;5M\x1b[<0;10;5m"] {
        let input = PersonInput::default();
        input.office_text_left(agent(), RUN);

        let clicked = Instant::now();
        input.stamp_at(agent(), report, clicked);

        let after_the_pause = clicked + PERSON_TYPING_PAUSE;
        assert_eq!(
            input.directive_hold_at(agent(), Some(RUN), after_the_pause),
            Some(DirectiveHold::PendingOfficeText),
            "{report:?} ended the hold"
        );
        assert!(input.holds_text(agent(), Some(RUN)));

        input.stamp_at(agent(), b"\r", clicked);
        assert!(!input.holds_directives_at(agent(), Some(RUN), after_the_pause));
    }
}

#[test]
fn an_unsent_line_holds_directives_past_the_pause_until_it_is_sent_or_cleared() {
    let input = PersonInput::default();
    let typed = Instant::now();
    input.stamp_at(agent(), b"half a line", typed);
    let much_later = typed + PERSON_TYPING_PAUSE * 10;
    assert!(input.holds_directives_at(agent(), Some(RUN), much_later));

    input.stamp_at(agent(), b"\x15", typed);
    assert!(!input.holds_directives_at(agent(), Some(RUN), much_later));
}

#[test]
fn a_new_session_starts_with_nothing_held() {
    let input = PersonInput::default();
    input.stamp(agent(), b"half a line");
    input.office_text_left(agent(), RUN);
    input.session_started(agent());
    assert!(!input.holds_directives(agent(), Some(RUN)));
}

#[test]
fn office_text_of_an_older_run_holds_nothing() {
    let input = PersonInput::default();
    input.office_text_left(agent(), RUN);
    assert!(!input.holds_directives(agent(), Some(NEWER_RUN)));
    assert!(!input.holds_directives(agent(), None));
}

#[test]
fn clones_share_one_record() {
    let input = PersonInput::default();
    input.clone().office_text_left(agent(), RUN);
    assert!(input.holds_directives(agent(), Some(RUN)));
}

#[test]
fn sent_keys_hold_no_text_but_unsent_keys_and_office_text_do() {
    let input = PersonInput::default();
    input.stamp(agent(), SENT);
    assert!(!input.holds_text(agent(), Some(RUN)));

    input.stamp(agent(), b"half a line");
    assert!(input.holds_text(agent(), Some(RUN)));

    let other = AgentId::from_u128(10);
    input.office_text_left(other, RUN);
    assert!(input.holds_text(other, Some(RUN)));
    assert!(!input.holds_text(other, Some(NEWER_RUN)));
}

#[test]
fn the_time_since_the_last_input_is_known_only_after_an_input() {
    let input = PersonInput::default();
    assert_eq!(input.since_last_input(agent()), None);
    input.stamp(agent(), SENT);
    let since = input
        .since_last_input(agent())
        .expect("an input was stamped");
    assert!(since < PERSON_TYPING_PAUSE);
}

#[test]
fn a_fresh_session_had_no_typing() {
    assert!(PersonInput::default().had_no_typing(agent()));
}

#[test]
fn a_terminal_reply_is_input_but_not_typing() {
    let replied = PersonInput::default();
    replied.stamp(agent(), b"\x1b[?0u\x1b[?62;4c");
    assert!(replied.since_last_input(agent()).is_some());
    assert!(replied.had_no_typing(agent()));

    let typed = PersonInput::default();
    typed.stamp(agent(), SENT);
    assert!(!typed.had_no_typing(agent()));

    let directed = PersonInput::default();
    directed.directive_typed(agent());
    assert!(!directed.had_no_typing(agent()));
}

#[test]
fn waiting_office_text_is_not_input_and_a_new_session_resets_it() {
    let input = PersonInput::default();
    input.office_text_left(agent(), RUN);
    assert!(input.had_no_typing(agent()));

    input.stamp(agent(), SENT);
    input.session_started(agent());
    assert!(input.had_no_typing(agent()));
}

#[test]
fn office_text_submitted_by_the_office_holds_nothing_more() {
    let input = PersonInput::default();
    input.office_text_left(agent(), RUN);

    input.office_text_submitted(agent(), RUN);

    assert!(!input.holds_directives(agent(), Some(RUN)));
    assert!(!input.holds_text(agent(), Some(RUN)));
}

#[test]
fn an_enter_in_another_run_leaves_the_office_text_waiting() {
    let input = PersonInput::default();
    input.office_text_left(agent(), NEWER_RUN);

    input.office_text_submitted(agent(), RUN);

    assert!(input.holds_text(agent(), Some(NEWER_RUN)));
}

/// The person input that tells each sent line to the returned counter.
fn counting_lines() -> (PersonInput, Arc<std::sync::atomic::AtomicUsize>) {
    let input = PersonInput::default();
    let lines = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = Arc::clone(&lines);
    input.set_line_listener(Box::new(move |agent_id| {
        assert_eq!(agent_id, agent());
        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }));
    (input, lines)
}

#[test]
fn a_line_that_a_person_sends_is_told_and_an_empty_enter_is_not() {
    let (input, lines) = counting_lines();
    input.stamp(agent(), b"\r");
    input.stamp(agent(), b"half");
    assert_eq!(lines.load(std::sync::atomic::Ordering::SeqCst), 0);

    input.stamp(agent(), b" a line\r");

    assert_eq!(lines.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn enter_on_office_text_and_a_submitted_directive_are_sent_lines() {
    let (input, lines) = counting_lines();
    input.office_text_left(agent(), RUN);
    input.stamp(agent(), b"\r");
    input.office_line_sending(agent());

    assert_eq!(lines.load(std::sync::atomic::Ordering::SeqCst), 2);
}

/// The person input that keeps each line of the person that it tells.
fn recorded_person_lines() -> (PersonInput, Arc<Mutex<Vec<PersonLine>>>) {
    let input = PersonInput::default();
    let lines = Arc::new(Mutex::new(Vec::new()));
    let told = Arc::clone(&lines);
    input.set_person_line_listener(Box::new(move |agent_id, line| {
        assert_eq!(agent_id, agent());
        told.lock().expect("lock").push(line);
    }));
    (input, lines)
}

#[test]
fn a_message_of_the_person_is_told_as_the_persons_own() {
    let (input, lines) = recorded_person_lines();

    input.stamp(agent(), b"use main");
    input.stamp(agent(), b"\r");

    assert_eq!(*lines.lock().expect("lock"), [PersonLine::Own]);
}

/// Ctrl+J, and in `claude` a backslash before Enter.
#[test]
fn a_message_with_a_line_break_holds_directives_until_it_is_sent() {
    for line_break in [&b"\n"[..], b"\\\r"] {
        let (input, lines) = recorded_person_lines();
        let hold = || {
            let after_the_pause = Instant::now() + PERSON_TYPING_PAUSE;
            input.directive_hold_at(agent(), Some(RUN), after_the_pause)
        };

        input.stamp(agent(), b"first line");
        input.stamp(agent(), line_break);
        assert_eq!(hold(), Some(DirectiveHold::UnsentPersonText));
        assert_eq!(*lines.lock().expect("lock"), []);

        input.stamp(agent(), b"\r");
        assert_eq!(hold(), None);
        assert_eq!(*lines.lock().expect("lock"), [PersonLine::Own]);
    }
}

#[test]
fn enter_on_the_text_of_the_office_is_told_as_the_text_of_the_office() {
    let (input, lines) = recorded_person_lines();
    input.office_text_left(agent(), RUN);

    input.stamp(agent(), b"\r");

    assert_eq!(*lines.lock().expect("lock"), [PersonLine::OfOffice]);
}

#[test]
fn a_command_an_empty_enter_and_a_line_of_the_office_are_no_message() {
    let (input, lines) = recorded_person_lines();

    input.stamp(agent(), b"\r");
    input.stamp(agent(), b"/model\r");
    input.office_line_sending(agent());

    assert_eq!(*lines.lock().expect("lock"), []);
}

#[test]
fn a_choice_in_the_menu_of_a_command_is_no_message() {
    const DOWN: &[u8] = b"\x1b[B";
    const LONE_ESCAPE: &[u8] = b"\x1b";
    for key in [DOWN, LONE_ESCAPE] {
        let (input, lines) = recorded_person_lines();

        for keys in [&b"/model"[..], b"\r", key, b"\r"] {
            input.stamp(agent(), keys);
        }

        assert_eq!(*lines.lock().expect("lock"), [], "{key:?}");
    }
}

#[test]
fn enter_on_a_line_that_a_word_erase_emptied_is_no_message() {
    let (input, lines) = recorded_person_lines();

    for keys in [&b"yes"[..], b"\x17", b"\r"] {
        input.stamp(agent(), keys);
    }

    assert_eq!(*lines.lock().expect("lock"), []);
}

#[test]
fn a_message_that_starts_with_a_path_is_told() {
    let (input, lines) = recorded_person_lines();

    input.stamp(agent(), b"/home/me/notes.md");
    input.stamp(agent(), b"\r");

    assert_eq!(*lines.lock().expect("lock"), [PersonLine::Own]);
}

mod question_hold {
    use std::thread::sleep;

    use terminal_domain::events::ProgramState;

    use super::*;
    use crate::bridges::hook_sessions::{SessionStart, StatusChannel};

    const STEP: Duration = Duration::from_millis(2);

    /// A person input, then a report that is not blocked, after a blocked one:
    /// whether the hold is still open.
    fn hold_after_input(input_bytes: &[u8]) -> bool {
        let hooks = HookSessions::default();
        hooks.session_started_on(
            agent(),
            Some(RUN),
            SessionStart {
                channel: StatusChannel::ProgramStatus,
                reason: None,
                note: None,
            },
        );
        let input = PersonInput::default().with_hook_sessions(hooks.clone());
        let _ = hooks.apply_program_status(agent(), RUN, ProgramState::Blocked, Instant::now());
        sleep(STEP);
        input.stamp(agent(), input_bytes);
        sleep(STEP);
        let _ = hooks.apply_program_status(agent(), RUN, ProgramState::Idle, Instant::now());
        hooks.question_hold_open(agent())
    }

    #[test]
    fn typing_and_an_arrow_key_count_as_person_input() {
        assert!(!hold_after_input(b"y"));
        assert!(!hold_after_input(b"\x1b[?0u y"));
        assert!(!hold_after_input(b"\x1b[B"));
        assert!(!hold_after_input(b"\x1b[200~pasted\x1b[201~"));
    }

    #[test]
    fn replies_of_the_terminal_do_not_count_as_person_input() {
        for reply in [
            &b"\x1b[I"[..],
            b"\x1b[O",
            b"\x1b[?62;4c",
            b"\x1b[?2004;2$y",
            b"\x1b]11;rgb:1e1e/1e1e/1e1e\x1b\\",
            b"\x1b]10;rgb:ffff/ffff/ffff\x07",
            b"\x1b[<0;10;5M",
            b"\x1b[24;80R",
            b"\x1b[?0u",
            b"\x1b[?1;2u",
            b"\x1b[?997;1n",
            b"\x1b[?0u\x1b[?62;4c\x1b[I",
        ] {
            assert!(hold_after_input(reply), "{reply:?} counted");
        }
    }
}

mod submit_deadline {
    use super::*;
    use crate::bridges::hook_sessions::{HelperAsks, SessionStart, StatusChannel};
    use crate::server::{HookEventKind, HookReport};

    fn exact_counting_hooks() -> (HookSessions, Arc<Mutex<usize>>) {
        let hooks = HookSessions::default();
        hooks.session_started_on(
            agent(),
            Some(RUN),
            SessionStart {
                channel: StatusChannel::Hooks {
                    helper_asks: HelperAsks::Counted,
                },
                reason: None,
                note: None,
            },
        );
        let report = HookReport {
            agent_id: agent(),
            session: "s".to_owned(),
            kind: HookEventKind::TurnStopped,
            from_helper: false,
            session_title: None,
        };
        let _ = hooks.apply_report(&report, RUN);
        let submits = Arc::new(Mutex::new(0));
        let seen = Arc::clone(&submits);
        hooks.on_submit(move |_, _, _| *seen.lock().expect("lock") += 1);
        (hooks, submits)
    }

    fn submits_after(keys: &[&[u8]]) -> usize {
        let (hooks, submits) = exact_counting_hooks();
        let input = PersonInput::default().with_hook_sessions(hooks);
        for bytes in keys {
            input.stamp(agent(), bytes);
        }
        *submits.lock().expect("lock")
    }

    #[test]
    fn a_line_with_text_is_a_submit_and_a_line_break_in_it_is_none() {
        assert_eq!(submits_after(&[b"ls\r"]), 1);
        assert_eq!(submits_after(&[b"ls\n"]), 0);
        assert_eq!(submits_after(&[b"ls\n", b"\r"]), 1);
    }

    #[test]
    fn typing_without_enter_is_no_submit() {
        assert_eq!(submits_after(&[b"ls"]), 0);
    }

    #[test]
    fn a_line_break_inside_a_bracketed_paste_is_no_submit() {
        assert_eq!(submits_after(&[b"\x1b[200~one\rtwo\x1b[201~"]), 0);
        assert_eq!(submits_after(&[b"\x1b[200~one\r", b"two\x1b[201~"]), 0);
        assert_eq!(submits_after(&[b"\x1b[200~one\rtwo\x1b[201~", b"\r"]), 1);
    }

    #[test]
    fn a_terminal_reply_is_no_submit() {
        assert_eq!(submits_after(&[b"\x1b[12;5R"]), 0);
    }
}

mod answer_key {
    use super::*;
    use crate::server::{HookEventKind, HookReport};

    const UP: &[u8] = b"\x1b[A";
    const ESCAPE_KEY: &[u8] = b"\x1b";
    const NO_QUESTION: ScreenQuestion = ScreenQuestion {
        run: RUN,
        number: 0,
        shows: false,
        is_over: true,
    };

    /// A person's terminal with a screen that the test draws and the reports
    /// that it sends.
    struct Terminal {
        input: PersonInput,
        hooks: HookSessions,
        screen: Arc<Mutex<ScreenQuestion>>,
    }

    /// Opens and ends the question of one kind of session.
    #[derive(Clone, Copy, Debug)]
    enum Session {
        Exact,
        Estimated,
    }

    const SESSIONS: [Session; 2] = [Session::Exact, Session::Estimated];

    impl Terminal {
        fn new() -> Self {
            let hooks = HookSessions::default();
            hooks.session_started(agent(), Some(RUN), None);
            let screen = Arc::new(Mutex::new(NO_QUESTION));
            let drawn = Arc::clone(&screen);
            let input = PersonInput::default()
                .with_hook_sessions(hooks.clone())
                .with_screen_questions(Box::new(move |_| Some(*drawn.lock().expect("lock"))));
            Self {
                input,
                hooks,
                screen,
            }
        }

        fn draw(&self, change: impl FnOnce(&mut ScreenQuestion)) {
            change(&mut self.screen.lock().expect("lock"));
        }

        fn show_question(&self) {
            self.draw(|screen| {
                screen.number += 1;
                screen.shows = true;
                screen.is_over = false;
            });
        }

        fn hide_question(&self) {
            self.draw(|screen| screen.shows = false);
        }

        fn end_screen_question(&self) {
            self.draw(|screen| {
                screen.shows = false;
                screen.is_over = true;
            });
        }

        fn report(&self, kind: HookEventKind) {
            let report = HookReport {
                agent_id: agent(),
                session: "s".to_owned(),
                kind,
                from_helper: false,
                session_title: None,
            };
            assert!(self.hooks.apply_report(&report, RUN).is_some());
        }

        fn ask(&self, session: Session) {
            match session {
                Session::Exact => self.report(HookEventKind::PermissionAsked),
                Session::Estimated => self.show_question(),
            }
        }

        fn end_question(&self, session: Session) {
            match session {
                Session::Exact => self.report(HookEventKind::TurnStarted),
                Session::Estimated => self.end_screen_question(),
            }
        }

        fn keys(&self, inputs: &[&[u8]]) {
            for input in inputs {
                self.input.stamp(agent(), input);
            }
        }

        /// Whether unsent text holds a directive and keeps the agent awake.
        fn holds(&self) -> bool {
            let later = Instant::now() + PERSON_TYPING_PAUSE;
            let hold = self.input.directive_hold_at(agent(), Some(RUN), later);
            let holds = hold == Some(DirectiveHold::UnsentPersonText);
            assert_eq!(holds, hold.is_some());
            assert_eq!(self.input.holds_text(agent(), Some(RUN)), holds);
            holds
        }
    }

    /// Whether text holds after `line`, a question with `keys`, and its end.
    fn holds_after(session: Session, line: &[&[u8]], keys: &[&[u8]]) -> bool {
        let terminal = Terminal::new();
        terminal.keys(line);
        terminal.ask(session);
        terminal.keys(keys);
        terminal.end_question(session);
        terminal.holds()
    }

    #[test]
    fn an_answer_key_counts_until_its_question_is_over() {
        for session in SESSIONS {
            for key in [&b"1"[..], b"y", ESCAPE_KEY] {
                let terminal = Terminal::new();
                terminal.ask(session);
                terminal.keys(&[key]);
                assert!(terminal.holds(), "{session:?} {key:?}");
                terminal.end_question(session);
                assert!(!terminal.holds(), "{session:?} {key:?}");
            }
        }
    }

    #[test]
    fn any_other_run_of_keys_counts_after_the_question_as_before() {
        let runs: [&[&[u8]]; 6] = [
            &[b"1", b"2"],
            &[b"12"],
            &[UP],
            &[ESCAPE_KEY, UP],
            &[UP, b"1"],
            &[b"\t"],
        ];
        for session in SESSIONS {
            for keys in runs {
                assert!(holds_after(session, &[], keys), "{session:?} {keys:?}");
            }
        }
    }

    #[test]
    fn a_line_before_or_after_the_question_still_counts() {
        for session in SESSIONS {
            assert!(holds_after(session, &[b"half a line"], &[b"1"]));

            let terminal = Terminal::new();
            terminal.ask(session);
            terminal.keys(&[b"1"]);
            terminal.end_question(session);
            terminal.keys(&[b"x"]);
            assert!(terminal.holds(), "{session:?}");
        }
    }

    #[test]
    fn enter_or_a_line_clearing_key_in_the_run_empties_the_line() {
        for session in SESSIONS {
            for key in [&b"\r"[..], b"\x15"] {
                let line: &[&[u8]] = &[b"half a line"];
                assert!(!holds_after(session, line, &[b"1", key]), "{key:?}");
                assert!(holds_after(session, line, &[b"1", key, b"x"]), "{key:?}");
            }
        }
    }

    #[test]
    fn an_escape_with_no_report_counts_in_an_exact_session() {
        let terminal = Terminal::new();
        terminal.show_question();
        terminal.report(HookEventKind::PermissionAsked);
        terminal.keys(&[ESCAPE_KEY]);
        terminal.end_screen_question();
        assert!(terminal.holds());
        // Also when the session turns late.
        terminal.report(HookEventKind::TurnStarted);
        terminal.report(HookEventKind::PermissionAsked);
        let _ = terminal.hooks.input_ends_ask(agent());
        let _ = terminal
            .hooks
            .judge_terminal_event(agent(), terminal_domain::events::TerminalEvent::QuietPeriod);
        terminal.keys(&[ESCAPE_KEY]);
        assert!(!terminal.hooks.is_exact(agent()));
        assert!(terminal.holds());
    }

    #[test]
    fn a_question_on_the_screen_of_an_exact_session_is_none() {
        let terminal = Terminal::new();
        terminal.report(HookEventKind::TurnStopped);
        terminal.show_question();
        terminal.keys(&[b"1"]);
        terminal.end_screen_question();
        assert!(terminal.holds());
    }

    /// A free agent whose person opened a menu with a command, and the lines of
    /// the person that the office tells.
    fn terminal_with_a_menu(session: Session) -> (Terminal, Arc<Mutex<Vec<PersonLine>>>) {
        let terminal = Terminal::new();
        if matches!(session, Session::Exact) {
            terminal.report(HookEventKind::TurnStopped);
            assert!(terminal.hooks.is_exact(agent()));
        }
        let lines = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&lines);
        terminal
            .input
            .set_person_line_listener(Box::new(move |_, line| {
                told.lock().expect("lock").push(line);
            }));
        terminal.keys(&[b"/model", b"\r"]);
        terminal.show_question();
        (terminal, lines)
    }

    #[test]
    fn a_choice_with_letters_or_digits_in_a_menu_is_no_message() {
        for session in SESSIONS {
            for choice in [&b"3"[..], b"opus"] {
                let (terminal, lines) = terminal_with_a_menu(session);
                terminal.keys(&[choice, b"\r"]);
                assert_eq!(*lines.lock().expect("lock"), [], "{session:?} {choice:?}");

                terminal.end_screen_question();
                terminal.keys(&[b"use main", b"\r"]);
                assert_eq!(
                    *lines.lock().expect("lock"),
                    [PersonLine::Own],
                    "{session:?} {choice:?}"
                );
            }
        }
    }

    #[test]
    fn a_digit_that_closes_a_menu_and_a_later_enter_are_no_message() {
        for session in SESSIONS {
            let (terminal, lines) = terminal_with_a_menu(session);
            terminal.keys(&[b"3"]);
            terminal.end_screen_question();
            terminal.keys(&[b"\r"]);
            assert_eq!(*lines.lock().expect("lock"), [], "{session:?}");
        }
    }

    #[test]
    fn a_session_that_turns_exact_leaves_the_end_of_its_question_to_the_screen() {
        let terminal = Terminal::new();
        terminal.show_question();
        terminal.keys(&[b"1"]);
        terminal.report(HookEventKind::TurnStarted);
        assert!(terminal.holds());
        terminal.end_screen_question();
        assert!(!terminal.holds());
    }

    #[test]
    fn an_ask_that_is_reported_late_does_not_make_two_answers_of_one_dialog() {
        let terminal = Terminal::new();
        terminal.show_question();
        terminal.keys(&[b"1"]);
        terminal.report(HookEventKind::PermissionAsked);
        terminal.keys(&[b"2"]);
        terminal.end_screen_question();
        terminal.report(HookEventKind::TurnStarted);
        assert!(terminal.holds());
    }

    #[test]
    fn a_key_while_the_question_line_is_away_is_no_question_key() {
        let terminal = Terminal::new();
        terminal.show_question();
        terminal.keys(&[b"1"]);
        terminal.hide_question();
        terminal.keys(&[b"x"]);
        terminal.end_screen_question();
        assert!(terminal.holds());
    }

    #[test]
    fn a_question_whose_end_nobody_read_is_over_with_the_next_one() {
        for session in SESSIONS {
            let terminal = Terminal::new();
            terminal.ask(session);
            terminal.keys(&[b"1"]);
            terminal.end_question(session);
            terminal.ask(session);
            terminal.keys(&[b"2"]);
            assert!(terminal.holds(), "{session:?}");
            terminal.end_question(session);
            assert!(!terminal.holds(), "{session:?}");
        }
    }

    #[test]
    fn a_question_of_a_new_session_with_the_same_number_is_another_one() {
        let terminal = Terminal::new();
        terminal.show_question();
        terminal.keys(&[b"1"]);
        terminal.input.session_started(agent());
        assert!(!terminal.holds());
        terminal.keys(&[b"1"]);
        terminal.draw(|screen| screen.run = NEWER_RUN);
        terminal.keys(&[b"2"]);
        assert!(terminal.holds());
        terminal.end_screen_question();
        assert!(!terminal.holds(), "each question had one key");
    }

    #[test]
    fn the_end_of_an_older_question_ends_no_newer_one() {
        let older = Question {
            source: QuestionSource::Screen,
            run: RUN,
            number: 1,
        };
        let newer = Question { number: 2, ..older };
        let mut terminal = TerminalInput::default();
        let _ = terminal.read_input(b"1", Some(newer), true);
        terminal.end_question(older);
        assert!(terminal.draft.is_unsent());
        terminal.end_question(newer);
        assert!(!terminal.draft.is_unsent());
    }

    #[test]
    fn a_focus_report_at_the_question_is_no_key() {
        for session in SESSIONS {
            let keys: &[&[u8]] = &[b"\x1b[O", b"1", b"\x1b[I"];
            assert!(!holds_after(session, &[], keys), "{session:?}");
        }
    }

    #[test]
    fn an_answer_key_starts_the_typing_pause() {
        let terminal = Terminal::new();
        terminal.ask(Session::Exact);
        terminal.keys(&[b"1"]);
        terminal.end_question(Session::Exact);
        let hold = terminal.input.directive_hold(agent(), Some(RUN));
        assert_eq!(hold, Some(DirectiveHold::PersonTyped));
    }

    #[test]
    fn enter_after_an_answer_key_sends_an_empty_line() {
        let terminal = Terminal::new();
        let lines = Arc::new(Mutex::new(0));
        let told = Arc::clone(&lines);
        terminal
            .input
            .set_line_listener(Box::new(move |_| *told.lock().expect("lock") += 1));
        terminal.ask(Session::Exact);
        terminal.keys(&[b"1"]);
        terminal.end_question(Session::Exact);
        terminal.keys(&[b"\r"]);
        assert_eq!(*lines.lock().expect("lock"), 0);
    }
}

/// Colour, mode, and status answers and an X10 mouse report, as a viewer's
/// terminal sends them on its own.
const TERMINAL_ANSWERS: [&[u8]; 6] = [
    b"\x1b]11;rgb:0000/0000/0000\x1b\\",
    b"\x1b]4;1;rgb:cd00/0000/0000\x07",
    b"\x1b[?2004;2$y",
    b"\x1b[4;2$y",
    b"\x1b[0n",
    b"\x1b[M !!",
];

#[test]
fn a_terminal_answer_leaves_no_unsent_text_of_a_person() {
    for answer in TERMINAL_ANSWERS {
        let input = PersonInput::default();
        let answered = Instant::now();
        input.stamp_at(agent(), answer, answered);

        let after_the_pause = answered + PERSON_TYPING_PAUSE;
        assert_eq!(
            input.directive_hold_at(agent(), Some(RUN), after_the_pause),
            None,
            "{answer:?} counted as unsent text"
        );
        assert!(!input.holds_text(agent(), Some(RUN)), "{answer:?}");
        assert!(input.had_no_typing(agent()), "{answer:?}");
    }
}

#[test]
fn an_answer_that_arrives_with_keys_leaves_only_the_keys() {
    let answer = TERMINAL_ANSWERS[0];
    let sent = PersonInput::default();
    sent.stamp(agent(), &[SENT, answer].concat());
    assert!(!sent.holds_text(agent(), Some(RUN)));

    let unsent = PersonInput::default();
    unsent.stamp(agent(), &[answer, b"a"].concat());
    assert!(unsent.holds_text(agent(), Some(RUN)));
}

#[test]
fn pasted_text_that_looks_like_a_terminal_answer_stays_unsent_text() {
    let pastes: [&[u8]; 4] = [
        b"\x1b[200~\x1b]11;rgb:please delete the folder\x07\x1b[201~",
        b"\x1b[200~\x1b[Myes\x1b[201~",
        b"\x1b[200~\x1b[1;5R\x1b[201~",
        b"\x1b[200~\x1b]11;rgb:0000/0000/0000\x07",
    ];
    for paste in pastes {
        let input = PersonInput::default();
        input.stamp(agent(), paste);

        assert!(input.holds_text(agent(), Some(RUN)), "{paste:?}");
    }
}

#[test]
fn an_answer_before_and_after_a_paste_is_still_left_out() {
    let input = PersonInput::default();
    input.stamp(
        agent(),
        &[TERMINAL_ANSWERS[0], SENT, TERMINAL_ANSWERS[1]].concat(),
    );
    input.stamp(agent(), b"\x1b[200~\x1b[201~\x1b[?2004;2$y");

    assert!(!input.holds_text(agent(), Some(RUN)));
}

const NAME_COMMAND: &str = "/rename Fix login";
const FOCUS_REPORT: &[u8] = b"\x1b[I";

/// An input whose screen shows the name command as often as `shown` says.
fn input_with_screen(shown: &Arc<Mutex<usize>>) -> PersonInput {
    let shown = Arc::clone(shown);
    PersonInput::default()
        .with_shown_texts(Box::new(move |_, _| Some(*shown.lock().expect("lock"))))
}

fn left(has_shown: bool) -> LeftCommand {
    LeftCommand::new(RUN, NAME_COMMAND.to_owned(), 0, has_shown)
}

fn hold_after_the_pause(input: &PersonInput, now: Instant) -> Option<DirectiveHold> {
    input.directive_hold_at(agent(), Some(RUN), now + PERSON_TYPING_PAUSE)
}

#[test]
fn a_click_or_a_deleted_letter_does_not_end_the_hold_of_a_left_name_command() {
    let shown = Arc::new(Mutex::new(1));
    for keys in [FOCUS_REPORT, b"x\x7f"] {
        let input = input_with_screen(&shown);
        let now = Instant::now();
        input.stamp_at(agent(), FOCUS_REPORT, now);
        input.name_command_left(agent(), left(true));
        input.stamp_at(agent(), keys, now);

        assert_eq!(
            hold_after_the_pause(&input, now),
            Some(DirectiveHold::PendingOfficeText),
            "{keys:?}"
        );
        assert!(input.holds_text(agent(), Some(RUN)));
        assert!(!input.had_no_typing(agent()));
    }
}

#[test]
fn a_key_that_sends_or_clears_the_line_ends_the_hold_of_a_left_name_command() {
    let shown = Arc::new(Mutex::new(1));
    for key in [b"\r", b"\x03", b"\x15"] {
        let input = input_with_screen(&shown);
        let now = Instant::now();
        input.name_command_left(agent(), left(true));
        input.stamp_at(agent(), key, now);
        assert_eq!(hold_after_the_pause(&input, now), None, "{key:?}");
    }
}

#[test]
fn a_left_name_command_that_is_gone_from_the_screen_for_a_while_holds_no_more() {
    let shown = Arc::new(Mutex::new(1));
    let input = input_with_screen(&shown);
    let now = Instant::now();
    input.name_command_left(agent(), left(false));
    assert!(input.holds_directives_at(agent(), Some(RUN), now));

    *shown.lock().expect("lock") = 0;
    assert!(input.holds_directives_at(agent(), Some(RUN), now));
    *shown.lock().expect("lock") = 1;
    let redrawn = now + LINE_CLEAR_AFTER;
    assert!(input.holds_directives_at(agent(), Some(RUN), redrawn));
    *shown.lock().expect("lock") = 0;
    assert!(input.holds_directives_at(agent(), Some(RUN), redrawn));
    assert!(!input.holds_directives_at(agent(), Some(RUN), redrawn + LINE_CLEAR_AFTER));
}

#[test]
fn a_left_name_command_that_never_showed_waits_for_the_person() {
    let shown = Arc::new(Mutex::new(0));
    let input = input_with_screen(&shown);
    let now = Instant::now();
    input.name_command_left(agent(), left(false));
    for seconds in [0, 5, 500] {
        assert!(input.holds_directives_at(agent(), Some(RUN), now + Duration::from_secs(seconds)));
    }
    assert!(!input.holds_directives_at(agent(), Some(NEWER_RUN), now));
}

fn pasted_into(input: &PersonInput) -> PersonActions {
    let ((), actions) = input
        .write_at_free_line(agent(), RUN, || ())
        .expect("the line is free");
    actions
}

#[test]
fn the_office_writes_only_while_the_person_does_nothing() {
    let input = PersonInput::default();
    let before = pasted_into(&input);
    assert_eq!(
        input.write_unless_person_acted(agent(), before, || "written"),
        Some("written")
    );
    // An answer of the terminal to a query of the CLI is no action.
    for answer in [&b"\x1b[12;4R"[..], TERMINAL_ANSWERS[0], TERMINAL_ANSWERS[2]] {
        input.stamp(agent(), answer);
    }
    assert!(
        input
            .write_unless_person_acted(agent(), before, || ())
            .is_some()
    );
    input.stamp(agent(), FOCUS_REPORT);
    assert!(
        input
            .write_unless_person_acted(agent(), before, || ())
            .is_none()
    );
}

/// M1 of the code review: the time of a key is taken before the key waits for
/// its turn, so it can be older than a paste that the key follows.
#[test]
fn a_key_with_an_older_time_than_the_paste_still_counts() {
    let input = PersonInput::default();
    let pressed_at = Instant::now();
    let before = pasted_into(&input);
    input.stamp_at(agent(), b"x", pressed_at);
    assert!(
        input
            .write_unless_person_acted(agent(), before, || ())
            .is_none()
    );
}

#[test]
fn the_office_puts_no_text_behind_a_person_at_the_line() {
    let now = Instant::now();
    let typed_long_ago = now.checked_sub(PERSON_TYPING_PAUSE * 2).expect("a time");
    for (keys, at) in [(&b"fix the"[..], typed_long_ago), (b"x\x7f", now)] {
        let input = PersonInput::default();
        input.stamp_at(agent(), keys, at);
        let written = input.write_at_free_line(agent(), RUN, || panic!("{keys:?}"));
        assert!(written.is_none());
    }
}
