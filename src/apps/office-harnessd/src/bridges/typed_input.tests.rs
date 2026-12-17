// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::sync::Mutex;
use std::time::Duration;

use terminal_application::common::interfaces::OutputSubscriber;
use terminal_application::common::models::{Attachment, SpawnTerminalRequest, SubscriptionId};
use terminal_domain::value_objects::{OutputKey, TerminalSize};

use super::*;

/// A runtime that records what is pasted and written, and answers `paste`
/// with a chosen outcome.
struct RecordingRuntime {
    current: Option<RunId>,
    paste_error: Option<fn(AgentId) -> TerminalRuntimeError>,
    pasted: Mutex<Vec<String>>,
    written: Mutex<Vec<Vec<u8>>>,
}

impl RecordingRuntime {
    fn new(
        current: Option<RunId>,
        paste_error: Option<fn(AgentId) -> TerminalRuntimeError>,
    ) -> Self {
        Self {
            current,
            paste_error,
            pasted: Mutex::default(),
            written: Mutex::default(),
        }
    }
}

impl TerminalRuntime for RecordingRuntime {
    fn spawn(&self, _request: &SpawnTerminalRequest) -> Result<(), TerminalRuntimeError> {
        Ok(())
    }

    fn attach(
        &self,
        agent_id: AgentId,
        _saved_output: Option<&OutputKey>,
        _size: TerminalSize,
        _subscriber: Arc<dyn OutputSubscriber>,
    ) -> Result<Attachment, TerminalRuntimeError> {
        Err(TerminalRuntimeError::NoOutput(agent_id))
    }

    fn detach(&self, _agent_id: AgentId, _subscription: SubscriptionId) {}

    fn write_input(&self, _agent_id: AgentId, bytes: &[u8]) -> Result<(), TerminalRuntimeError> {
        self.written.lock().expect("lock").push(bytes.to_vec());
        Ok(())
    }

    fn paste(&self, agent_id: AgentId, text: &str) -> Result<(), TerminalRuntimeError> {
        self.pasted.lock().expect("lock").push(text.to_owned());
        self.paste_error
            .map_or(Ok(()), |error| Err(error(agent_id)))
    }

    fn resize(&self, agent_id: AgentId, _size: TerminalSize) -> Result<bool, TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(agent_id))
    }

    fn stop(&self, agent_id: AgentId, _grace: Duration) -> Result<(), TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(agent_id))
    }

    fn is_running(&self, _agent_id: AgentId) -> bool {
        true
    }

    fn current_run(&self, _agent_id: AgentId) -> Option<RunId> {
        self.current
    }

    fn quiet_for(&self, _agent_id: AgentId) -> Option<Duration> {
        None
    }
}

fn not_running(agent_id: AgentId) -> TerminalRuntimeError {
    TerminalRuntimeError::NotRunning(agent_id)
}

fn broken(_agent_id: AgentId) -> TerminalRuntimeError {
    TerminalRuntimeError::Io("closed".to_owned())
}

#[test]
fn the_prompt_is_pasted_and_never_submitted() {
    let run = RunId(1);
    let runtime = RecordingRuntime::new(Some(run), None);

    assert!(paste_into_run(&runtime, AgentId::generate(), run, "do it").expect("paste"));

    assert_eq!(*runtime.pasted.lock().expect("lock"), ["do it"]);
    assert!(runtime.written.lock().expect("lock").is_empty());
}

#[test]
fn a_prompt_of_an_earlier_run_is_not_pasted_into_a_newer_one() {
    let runtime = RecordingRuntime::new(Some(RunId(2)), None);

    assert!(!paste_into_run(&runtime, AgentId::generate(), RunId(1), "old").expect("skipped"));

    assert!(runtime.pasted.lock().expect("lock").is_empty());
}

