// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Runs the real runtime against the fixture child in a PTY. Tests that need
//! raw keyboard input are Unix only: the fixture cannot set Windows console
//! modes without `unsafe` code.

mod support;

use std::time::{Duration, Instant};

use kernel::{AgentId, StreamRedactor, TextRedactor};
use support::{
    Client, QUIET_PERIOD, RecordingSink, Release, limits, runtime_in, size, spawn_fixture,
    spawn_fixture_scanning, wait_until,
};
#[cfg(unix)]
use support::{process_is_alive, spawn_program};
use tempfile::TempDir;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_domain::events::{ProgramState, TerminalEvent};
use terminal_infrastructure::services::OutputStore;

const GRACE: Duration = Duration::from_millis(300);
/// The runtime reports the last line at most once per this interval.
const LINE_REPORT_INTERVAL: Duration = Duration::from_secs(1);
const REPORT_INTERVAL_MARGIN: Duration = Duration::from_millis(100);
/// The soonest that a test sees the end of a question after it saw no line:
/// the end comes after a second, and the look at the line may be late.
const SOONEST_QUESTION_END: Duration = Duration::from_millis(500);
/// How late a quiet period may be seen on a slow runner.
#[cfg(unix)]
const QUIET_PERIOD_LATENESS: Duration = Duration::from_secs(1);

#[cfg(unix)]
#[test]
fn keys_reach_the_child_unchanged() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    spawn_fixture(&runtime, agent, &["keys"]);
    let client = Client::attach(&runtime, agent, size(80, 24));
    wait_until("the child to be ready", || client.text().contains("READY"));

    for keys in [&b"\x03"[..], b"\x1b[A", b"\x1b[B", b"\r"] {
        runtime.write_input(agent, keys).expect("write");
    }
    wait_until("every key to arrive", || {
        let text = client.text();
        ["KEY:03", "KEY:1b", "KEY:5b", "KEY:41", "KEY:42", "KEY:0d"]
            .iter()
            .all(|key| text.contains(key))
    });
    runtime.write_input(agent, b"q").expect("write");
    wait_until("the exit", || sink.has_exited());
}

#[test]
fn an_attach_after_a_full_screen_draw_redraws_that_view() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, _sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    spawn_fixture(&runtime, agent, &["altscreen"]);
    wait_until("the draw to be recorded", || {
        let probe = Client::attach(&runtime, agent, size(80, 24));
        let drawn = probe.text().contains("FULLSCREEN-MARKER");
        runtime.detach(agent, probe.subscription.expect("running terminal"));
        drawn
    });

    let late = Client::attach(&runtime, agent, size(80, 24));
    let text = late.text();
    assert!(text.contains("FULLSCREEN-MARKER"));
    assert!(text.contains("\x1b[?1049h"), "the alternate screen is on");
    runtime.stop(agent, GRACE).expect("stop");
}

#[test]
fn output_that_arrives_during_the_attach_appears_exactly_once() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(10_000));
    let agent = AgentId::generate();
    spawn_fixture(&runtime, agent, &["counter", "300", "3"]);
    std::thread::sleep(Duration::from_millis(150));
    let client = Client::attach(&runtime, agent, size(80, 24));
    wait_until("the last line", || client.text().contains("DONE"));

    let text = client.text();
    for line in 0..300 {
        let token = format!("L{line:03}.");
        assert_eq!(text.matches(&token).count(), 1, "{token}");
    }
    wait_until("the exit", || sink.has_exited());
}

#[cfg(unix)]
#[test]
fn a_resize_reaches_the_child_and_a_repeat_sends_nothing() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, _sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    spawn_fixture(&runtime, agent, &["size"]);
    let client = Client::attach(&runtime, agent, size(80, 24));
    wait_until("the first size", || client.text().contains("SIZE:24 80"));

    assert!(runtime.resize(agent, size(100, 30)).expect("resize"));
    wait_until("the new size", || client.text().contains("SIZE:30 100"));
    assert!(!runtime.resize(agent, size(100, 30)).expect("resize"));
    runtime.stop(agent, GRACE).expect("stop");
}

