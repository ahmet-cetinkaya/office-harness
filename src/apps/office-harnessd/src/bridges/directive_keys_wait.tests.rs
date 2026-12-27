// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a person types while the office sends a text (0110).

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::tests::{RecordingRuntime, locked};
use super::*;
use crate::bridges::PersonLine;
use terminal_application::common::models::RunId;

const RUN: RunId = RunId(1);
const TEXT: &str = "ship it";
const CTRL_C: &[u8] = b"\x03";
const FOCUS_REPORT: &[u8] = b"\x1b[I";
const SETTLE_LIMIT: Duration = Duration::from_secs(5);
/// Long enough for a test to act before the office gives up on the Enter.
const LONG_WAIT: Duration = Duration::from_secs(5);

/// One agent whose CLI shows what it is typed when `shows` is set, with the
/// office on the one side and the windows of the person on the other.
struct Terminal {
    agent: AgentId,
    runtime: Arc<RecordingRuntime>,
    input: PersonInput,
    writer: Arc<DirectiveWriterBridge>,
}

impl Terminal {
    fn open(shows: bool, input_line_wait: Duration) -> Self {
        Self::open_with_pause(shows, input_line_wait, Duration::ZERO)
    }

    fn open_with_pause(shows: bool, input_line_wait: Duration, enter_pause: Duration) -> Self {
        let agent = AgentId::generate();
        let runtime = Arc::new(RecordingRuntime::showing(agent, &["ready", "> "], shows));
        let input = PersonInput::default();
        let writer = Arc::new(DirectiveWriterBridge {
            runtime: runtime.clone(),
            person_input: input.clone(),
            input_line_wait,
            enter_pause,
        });
        Self {
            agent,
            runtime,
            input,
            writer,
        }
    }

    /// An input of a window, as the terminal request handles it.
    fn types(&self, keys: &[u8]) {
        let passing = self.input.receive(self.agent, keys.to_vec());
        if !passing.is_empty() {
            self.runtime
                .write_input(self.agent, &passing)
                .expect("written");
        }
    }

    fn holds_line(&self) -> Box<dyn HeldLine> {
        self.writer
            .hold_line(self.agent, false)
            .expect("a free line")
    }

    /// The office types on a thread of its own; ends when the text is out.
    fn office_types(&self) -> thread::JoinHandle<Result<Delivery, String>> {
        let line = self.holds_line();
        let (writer, agent) = (Arc::clone(&self.writer), self.agent);
        let typing = thread::spawn(move || {
            let _line = line;
            writer.deliver(agent, TEXT)
        });
        wait_until("the text", || !locked(&self.runtime.pasted).is_empty());
        typing
    }

    fn written(&self) -> Vec<String> {
        locked(&self.runtime.written)
            .iter()
            .map(|(_, bytes)| String::from_utf8_lossy(bytes).into_owned())
            .collect()
    }

    fn wait_for_written(&self, expected: &[&str]) {
        wait_until("the input", || self.written().len() >= expected.len());
        assert_eq!(self.written(), expected);
    }

    fn is_over(&self) -> bool {
        self.input.sending_of(self.agent).is_none()
    }
}

fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let deadline = Instant::now() + SETTLE_LIMIT;
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn keys_that_come_while_the_office_types_follow_its_enter_one_by_one() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let line = terminal.holds_line();
    for keys in ["h", "i", "\r"] {
        terminal.types(keys.as_bytes());
    }
    assert_eq!(terminal.written(), Vec::<String>::new());

    assert_eq!(
        terminal.writer.deliver(terminal.agent, TEXT),
        Ok(Delivery::Submitted)
    );

    terminal.wait_for_written(&["\r", "h", "i", "\r"]);
    drop(line);
    wait_until("the end", || terminal.is_over());
    terminal.types(b"later");
    terminal.wait_for_written(&["\r", "h", "i", "\r", "later"]);
}