#[test]
fn a_child_that_ended_is_not_a_failure_but_another_error_is() {
    let run = RunId(1);
    let ended = RecordingRuntime::new(Some(run), Some(not_running));
    let failing = RecordingRuntime::new(Some(run), Some(broken));

    assert!(matches!(
        paste_into_run(&ended, AgentId::generate(), run, "x"),
        Ok(false)
    ));
    assert!(matches!(
        paste_into_run(&failing, AgentId::generate(), run, "x"),
        Err(TerminalRuntimeError::Io(_))
    ));
}

mod pi_prompt {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::Instant;

    use terminal_domain::value_objects::ScreenView;
    use tokio::sync::broadcast;

    use super::*;
    use crate::bridges::hook_sessions::{SessionStart, StatusChannel};
    use crate::bridges::person_input::DirectiveHold;

    const RUN: RunId = RunId(3);
    const NEWER_RUN: RunId = RunId(4);
    const FAST: PromptTiming = PromptTiming {
        recheck: Duration::from_millis(2),
        bracketed_paste_wait: Duration::from_millis(150),
    };

    /// A runtime with a screen that the test changes, a bracketed paste mode
    /// that the test turns on, and a record of what was pasted.
    struct PiRuntime {
        screen: Mutex<ScreenView>,
        bracketed: AtomicBool,
        pasted: Mutex<Vec<String>>,
        run: Mutex<Option<RunId>>,
        /// A read of the screen starts a newer run, as a restart of the
        /// agent between the check of the question and the paste would.
        restart_on_screen_read: AtomicBool,
        /// How many times the wait read the screen.
        screen_reads: AtomicUsize,
    }

    impl PiRuntime {
        fn new(rows: &[&str]) -> Self {
            Self {
                screen: Mutex::new(screen_of(rows)),
                bracketed: AtomicBool::new(true),
                pasted: Mutex::default(),
                run: Mutex::new(Some(RUN)),
                restart_on_screen_read: AtomicBool::new(false),
                screen_reads: AtomicUsize::new(0),
            }
        }

        fn show(&self, rows: &[&str]) {
            *self.screen.lock().expect("lock") = screen_of(rows);
        }
    }

    fn screen_of(rows: &[&str]) -> ScreenView {
        ScreenView {
            rows: rows.iter().map(|row| (*row).to_owned()).collect(),
            cursor_row: rows.len().saturating_sub(1),
            cursor_column: 0,
        }
    }

    impl TerminalRuntime for PiRuntime {
        fn spawn(&self, _request: &SpawnTerminalRequest) -> Result<(), TerminalRuntimeError> {
            Ok(())
        }

        fn attach(
            &self,
            agent_id: AgentId,
            _saved_output: Option<&OutputKey>,
            _size: TerminalSize,
            _subscriber: Arc<dyn OutputSubscriber>,
        ) -> Result<Attachment, TerminalRuntimeError> {
            Err(TerminalRuntimeError::NoOutput(agent_id))
        }

        fn detach(&self, _agent_id: AgentId, _subscription: SubscriptionId) {}

        fn write_input(
            &self,
            _agent_id: AgentId,
            _bytes: &[u8],
        ) -> Result<(), TerminalRuntimeError> {
            panic!("the startup prompt must only paste");
        }

        fn paste(&self, _agent_id: AgentId, _text: &str) -> Result<(), TerminalRuntimeError> {
            panic!("the startup prompt of pi must paste only while bracketed paste is on");
        }

        fn paste_if_bracketed(
            &self,
            _agent_id: AgentId,
            text: &str,
        ) -> Result<bool, TerminalRuntimeError> {
            if !self.bracketed.load(Ordering::SeqCst) {
                return Ok(false);
            }
            self.pasted.lock().expect("lock").push(text.to_owned());
            Ok(true)
        }

        fn resize(
            &self,
            agent_id: AgentId,
            _size: TerminalSize,
        ) -> Result<bool, TerminalRuntimeError> {
            Err(TerminalRuntimeError::NotRunning(agent_id))
        }

        fn stop(&self, agent_id: AgentId, _grace: Duration) -> Result<(), TerminalRuntimeError> {
            Err(TerminalRuntimeError::NotRunning(agent_id))
        }