#[test]
fn output_is_recorded_without_a_client_and_survives_a_server_restart() {
    let folder = TempDir::new().expect("temp folder");
    let agent = AgentId::generate();
    let saved_key = {
        let (runtime, sink) = runtime_in(folder.path(), limits(1000));
        let key = spawn_fixture(&runtime, agent, &["counter", "50", "2"]);
        wait_until("the exit", || sink.has_exited());
        key
    };

    let (restarted, _sink) = runtime_in(folder.path(), limits(1000));
    let attachment = restarted
        .attach(
            agent,
            Some(&saved_key),
            size(80, 24),
            std::sync::Arc::new(support_null()),
        )
        .expect("attach saved output");
    assert!(attachment.subscription.is_none());
    let text = String::from_utf8_lossy(&attachment.snapshot);
    assert!(text.contains("DONE") && text.contains("L049."));
}

/// The program draws its box again with the cursor moved up by one row. In a
/// narrower terminal each side of the box takes two rows, so the same moves
/// would write into the side.
#[cfg(unix)]
#[test]
fn the_drawing_of_a_run_that_is_over_shows_whole_in_a_narrower_terminal() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let key = spawn_fixture(&runtime, agent, &["box"]);
    wait_until("the exit", || sink.has_exited());

    let attachment = runtime
        .attach(
            agent,
            Some(&key),
            size(30, 24),
            std::sync::Arc::new(support_null()),
        )
        .expect("attach saved output");

    let mut shown = vt100::Parser::new(size(30, 24).rows(), size(30, 24).columns(), 0);
    shown.process(&attachment.snapshot);
    let side = "-".repeat(40);
    assert_eq!(
        shown.screen().contents().trim_end(),
        format!("{side}\n> hello\n{side}")
    );
}

/// Knows its value only after the program wrote `DONE`, as when the person
/// saves a secret during a session.
struct LearnsAtTheEnd;

impl TextRedactor for LearnsAtTheEnd {
    fn redact_text(&self, text: &str) -> String {
        text.to_owned()
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        Box::new(LateStream { is_known: false })
    }
}

struct LateStream {
    is_known: bool,
}

impl StreamRedactor for LateStream {
    fn push(&mut self, bytes: &[u8]) -> Vec<u8> {
        let text = String::from_utf8_lossy(bytes);
        if self.is_known {
            return text.replace("L000.", "[secret A]").into_bytes();
        }
        self.is_known = text.contains("DONE");
        bytes.to_vec()
    }

    fn finish(&mut self) -> Vec<u8> {
        Vec::new()
    }
}

#[test]
fn a_value_saved_during_the_run_is_not_in_the_kept_output() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let runtime = runtime.with_redactor(std::sync::Arc::new(LearnsAtTheEnd));
    let agent = AgentId::generate();
    let key = spawn_fixture(&runtime, agent, &["counter", "20", "1"]);
    wait_until("the exit", || sink.has_exited());

    let attachment = runtime
        .attach(
            agent,
            Some(&key),
            size(80, 24),
            std::sync::Arc::new(support_null()),
        )
        .expect("attach saved output");

    let text = String::from_utf8_lossy(&attachment.snapshot);
    assert!(
        text.contains("[secret A]") && text.contains("L019."),
        "{text}"
    );
    assert!(!text.contains("L000."), "{text}");
}

/// `ConPTY` writes screen or cursor sequences when the child exits, and that
/// counts as output after the quiet period. It is real platform behavior, so
/// Windows accepts one `OutputResumed` directly before `Exited`.
fn without_exit_output_on_windows(mut events: Vec<TerminalEvent>) -> Vec<TerminalEvent> {
    let exit_position = events.len().saturating_sub(1);
    if cfg!(windows)
        && exit_position > 0
        && events[exit_position - 1] == TerminalEvent::OutputResumed
    {
        events.remove(exit_position - 1);
    }
    events
}

fn quiet_periods(sink: &RecordingSink) -> usize {
    sink.events()
        .iter()
        .filter(|event| **event == TerminalEvent::QuietPeriod)
        .count()
}

#[test]
fn events_follow_the_child() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let signals = TempDir::new().expect("signal folder");
    let exit = Release::in_folder(signals.path(), "exit");
    spawn_fixture(&runtime, agent, &["exit-on-file", exit.argument(), "7"]);
    // The child stays silent until released, so the quiet period is reported
    // before the exit however slowly the monitor thread is scheduled.
    wait_until("the quiet period", || quiet_periods(&sink) == 1);
    exit.signal();
    wait_until("the exit", || sink.has_exited());
    assert_eq!(
        without_exit_output_on_windows(sink.events()),
        [
            TerminalEvent::FirstOutput,
            TerminalEvent::QuietPeriod,
            TerminalEvent::Exited { exit_code: 7 }
        ]
    );
}

