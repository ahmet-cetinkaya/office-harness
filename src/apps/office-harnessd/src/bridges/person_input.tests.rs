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
fn a_fresh_session_had_no_input() {
    assert!(PersonInput::default().had_no_input(agent()));
}

#[test]
fn a_person_input_or_a_typed_directive_ends_had_no_input() {
    let stamped = PersonInput::default();
    stamped.stamp(agent(), SENT);
    assert!(!stamped.had_no_input(agent()));

    let directed = PersonInput::default();
    directed.directive_typed(agent());
    assert!(!directed.had_no_input(agent()));
}

#[test]
fn a_terminal_reply_is_input_but_not_typing() {
    let replied = PersonInput::default();
    replied.stamp(agent(), b"\x1b[?0u\x1b[?62;4c");
    assert!(!replied.had_no_input(agent()));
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
    assert!(input.had_no_input(agent()));

    input.stamp(agent(), SENT);
    input.session_started(agent());
    assert!(input.had_no_input(agent()));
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
    fn a_line_with_text_or_a_line_feed_is_a_submit() {
        assert_eq!(submits_after(&[b"ls\r"]), 1);
        assert_eq!(submits_after(&[b"ls\n"]), 1);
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