        fn is_running(&self, _agent_id: AgentId) -> bool {
            true
        }

        fn current_run(&self, _agent_id: AgentId) -> Option<RunId> {
            *self.run.lock().expect("lock")
        }

        fn screen(&self, _agent_id: AgentId) -> Option<ScreenView> {
            if self.restart_on_screen_read.load(Ordering::SeqCst) {
                *self.run.lock().expect("lock") = Some(NEWER_RUN);
            }
            let screen = self.screen.lock().expect("lock").clone();
            self.screen_reads.fetch_add(1, Ordering::SeqCst);
            Some(screen)
        }

        fn quiet_for(&self, _agent_id: AgentId) -> Option<Duration> {
            None
        }
    }

    struct Fixture {
        runtime: Arc<PiRuntime>,
        hooks: HookSessions,
        person_input: PersonInput,
        sender: broadcast::Sender<AgentTerminalEvent>,
        agent: AgentId,
        _folder: tempfile::TempDir,
        log: ServerLog,
    }

    impl Fixture {
        fn new(rows: &[&str]) -> Self {
            let folder = tempfile::tempdir().expect("folder");
            let config = crate::config::Config {
                data_folder: folder.path().join("office"),
            };
            let hooks = HookSessions::default();
            let agent = AgentId::from_u128(5);
            hooks.session_started_on(
                agent,
                Some(RUN),
                SessionStart {
                    channel: StatusChannel::ProgramStatus,
                    reason: None,
                    note: None,
                },
            );
            Self {
                runtime: Arc::new(PiRuntime::new(rows)),
                hooks,
                person_input: PersonInput::default(),
                sender: broadcast::channel(64).0,
                agent,
                log: crate::bootstrap::open_log(&config).expect("log"),
                _folder: folder,
            }
        }

        fn send(&self, event: TerminalEvent) {
            let _ = self.sender.send(AgentTerminalEvent {
                at: std::time::Instant::now(),
                agent_id: self.agent,
                run: RUN,
                event,
            });
        }

        /// Starts the wait on its own thread, subscribed before any event.
        fn start(&self, timing: PromptTiming) -> thread::JoinHandle<()> {
            let events = self.sender.subscribe();
            let wait = PromptWait {
                services: PiPromptServices {
                    runtime: Arc::clone(&self.runtime) as Arc<dyn TerminalRuntime>,
                    hooks: self.hooks.clone(),
                    person_input: self.person_input.clone(),
                    log: self.log.clone(),
                },
                agent_id: self.agent,
                run: RUN,
                timing,
            };
            thread::spawn(move || wait.until_typed(events, "line one\nline two\nline three"))
        }

        fn pasted(&self) -> Vec<String> {
            self.runtime.pasted.lock().expect("lock").clone()
        }

        /// Returns once the wait has read the screen as it is now.
        fn wait_for_a_screen_read(&self) {
            let deadline = Instant::now() + Duration::from_secs(5);
            let reads_before = self.runtime.screen_reads.load(Ordering::SeqCst);
            while self.runtime.screen_reads.load(Ordering::SeqCst) == reads_before {
                assert!(Instant::now() < deadline, "the wait never read the screen");
                thread::sleep(Duration::from_millis(1));
            }
        }

        fn pasted_within(&self, wait: Duration) -> bool {
            let deadline = Instant::now() + wait;
            while Instant::now() < deadline {
                if !self.pasted().is_empty() {
                    return true;
                }
                thread::sleep(Duration::from_millis(2));
            }
            false
        }
    }

    const IDLE: [&str; 2] = [" ▀▀█  v1.10.0", " Pi can explain its own features."];
    const TRUST: [&str; 6] = [
        " Trust project folder?",
        "",
        " → Trust",
        "   Do not trust",
        "",
        " ↑↓ navigate  enter select  escape/ctrl+c cancel",
    ];

    fn report(state: ProgramState) -> TerminalEvent {
        TerminalEvent::ProgramStatus {
            state,
            at: Instant::now(),
        }
    }