/// The events of a child that shows a question until it is answered, and
/// whether the question stood before and after the answer.
fn events_of_a_question(sign: &str) -> (Vec<TerminalEvent>, [Option<bool>; 2]) {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let signals = TempDir::new().expect("signal folder");
    let answer = Release::in_folder(signals.path(), "answer");
    let exit = Release::in_folder(signals.path(), "exit");
    spawn_fixture(
        &runtime,
        agent,
        &["question", sign, answer.argument(), exit.argument()],
    );
    wait_until("the question", || {
        sink.events().contains(&TerminalEvent::QuestionShown)
    });
    let before = runtime.question_stands(agent);
    answer.signal();
    wait_until("the end of the question", || {
        sink.events().contains(&TerminalEvent::QuestionGone)
    });
    let after = runtime.question_stands(agent);
    exit.signal();
    wait_until("the exit", || sink.has_exited());
    (sink.events(), [before, after])
}

#[test]
fn a_question_beside_a_moving_sign_is_shown_before_any_quiet_period() {
    let (events, stands) = events_of_a_question("moving");
    let position = |wanted| events.iter().position(|event| *event == wanted);
    let shown = position(TerminalEvent::QuestionShown).expect("shown");
    // A runner that stalls can make the child look quiet, but never before
    // the question that stood for as long.
    assert!(
        position(TerminalEvent::QuietPeriod).is_none_or(|quiet| shown < quiet),
        "{events:?}"
    );
    assert_eq!(stands, [Some(true), Some(false)]);
}

#[test]
fn a_still_question_is_shown_before_the_quiet_period_that_ends_with_it() {
    let (events, _) = events_of_a_question("still");
    assert!(
        events.starts_with(&[
            TerminalEvent::FirstOutput,
            TerminalEvent::QuestionShown,
            TerminalEvent::QuietPeriod,
        ]),
        "{events:?}"
    );
}

#[test]
fn the_question_on_request_is_found_at_once_ends_after_a_second_and_moves_no_event() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    assert_eq!(runtime.screen_question(agent), None);
    let signals = TempDir::new().expect("signal folder");
    let answer = Release::in_folder(signals.path(), "answer");
    let exit = Release::in_folder(signals.path(), "exit");
    spawn_fixture(
        &runtime,
        agent,
        &["question", "still", answer.argument(), exit.argument()],
    );
    let client = Client::attach(&runtime, agent, size(80, 24));
    // No pause between two looks, so the monitor has not looked yet.
    while !client.text().contains("[y/N]") {
        std::thread::yield_now();
    }
    let drawn = runtime.screen_question(agent).expect("it runs");
    assert_eq!(
        (drawn.number, drawn.shows, drawn.is_over),
        (1, true, false),
        "{:?}",
        sink.events()
    );
    assert_eq!(runtime.current_run(agent), Some(drawn.run));
    wait_until("the question to stand", || {
        let _ = runtime.screen_question(agent);
        sink.events().contains(&TerminalEvent::QuietPeriod)
    });

    answer.signal();
    wait_until("the question to leave", || {
        runtime.screen_question(agent).is_some_and(|it| !it.shows)
    });
    let left = Instant::now();
    wait_until("the question to be over", || {
        runtime.screen_question(agent).is_some_and(|it| it.is_over)
    });
    assert!(left.elapsed() >= SOONEST_QUESTION_END);
    wait_until("the end of the question", || {
        sink.events().contains(&TerminalEvent::QuestionGone)
    });
    exit.signal();
    wait_until("the exit", || sink.has_exited());

    let events = sink.events();
    assert!(
        events.starts_with(&[
            TerminalEvent::FirstOutput,
            TerminalEvent::QuestionShown,
            TerminalEvent::QuietPeriod,
        ]),
        "{events:?}"
    );
    let count = |wanted| events.iter().filter(|event| **event == wanted).count();
    assert_eq!(count(TerminalEvent::QuestionShown), 1);
    assert_eq!(count(TerminalEvent::QuestionGone), 1);
    assert_eq!(runtime.screen_question(agent), None);
}