/// `codex` takes an Enter within 120 ms after fast keys for a line break, and
/// counts from the moment it reads them.
#[test]
fn an_enter_waits_until_the_kept_text_shows_so_that_it_is_no_part_of_a_paste() {
    const PASTE_WINDOW: Duration = Duration::from_millis(120);
    for enter_is_kept in [true, false] {
        let terminal = Terminal::open(true, LONG_WAIT);
        let line = terminal.holds_line();
        for key in ["a", "b", "c"] {
            terminal.types(key.as_bytes());
        }
        if enter_is_kept {
            terminal.types(b"\r");
        }
        drop(line);
        wait_until("the keys", || terminal.written().len() == 3);
        if !enter_is_kept {
            terminal.types(b"\r");
        }
        thread::sleep(Duration::from_millis(300));
        assert_eq!(terminal.written(), ["a", "b", "c"], "{enter_is_kept}");

        let shown = Instant::now();
        terminal.runtime.show("abc");

        terminal.wait_for_written(&["a", "b", "c", "\r"]);
        assert!(shown.elapsed() >= PASTE_WINDOW, "{enter_is_kept}");
    }
}

#[test]
fn an_enter_follows_kept_text_that_never_shows() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let line = terminal.holds_line();
    for key in ["a", "b", "c", "\r", "\r"] {
        terminal.types(key.as_bytes());
    }

    drop(line);

    terminal.wait_for_written(&["a", "b", "c", "\r", "\r"]);
}

#[test]
fn the_keys_of_two_windows_arrive_complete_and_in_their_order() {
    const KEYS_OF_A_WINDOW: u8 = 100;
    let terminal = Terminal::open(false, Duration::from_millis(100));
    let typing = terminal.office_types();
    thread::scope(|windows| {
        for first in [0x30_u8, 0x31] {
            let terminal = &terminal;
            windows.spawn(move || {
                for number in 0..KEYS_OF_A_WINDOW {
                    terminal.types(&[first, b'a' + number / 10, b'a' + number % 10]);
                }
            });
        }
    });
    assert_eq!(typing.join().expect("typed"), Ok(Delivery::Unsubmitted));

    wait_until("the end", || terminal.is_over());
    let written = terminal.written();
    assert_eq!(written.len(), usize::from(KEYS_OF_A_WINDOW) * 2);
    for window in ['0', '1'] {
        let of_window: Vec<&String> = written.iter().filter(|it| it.starts_with(window)).collect();
        assert_eq!(of_window.len(), usize::from(KEYS_OF_A_WINDOW));
        assert!(of_window.is_sorted(), "{of_window:?}");
    }
}

#[test]
fn keys_follow_a_text_that_never_shows_and_no_enter_of_the_office_comes() {
    let terminal = Terminal::open(false, Duration::from_millis(60));
    let typing = terminal.office_types();
    terminal.types(b"x");

    assert_eq!(typing.join().expect("typed"), Ok(Delivery::Unsubmitted));

    terminal.wait_for_written(&["x"]);
}

#[test]
fn an_enter_that_follows_a_left_text_ends_its_wait() {
    let terminal = Terminal::open(false, Duration::from_millis(60));
    let typing = terminal.office_types();
    terminal.types(b"\r");
    let _ = typing.join().expect("typed");
    terminal.wait_for_written(&["\r"]);
    wait_until("the end", || terminal.is_over());

    assert_eq!(
        terminal.input.directive_hold(terminal.agent, Some(RUN)),
        Some(super::super::DirectiveHold::PersonTyped)
    );
    assert!(!terminal.input.holds_text(terminal.agent, Some(RUN)));
}

#[test]
fn keys_arrive_when_the_office_types_nothing_after_all() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let line = terminal.holds_line();
    terminal.types(b"x");

    drop(line);

    terminal.wait_for_written(&["x"]);
    assert!(locked(&terminal.runtime.pasted).is_empty());
}

#[test]
fn a_new_session_gets_none_of_the_kept_keys() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let line = terminal.holds_line();
    terminal.types(b"x");
    terminal.input.session_started(terminal.agent);

    assert!(terminal.writer.deliver(terminal.agent, TEXT).is_ok());
    drop(line);

    thread::sleep(Duration::from_millis(50));
    assert_eq!(terminal.written(), ["\r"]);
}