    #[test]
    fn the_prompt_waits_for_the_first_output_and_a_report_or_a_quiet_period() {
        let fixture = Fixture::new(&IDLE);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        assert!(!fixture.pasted_within(Duration::from_millis(40)));
        fixture.send(report(ProgramState::Idle));
        let _ = fixture.hooks.apply_program_status(
            fixture.agent,
            RUN,
            ProgramState::Idle,
            Instant::now(),
        );
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted(), ["line one\nline two\nline three"]);

        let quiet = Fixture::new(&IDLE);
        let waiting = quiet.start(FAST);
        quiet.send(TerminalEvent::FirstOutput);
        quiet.send(TerminalEvent::QuietPeriod);
        waiting.join().expect("thread");
        assert_eq!(quiet.pasted().len(), 1);
    }

    #[test]
    fn the_prompt_waits_until_the_status_machine_took_in_every_report_that_was_read() {
        let fixture = Fixture::new(&IDLE);
        let start = Instant::now();
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        // A blocked report and a false idle report that follows it at once.
        fixture.send(TerminalEvent::ProgramStatus {
            state: ProgramState::Blocked,
            at: start,
        });
        fixture.send(TerminalEvent::ProgramStatus {
            state: ProgramState::Idle,
            at: start + Duration::from_millis(1),
        });
        assert!(!fixture.pasted_within(Duration::from_millis(60)));

        for (state, millis) in [(ProgramState::Blocked, 0), (ProgramState::Idle, 1)] {
            let _ = fixture.hooks.apply_program_status(
                fixture.agent,
                RUN,
                state,
                start + Duration::from_millis(millis),
            );
        }

        // The hold that the blocked report opened still holds the prompt.
        assert!(!fixture.pasted_within(Duration::from_millis(60)));
        fixture.send(TerminalEvent::Exited { exit_code: 0 });
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted(), Vec::<String>::new());
    }

    #[test]
    fn a_blocked_report_does_not_release_the_prompt() {
        let fixture = Fixture::new(&IDLE);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(report(ProgramState::Blocked));
        assert!(!fixture.pasted_within(Duration::from_millis(60)));
        fixture.send(TerminalEvent::Exited { exit_code: 0 });
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted(), Vec::<String>::new());
    }

    #[test]
    fn a_question_on_the_screen_holds_the_prompt_until_it_is_gone() {
        let fixture = Fixture::new(&TRUST);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(TerminalEvent::QuietPeriod);
        assert!(!fixture.pasted_within(Duration::from_millis(60)));
        fixture.runtime.show(&IDLE);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted().len(), 1);
    }

    #[test]
    fn an_open_question_hold_holds_the_prompt_until_a_person_answers_and_a_report_follows() {
        let fixture = Fixture::new(&IDLE);
        let start = Instant::now();
        let _ =
            fixture
                .hooks
                .apply_program_status(fixture.agent, RUN, ProgramState::Blocked, start);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(TerminalEvent::QuietPeriod);
        assert!(!fixture.pasted_within(Duration::from_millis(60)));
        fixture
            .hooks
            .person_typed(fixture.agent, start + Duration::from_millis(5));
        let _ = fixture.hooks.apply_program_status(
            fixture.agent,
            RUN,
            ProgramState::Idle,
            start + Duration::from_millis(10),
        );
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted().len(), 1);
    }

    #[test]
    fn a_hold_that_a_lag_opened_lets_the_prompt_through_once_no_question_shows() {
        let fixture = Fixture::new(&TRUST);
        fixture
            .hooks
            .open_question_holds_of_program_status_runs(Instant::now());
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(TerminalEvent::QuietPeriod);
        assert!(!fixture.pasted_within(Duration::from_millis(60)));
        fixture.runtime.show(&IDLE);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted().len(), 1);
        assert!(!fixture.hooks.question_hold_open(fixture.agent));
    }

    #[test]
    fn a_restart_between_the_question_check_and_the_paste_gets_no_prompt() {
        let fixture = Fixture::new(&IDLE);
        fixture
            .runtime
            .restart_on_screen_read
            .store(true, Ordering::SeqCst);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(TerminalEvent::QuietPeriod);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted(), Vec::<String>::new());
    }

    #[test]
    fn input_that_came_before_the_prompt_keeps_it_out_and_the_reason_shows() {
        let fixture = Fixture::new(&IDLE);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.person_input.stamp(fixture.agent, b"x\r");
        fixture.send(TerminalEvent::QuietPeriod);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted(), Vec::<String>::new());
        assert_ne!(
            fixture
                .person_input
                .directive_hold(fixture.agent, Some(RUN)),
            Some(DirectiveHold::PendingOfficeText),
            "no office text waits for an Enter"
        );
        assert_eq!(
            fixture.hooks.state(fixture.agent).and_then(|s| s.note),
            Some(INPUT_CAME_FIRST_NOTE.to_owned())
        );
    }

    #[test]
    fn replies_of_the_terminal_before_the_prompt_do_not_keep_it_out() {
        let fixture = Fixture::new(&IDLE);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.person_input.stamp(fixture.agent, b"\x1b[?0u");
        fixture
            .person_input
            .stamp(fixture.agent, b"\x1b]11;rgb:1e1e/1e1e/1e1e\x1b\\");
        fixture.send(TerminalEvent::QuietPeriod);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted().len(), 1);
        assert_eq!(
            fixture.hooks.state(fixture.agent).and_then(|s| s.note),
            None
        );
    }

    #[test]
    fn an_answer_to_a_question_before_the_prompt_was_due_still_gets_the_prompt() {
        let fixture = Fixture::new(&TRUST);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.wait_for_a_screen_read();
        fixture.person_input.stamp(fixture.agent, b"\r");
        fixture.runtime.show(&IDLE);
        fixture.send(TerminalEvent::QuietPeriod);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted().len(), 1);
    }

    #[test]
    fn without_bracketed_paste_nothing_is_typed_and_the_reason_shows() {
        let fixture = Fixture::new(&IDLE);
        fixture.runtime.bracketed.store(false, Ordering::SeqCst);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(TerminalEvent::QuietPeriod);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted(), Vec::<String>::new());
        assert_eq!(
            fixture.hooks.state(fixture.agent).and_then(|s| s.note),
            Some(NOT_TYPED_NOTE.to_owned())
        );
        assert_eq!(
            fixture.hooks.state(fixture.agent).and_then(|s| s.reason),
            None
        );
    }

    #[test]
    fn the_note_of_a_prompt_that_was_not_typed_follows_the_note_of_the_start() {
        let fixture = Fixture::new(&IDLE);
        fixture
            .hooks
            .set_note(fixture.agent, Some("earlier note".to_owned()));
        fixture.hooks.append_note(fixture.agent, NOT_TYPED_NOTE);
        assert_eq!(
            fixture.hooks.state(fixture.agent).and_then(|s| s.note),
            Some(format!("earlier note; {NOT_TYPED_NOTE}"))
        );
    }

    #[test]
    fn bracketed_paste_that_comes_late_still_gets_the_prompt() {
        let fixture = Fixture::new(&IDLE);
        fixture.runtime.bracketed.store(false, Ordering::SeqCst);
        let waiting = fixture.start(PromptTiming {
            recheck: Duration::from_millis(2),
            bracketed_paste_wait: Duration::from_secs(5),
        });
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(TerminalEvent::QuietPeriod);
        assert!(!fixture.pasted_within(Duration::from_millis(40)));
        fixture.runtime.bracketed.store(true, Ordering::SeqCst);
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted().len(), 1);
    }

    #[test]
    fn the_end_of_the_run_ends_the_wait() {
        let fixture = Fixture::new(&TRUST);
        let waiting = fixture.start(FAST);
        fixture.send(TerminalEvent::FirstOutput);
        fixture.send(TerminalEvent::Exited { exit_code: 1 });
        waiting.join().expect("thread");
        assert_eq!(fixture.pasted(), Vec::<String>::new());
    }
}