#[test]
fn output_after_a_quiet_period_is_reported_once_for_the_change_not_for_each_chunk() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let signals = TempDir::new().expect("signal folder");
    let resume = Release::in_folder(signals.path(), "resume");
    let exit = Release::in_folder(signals.path(), "exit");
    spawn_fixture(
        &runtime,
        agent,
        &["pause-resume", resume.argument(), exit.argument()],
    );
    wait_until("the first quiet period", || quiet_periods(&sink) == 1);
    resume.signal();
    wait_until("the last work line", || {
        runtime
            .screen(agent)
            .is_some_and(|screen| screen.rows.iter().any(|row| row.contains("SEVEN")))
    });
    // The quiet time rules out a quiet period from before the last line,
    // whose resume the runtime may not have published yet.
    wait_until("the quiet after the work", || {
        runtime
            .quiet_for(agent)
            .is_some_and(|silent| silent >= QUIET_PERIOD)
            && sink.events().last() == Some(&TerminalEvent::QuietPeriod)
    });
    exit.signal();
    wait_until("the exit", || sink.has_exited());
    let events = without_exit_output_on_windows(sink.events());
    assert!(
        events.starts_with(&[
            TerminalEvent::FirstOutput,
            TerminalEvent::QuietPeriod,
            TerminalEvent::OutputResumed,
        ]),
        "{events:?}"
    );
    assert!(
        events.ends_with(&[
            TerminalEvent::QuietPeriod,
            TerminalEvent::Exited { exit_code: 0 }
        ]),
        "{events:?}"
    );
    // A runner that stalls longer than the quiet period can split the work
    // into two runs, but no run is reported more than once.
    assert!(
        events.windows(2).all(|pair| pair[0] != pair[1]),
        "{events:?}"
    );
}

/// Unix only: the Windows pseudoconsole draws the screen itself, so a clear
/// of the screen can reach the reader as new rows. The recorded stream test
/// of the screen copy and the in-place variant below cover the rule on every
/// system.
#[cfg(unix)]
#[test]
fn an_idle_child_that_only_redraws_stays_quiet() {
    assert_redraws_stay_quiet("idle-redraw");
}

/// Draws over the same screen without a clear, which the Windows
/// pseudoconsole renders as no change too.
#[test]
fn an_idle_child_that_redraws_in_place_stays_quiet() {
    assert_redraws_stay_quiet("idle-redraw-in-place");
}

fn assert_redraws_stay_quiet(fixture_mode: &str) {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let signals = TempDir::new().expect("signal folder");
    let redraw = Release::in_folder(signals.path(), "redraw");
    let exit = Release::in_folder(signals.path(), "exit");
    spawn_fixture(
        &runtime,
        agent,
        &[fixture_mode, redraw.argument(), exit.argument()],
    );
    wait_until("the quiet period", || quiet_periods(&sink) == 1);
    let released = Instant::now();
    redraw.signal();
    wait_until("the hint after the redraws", || {
        runtime
            .screen(agent)
            .is_some_and(|screen| screen.rows.iter().any(|row| row.contains("hint")))
    });
    // Neither the redraws nor the one hint ended the quiet.
    let silent = runtime.quiet_for(agent).expect("a running child");
    assert!(silent >= released.elapsed(), "{silent:?}");
    exit.signal();
    wait_until("the exit", || sink.has_exited());
    assert_eq!(
        without_exit_output_on_windows(sink.events()),
        [
            TerminalEvent::FirstOutput,
            TerminalEvent::QuietPeriod,
            TerminalEvent::Exited { exit_code: 0 }
        ]
    );
}

#[test]
fn the_quiet_time_grows_in_silence_restarts_with_output_and_ends_with_the_child() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let signals = TempDir::new().expect("signal folder");
    let resume = Release::in_folder(signals.path(), "resume");
    let exit = Release::in_folder(signals.path(), "exit");
    spawn_fixture(
        &runtime,
        agent,
        &["pause-resume", resume.argument(), exit.argument()],
    );
    wait_until("the first quiet period", || quiet_periods(&sink) == 1);
    let silent = runtime.quiet_for(agent).expect("a running child");
    assert!(silent >= QUIET_PERIOD, "{silent:?}");

    // The output that ends the silence comes after the release, so the
    // quiet time can be at most the time since the release.
    let released = Instant::now();
    resume.signal();
    wait_until("the resumed output", || {
        sink.events().contains(&TerminalEvent::OutputResumed)
    });
    let after_output = runtime.quiet_for(agent).expect("a running child");
    assert!(after_output <= released.elapsed(), "{after_output:?}");

    exit.signal();
    wait_until("the exit", || sink.has_exited());
    wait_until("the child to stop running", || !runtime.is_running(agent));
    assert_eq!(runtime.quiet_for(agent), None);
}