/// A kept Enter waits up to a second, and the session can end in that time.
#[test]
fn a_kept_key_of_an_ended_session_is_no_typing_in_the_next_one() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let line = terminal.holds_line();
    terminal.types(b"x");
    terminal.types(b"\r");
    drop(line);
    terminal.wait_for_written(&["x"]);
    terminal.input.session_started(terminal.agent);

    thread::sleep(Duration::from_millis(300));

    assert_eq!(terminal.input.since_last_input(terminal.agent), None);
    assert_eq!(terminal.written(), ["x"]);
}

#[test]
fn ctrl_c_before_the_text_types_nothing_of_it() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let _line = terminal.holds_line();
    terminal.types(CTRL_C);

    let delivery = terminal.writer.deliver(terminal.agent, TEXT);

    assert!(delivery.expect_err("nothing typed").contains("Ctrl+C"));
    assert!(locked(&terminal.runtime.pasted).is_empty());
    terminal.wait_for_written(&["\u{3}"]);
}

#[test]
fn ctrl_c_before_the_enter_comes_at_once_and_no_enter_follows() {
    // A click into the terminal sends a change of the focus first.
    for earlier in [None, Some(FOCUS_REPORT)] {
        let terminal = Terminal::open(false, LONG_WAIT);
        let typing = terminal.office_types();
        if let Some(earlier) = earlier {
            terminal.types(earlier);
        }
        let pressed = Instant::now();
        terminal.types(CTRL_C);

        let expected: &[&str] = match earlier {
            Some(_) => &["\u{1b}[I", "\u{3}"],
            None => &["\u{3}"],
        };
        terminal.wait_for_written(expected);
        assert!(pressed.elapsed() < Duration::from_millis(500));
        assert_eq!(typing.join().expect("typed"), Ok(Delivery::Interrupted));
        assert_eq!(terminal.written(), expected);
        wait_until("the end", || terminal.is_over());
        assert!(!terminal.input.holds_text(terminal.agent, Some(RUN)));
    }
}

#[test]
fn ctrl_c_in_the_pause_before_the_enter_stops_it() {
    let terminal = Terminal::open_with_pause(true, LONG_WAIT, LONG_WAIT);
    let typing = terminal.office_types();
    terminal.types(CTRL_C);

    terminal.wait_for_written(&["\u{3}"]);
    assert_eq!(typing.join().expect("typed"), Ok(Delivery::Interrupted));
}

/// A menu or a question can open over the input line in the pause.
#[test]
fn a_text_that_is_gone_after_the_pause_gets_no_enter() {
    let terminal = Terminal::open_with_pause(true, Duration::ZERO, Duration::from_secs(1));
    let typing = terminal.office_types();
    terminal.runtime.cover_line();

    assert_eq!(typing.join().expect("typed"), Ok(Delivery::Unsubmitted));
    assert_eq!(terminal.written(), Vec::<String>::new());
}

/// A kept message answers a question of the agent when it goes out, not when
/// the person typed it.
#[test]
fn a_kept_line_counts_as_a_message_after_the_enter_of_the_office() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let lines = Arc::new(Mutex::new(Vec::new()));
    let (heard, runtime) = (Arc::clone(&lines), Arc::clone(&terminal.runtime));
    terminal
        .input
        .set_person_line_listener(Box::new(move |_, line| {
            let written = locked(&runtime.written).len();
            locked(&heard).push((line, written));
        }));
    let line = terminal.holds_line();
    for keys in ["h", "i", "\r"] {
        terminal.types(keys.as_bytes());
    }
    assert!(locked(&lines).is_empty());

    assert_eq!(
        terminal.writer.deliver(terminal.agent, TEXT),
        Ok(Delivery::Submitted)
    );
    drop(line);

    terminal.wait_for_written(&["\r", "h", "i", "\r"]);
    let after_the_office_and_two_keys = 3;
    assert_eq!(
        *locked(&lines),
        [(PersonLine::Own, after_the_office_and_two_keys)]
    );
}

#[test]
fn ctrl_c_behind_a_key_waits_behind_it() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let _line = terminal.holds_line();
    terminal.types(b"x");
    terminal.types(CTRL_C);

    assert_eq!(
        terminal.writer.deliver(terminal.agent, TEXT),
        Ok(Delivery::Submitted)
    );

    terminal.wait_for_written(&["\r", "x", "\u{3}"]);
}