#[cfg(unix)]
#[test]
fn stop_ends_a_child_that_ignores_the_request_and_its_grandchild() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let script = "trap '' TERM; sleep 300 & echo GRANDCHILD:$!; while :; do sleep 1; done";
    spawn_program(&runtime, agent, "/bin/sh", &["-c", script]);
    let client = Client::attach(&runtime, agent, size(80, 24));
    wait_until("the grandchild id", || {
        client.text().contains("GRANDCHILD:")
    });
    let text = client.text();
    let digits: String = text
        .split("GRANDCHILD:")
        .nth(1)
        .expect("marker")
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let grandchild: u32 = digits.parse().expect("process id");
    assert!(process_is_alive(grandchild));

    runtime.stop(agent, GRACE).expect("stop");
    wait_until("the exit event", || sink.has_exited());
    wait_until("the grandchild to end", || !process_is_alive(grandchild));
    assert!(!runtime.is_running(agent));
}

#[test]
fn output_above_the_limit_drops_the_oldest_output_and_reports_it() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(50));
    let agent = AgentId::generate();
    let signals = TempDir::new().expect("signal folder");
    let start = Release::in_folder(signals.path(), "start");
    let key = spawn_fixture(
        &runtime,
        agent,
        &["counter-on-file", start.argument(), "300", "2"],
    );
    // Attached before the first line, so the client sees every drop notice.
    let client = Client::attach(&runtime, agent, size(80, 24));
    start.signal();
    wait_until("the exit", || sink.has_exited());

    assert!(client.dropped_notices() > 0);
    let saved = OutputStore::read_saved(folder.path(), &key)
        .expect("read")
        .expect("file exists");
    let saved = String::from_utf8_lossy(&saved);
    assert!(!saved.contains("L000."));
    assert!(saved.contains("L299."));
}

#[cfg(unix)]
#[test]
fn two_clients_receive_the_output_and_both_can_type() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    spawn_fixture(&runtime, agent, &["keys"]);
    let first = Client::attach(&runtime, agent, size(80, 24));
    let second = Client::attach(&runtime, agent, size(100, 30));
    wait_until("the child to be ready", || first.text().contains("READY"));

    runtime
        .write_input(agent, b"a")
        .expect("write from the first client");
    runtime
        .write_input(agent, b"b")
        .expect("write from the second client");
    wait_until("both keys on both clients", || {
        [&first, &second]
            .iter()
            .all(|client| client.text().contains("KEY:61") && client.text().contains("KEY:62"))
    });

    // The second attach resized to 100x30 last, so that size is the current one.
    assert!(!runtime.resize(agent, size(100, 30)).expect("resize"));
    assert!(runtime.resize(agent, size(80, 24)).expect("resize"));
    runtime.write_input(agent, b"q").expect("write");
    wait_until("the exit", || sink.has_exited());
}

#[cfg(unix)]
#[test]
fn a_cursor_query_is_answered_with_no_client_attached() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let key = spawn_fixture(&runtime, agent, &["query"]);
    wait_until("the exit", || sink.has_exited());
    let saved = OutputStore::read_saved(folder.path(), &key)
        .expect("read")
        .expect("file exists");
    // The cursor stands at row 2, column 1 after the first line: ESC [ 2 ; 1 R.
    assert!(String::from_utf8_lossy(&saved).contains("GOT:1b5b323b3152"));
}

#[cfg(unix)]
#[test]
fn a_query_split_across_two_reads_gets_one_answer() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let key = spawn_fixture(&runtime, agent, &["query-split"]);
    wait_until("the exit", || sink.has_exited());
    let saved = OutputStore::read_saved(folder.path(), &key)
        .expect("read")
        .expect("file exists");
    assert!(String::from_utf8_lossy(&saved).contains("REPLIES:1\r\n"));
}

fn support_null() -> impl terminal_application::common::interfaces::OutputSubscriber {
    struct Null;
    impl terminal_application::common::interfaces::OutputSubscriber for Null {
        fn deliver(
            &self,
            _output: terminal_application::common::models::LiveOutput,
        ) -> terminal_application::common::models::DeliveryStatus {
            terminal_application::common::models::DeliveryStatus::Closed
        }
    }
    Null
}

#[test]
fn a_command_that_cannot_start_keeps_the_saved_output_of_the_last_session() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let key = spawn_fixture(&runtime, agent, &["counter", "20", "1"]);
    wait_until("the exit", || sink.has_exited());

    let missing = folder.path().join("no-such-program");
    let request = terminal_application::common::models::SpawnTerminalRequest {
        agent_id: agent,
        program: missing.to_string_lossy().into_owned(),
        arguments: Vec::new(),
        working_folder: std::env::temp_dir(),
        environment: Vec::new(),
        size: size(80, 24),
        output_key: key.clone(),
        scan_program_status: false,
    };
    assert!(runtime.spawn(&request).is_err());

    let saved = OutputStore::read_saved(folder.path(), &key)
        .expect("read")
        .expect("the earlier output is still there");
    assert!(String::from_utf8_lossy(&saved).contains("DONE"));
}

#[test]
fn the_last_line_is_reported_when_it_changes_and_throttled_after() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let started = Instant::now();
    spawn_fixture(&runtime, agent, &["progress"]);
    // A slow runner can start the child late, so the redraws may straddle a
    // report window. The test waits for the final text instead of assuming
    // which window it lands in.
    wait_until("the last redraw to be reported", || {
        sink.lines().last() == Some(&"PROGRESS:9%".to_owned())
    });
    let reports_at_final_line = sink.lines().len();
    // The screen no longer changes, so a whole report interval later there
    // is still no further report.
    std::thread::sleep(LINE_REPORT_INTERVAL + REPORT_INTERVAL_MARGIN);
    let reports = sink.lines();
    assert_eq!(
        reports.len(),
        reports_at_final_line,
        "an unchanged screen is not reported again: {reports:?}"
    );
    // The first report is immediate and each later one waits a full interval,
    // so the count never outgrows the intervals that have elapsed.
    let intervals_elapsed =
        usize::try_from(started.elapsed().as_millis() / LINE_REPORT_INTERVAL.as_millis())
            .expect("a small count");
    assert!(
        reports.len() <= intervals_elapsed + 1,
        "the throttle holds back more than one report per interval: {reports:?}"
    );
    runtime.stop(agent, GRACE).expect("stop");
}

#[test]
fn a_bell_from_the_child_becomes_one_bell_event() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    spawn_fixture(&runtime, agent, &["lines"]);
    runtime
        .write_input(agent, b"a")
        .expect("write to confirm the child reads");
    wait_until("the child to be reading", || !sink.lines().is_empty());
    runtime.write_input(agent, b"b").expect("ring the bell");
    wait_until("the bell to be reported", || {
        sink.events()
            .iter()
            .any(|event| matches!(event, TerminalEvent::Bell))
    });
    let bells = sink
        .events()
        .iter()
        .filter(|event| matches!(event, TerminalEvent::Bell))
        .count();
    assert_eq!(bells, 1);
    runtime.stop(agent, GRACE).expect("stop");
}

#[test]
fn the_runtime_refuses_an_unsafe_batch_script_whoever_calls_it() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, _sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let request = terminal_application::common::models::SpawnTerminalRequest {
        agent_id: agent,
        program: "tool.cmd".to_owned(),
        arguments: vec!["50%".to_owned()],
        working_folder: std::env::temp_dir(),
        environment: Vec::new(),
        size: size(80, 24),
        output_key: terminal_domain::value_objects::OutputKey::parse("x").expect("key"),
        scan_program_status: false,
    };
    assert!(matches!(
        runtime.spawn(&request),
        Err(terminal_application::common::errors::TerminalRuntimeError::Invalid(_))
    ));
}

#[test]
fn each_start_has_a_new_run_and_its_events_name_it() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    assert_eq!(runtime.current_run(agent), None);

    spawn_fixture(&runtime, agent, &["exit", "0"]);
    wait_until("the first exit", || sink.has_exited());
    let first = runtime.current_run(agent).expect("first run");
    assert!(sink.runs().iter().all(|run| *run == first));

    let events_before = sink.events().len();
    spawn_fixture(&runtime, agent, &["exit", "0"]);
    wait_until("the second exit", || sink.events().len() > events_before);
    let second = runtime.current_run(agent).expect("second run");

    assert!(second > first);
    assert!(
        sink.runs()[events_before..]
            .iter()
            .all(|run| *run == second)
    );
}

fn program_status_states(sink: &RecordingSink) -> Vec<ProgramState> {
    sink.events()
        .iter()
        .filter_map(|event| match event {
            TerminalEvent::ProgramStatus { state, .. } => Some(*state),
            _ => None,
        })
        .collect()
}

/// A child that prints OSC 7501 through the office's own pseudo terminal. On
/// Unix the bytes always arrive. On Windows the pseudo console may swallow the
/// sequence (0053/D8), so the test records which way this system goes and
/// fails only where the reports must arrive.
#[test]
fn a_status_report_printed_in_the_pseudo_terminal_reaches_the_scanner() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    spawn_fixture_scanning(&runtime, agent, &["reports", "1", "blocked"]);
    wait_until("the exit", || sink.has_exited());

    let arrived = program_status_states(&sink) == [ProgramState::Blocked];
    println!(
        "program status pass-through on {}: {}",
        std::env::consts::OS,
        if arrived { "arrived" } else { "did not arrive" }
    );
    assert!(arrived || cfg!(windows), "events: {:?}", sink.events());
}