#[test]
fn an_answer_of_the_terminal_never_waits_and_the_key_beside_it_does() {
    let terminal = Terminal::open(true, LONG_WAIT);
    let line = terminal.holds_line();

    terminal.types(b"\x1b[0nx");

    assert_eq!(terminal.written(), ["\u{1b}[0n"]);
    drop(line);
    terminal.wait_for_written(&["\u{1b}[0n", "x"]);
}

#[test]
fn a_line_that_a_person_uses_is_not_free() {
    let terminal = Terminal::open(true, LONG_WAIT);
    terminal.types(b"x");
    assert!(terminal.writer.hold_line(terminal.agent, false).is_none());
    assert!(terminal.writer.hold_line(terminal.agent, true).is_none());
}

#[test]
fn a_waiting_startup_prompt_leaves_the_line_free_for_a_task_only() {
    let terminal = Terminal::open(true, LONG_WAIT);
    terminal.input.office_text_left(terminal.agent, RUN);
    assert!(terminal.writer.hold_line(terminal.agent, false).is_none());
    assert!(terminal.writer.hold_line(terminal.agent, true).is_some());
}

/// SC-009: the kept input runs out while a key repeats and the wheel turns.
#[test]
fn kept_input_runs_out_while_more_input_comes() {
    // The goal is 1 second; a busy machine gets more.
    const RUNS_OUT_WITHIN: Duration = Duration::from_secs(3);
    let terminal = Terminal::open(false, Duration::from_secs(1));
    let typing = terminal.office_types();
    let (is_done, typed) = (AtomicBool::new(false), AtomicUsize::new(0));
    thread::scope(|person| {
        for (input, period) in [(&b"j"[..], 33), (&b"\x1b[<65;1;1M"[..], 16)] {
            let (terminal, is_done, typed) = (&terminal, &is_done, &typed);
            person.spawn(move || {
                while !is_done.load(Ordering::Relaxed) {
                    terminal.types(input);
                    typed.fetch_add(1, Ordering::Relaxed);
                    thread::sleep(Duration::from_millis(period));
                }
            });
        }
        let _ = typing.join().expect("typed");
        let ended = Instant::now();
        let kept = typed.load(Ordering::Relaxed);
        while terminal.written().len() < kept && ended.elapsed() < SETTLE_LIMIT {
            thread::sleep(Duration::from_millis(1));
        }
        let ran_out_after = ended.elapsed();
        is_done.store(true, Ordering::Relaxed);
        assert!(kept > 0);
        assert!(ran_out_after < RUNS_OUT_WITHIN, "{ran_out_after:?}");
    });
    wait_until("the end", || terminal.is_over());
}

/// SC-006: a key at the moment of the check never stands before the text.
#[test]
fn a_key_at_the_moment_of_the_check_never_joins_the_text() {
    const MOMENTS: u64 = 200;
    let (mut keys_first, mut texts_first) = (0, 0);
    for moment in 0..MOMENTS {
        let terminal = Terminal::open(true, LONG_WAIT);
        let start = std::sync::Barrier::new(2);
        let lead = Duration::from_micros(moment);
        let is_typed = thread::scope(|both| {
            both.spawn(|| {
                start.wait();
                if moment % 2 == 0 {
                    thread::sleep(lead);
                }
                terminal.types(b"x");
            });
            start.wait();
            if moment % 2 == 1 {
                thread::sleep(lead);
            }
            let line = terminal.writer.hold_line(terminal.agent, false);
            line.is_some_and(|_line| {
                terminal.writer.deliver(terminal.agent, TEXT) == Ok(Delivery::Submitted)
            })
        });
        if is_typed {
            texts_first += 1;
            terminal.wait_for_written(&["\r", "x"]);
        } else {
            keys_first += 1;
            terminal.wait_for_written(&["x"]);
            assert!(locked(&terminal.runtime.pasted).is_empty());
        }
    }
    println!("keys first {keys_first}, texts first {texts_first}");
    assert!(keys_first >= 20 && texts_first >= 20);
}