#[test]
fn a_session_that_did_not_ask_for_the_scan_gets_no_status_event() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    spawn_fixture(&runtime, AgentId::generate(), &["reports", "3", "working"]);
    wait_until("the exit", || sink.has_exited());

    assert_eq!(program_status_states(&sink), []);
}

/// What a run of the `paced-reports` fixture showed.
#[cfg(unix)]
struct PacedRun {
    events: Vec<TerminalEvent>,
    /// Whether the line after the last report was on the screen at the first
    /// quiet period.
    done_shown_at_first_quiet: bool,
    /// When the sink was first seen with a quiet period after `DONE`, which
    /// the fixture prints after its last report.
    last_quiet_seen: Instant,
}

/// Runs the fixture that prints a line, sends 30 `working` reports 20 ms
/// apart (a seventh of the quiet period of 150 ms on an idle machine), prints
/// `DONE`, and idles.
#[cfg(unix)]
fn run_paced_reports(scanning: bool) -> PacedRun {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let agent = AgentId::generate();
    let arguments = ["paced-reports", "30", "20"];
    if scanning {
        spawn_fixture_scanning(&runtime, agent, &arguments);
    } else {
        spawn_fixture(&runtime, agent, &arguments);
    }
    let done_shown = || {
        runtime
            .screen(agent)
            .is_some_and(|screen| screen.rows.iter().any(|row| row.contains("DONE")))
    };
    wait_until("a quiet period", || quiet_periods(&sink) > 0);
    let done_shown_at_first_quiet = done_shown();
    wait_until("a quiet period after the last report", || {
        done_shown() && after_the_last_report(&sink.events()).contains(&TerminalEvent::QuietPeriod)
    });
    let last_quiet_seen = Instant::now();
    wait_until("the exit", || sink.has_exited());
    PacedRun {
        events: sink.events(),
        done_shown_at_first_quiet,
        last_quiet_seen,
    }
}

/// The events after the last status report, or all of them with none.
#[cfg(unix)]
fn after_the_last_report(events: &[TerminalEvent]) -> &[TerminalEvent] {
    let first_after = events
        .iter()
        .rposition(|event| matches!(event, TerminalEvent::ProgramStatus { .. }))
        .map_or(0, |last| last + 1);
    &events[first_after..]
}

/// A status report that the scanner found is output of the child even though
/// it draws nothing: the run is never judged quiet within one quiet period of
/// a report, so an open turn is not judged silent from before its own report.
/// The quiet period still comes once, one quiet period after the last report.
///
/// The fixture asks for 20 ms between reports, but a loaded runner can hold
/// one back past the quiet period, and then a quiet period between those two
/// reports is right. So the test checks each quiet period against the times
/// that the reports themselves carry, not against the asked pace.
#[cfg(unix)]
#[test]
fn status_reports_keep_a_run_from_going_quiet() {
    let PacedRun {
        events,
        last_quiet_seen,
        ..
    } = run_paced_reports(true);

    assert_eq!(
        events.first(),
        Some(&TerminalEvent::FirstOutput),
        "{events:?}"
    );
    assert_eq!(
        after_the_last_report(&events),
        [
            TerminalEvent::QuietPeriod,
            TerminalEvent::Exited { exit_code: 0 }
        ],
        "{events:?}"
    );
    let mut report_before: Option<Instant> = None;
    let mut quiet_since_report = false;
    for event in &events {
        match event {
            TerminalEvent::ProgramStatus { at, .. } => {
                if let (true, Some(before)) = (quiet_since_report, report_before) {
                    let gap = at.duration_since(before);
                    assert!(
                        gap >= QUIET_PERIOD,
                        "a quiet period came between two reports {gap:?} apart: {events:?}"
                    );
                }
                report_before = Some(*at);
                quiet_since_report = false;
            }
            TerminalEvent::QuietPeriod => quiet_since_report = true,
            TerminalEvent::FirstOutput | TerminalEvent::Exited { .. } => {}
            other => panic!("no {other:?} is expected: {events:?}"),
        }
    }
    let last_report_at = report_before.expect("a report");
    assert!(
        last_quiet_seen.duration_since(last_report_at) < QUIET_PERIOD + QUIET_PERIOD_LATENESS,
        "the quiet period came {:?} after the last report",
        last_quiet_seen.duration_since(last_report_at)
    );
}

/// The same bytes in a session that did not ask for the scan restart
/// nothing: its quiet period comes on time, during the reports.
#[cfg(unix)]
#[test]
fn report_bytes_of_a_session_without_the_scan_do_not_delay_its_quiet_period() {
    let run = run_paced_reports(false);

    assert!(!run.done_shown_at_first_quiet, "{:?}", run.events);
    assert_eq!(
        run.events,
        [
            TerminalEvent::FirstOutput,
            TerminalEvent::QuietPeriod,
            TerminalEvent::Exited { exit_code: 0 }
        ]
    );
}

/// A report after a quiet period arms the next one: a run that hangs after
/// the report without drawing gets a second quiet period one quiet period
/// after the report, and no resumed output in between.
#[cfg(unix)]
#[test]
fn a_report_after_a_quiet_period_arms_the_next_one() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    spawn_fixture_scanning(&runtime, AgentId::generate(), &["report-after-quiet"]);
    wait_until("the second quiet period", || quiet_periods(&sink) == 2);
    let second_quiet_seen = Instant::now();
    wait_until("the exit", || sink.has_exited());

    let events = sink.events();
    let report_at = events
        .iter()
        .find_map(|event| match event {
            TerminalEvent::ProgramStatus { at, .. } => Some(*at),
            _ => None,
        })
        .expect("a report");
    assert!(
        matches!(
            events.as_slice(),
            [
                TerminalEvent::FirstOutput,
                TerminalEvent::QuietPeriod,
                TerminalEvent::ProgramStatus { .. },
                TerminalEvent::QuietPeriod,
                TerminalEvent::Exited { exit_code: 0 },
            ]
        ),
        "{events:?}"
    );
    let after_report = second_quiet_seen.duration_since(report_at);
    assert!(
        after_report >= QUIET_PERIOD && after_report < QUIET_PERIOD + QUIET_PERIOD_LATENESS,
        "the second quiet period came {after_report:?} after the report"
    );
}

#[cfg(unix)]
#[test]
fn fifty_one_reports_in_one_second_publish_fifty() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let began = std::time::Instant::now();
    spawn_fixture_scanning(&runtime, AgentId::generate(), &["reports", "51", "working"]);
    wait_until("the exit", || sink.has_exited());

    // A slow runner may cross into the next window; each window passes 50.
    let windows = began.elapsed().as_secs() + 1;
    let published = program_status_states(&sink).len();
    assert!(published >= 50 && published <= 50 * usize::try_from(windows).unwrap_or(1));
}

#[cfg(unix)]
#[test]
fn a_flood_of_reports_leaves_the_events_of_another_agent_intact() {
    let folder = TempDir::new().expect("temp folder");
    let (runtime, sink) = runtime_in(folder.path(), limits(1000));
    let quiet_agent = AgentId::generate();
    spawn_fixture(&runtime, quiet_agent, &["altscreen"]);
    wait_until("the quiet period of the other agent", || {
        quiet_periods(&sink) == 1
    });

    let began = std::time::Instant::now();
    spawn_fixture_scanning(
        &runtime,
        AgentId::generate(),
        &["reports", "10000", "blocked"],
    );
    wait_until("the flood to end", || sink.has_exited());
    runtime.stop(quiet_agent, GRACE).expect("stop");
    wait_until("both exits", || {
        sink.events()
            .iter()
            .filter(|event| matches!(event, TerminalEvent::Exited { .. }))
            .count()
            == 2
    });

    let status_events = program_status_states(&sink).len();
    let dropped_events = sink
        .events()
        .iter()
        .filter(|event| matches!(event, TerminalEvent::ProgramStatusDropped { .. }))
        .count();
    let windows = usize::try_from(began.elapsed().as_secs() + 1).unwrap_or(1);
    assert!(
        (50..=50 * windows).contains(&status_events),
        "{status_events} reports in {windows} window(s)"
    );
    assert!(dropped_events >= 1, "a dropped blocked report is signalled");
    // A stalled flood may have a quiet period of its own.
    let events = sink.events_of(quiet_agent);
    assert!(
        matches!(
            events.as_slice(),
            [
                TerminalEvent::FirstOutput,
                TerminalEvent::QuietPeriod,
                TerminalEvent::Exited { .. },
            ]
        ),
        "{events:?}"
    );
}
