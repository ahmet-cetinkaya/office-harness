// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use terminal_application::common::errors::TerminalRuntimeError;
use terminal_application::common::interfaces::OutputSubscriber;
use terminal_application::common::models::{Attachment, SpawnTerminalRequest, SubscriptionId};
use terminal_domain::value_objects::{OutputKey, ScreenView, TerminalSize};

use super::*;

const RUN: RunId = RunId(3);
const COMMAND: &str = "/rename ";
const NAME: &str = "Fix @login";
const LINE: &str = "/rename Fix @login ";
const SHORT_WAIT: Duration = Duration::from_millis(60);
const FOCUS_REPORT: &[u8] = b"\x1b[I";

/// How the CLI behind the terminal treats what the office types.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cli {
    Normal,
    PasteModeOff,
    /// It takes the paste and draws nothing.
    DrawsNothing,
    /// It draws, but its rows do not show the whole command.
    DrawsTheEnd,
    /// It draws the command only after the office gave up, and keeps it.
    DrawsLateAndKeeps,
    /// A list takes the Enter and changes the last word.
    ListTakesEnter,
    /// The first look at the screen after the paste panics.
    BreaksOnce,
}

/// A CLI with one input line, and a record of each key that it got.
struct FakeCli {
    cli: Cli,
    line: Mutex<String>,
    keys: Mutex<Vec<Vec<u8>>>,
    /// The person acts right after the paste.
    person_keys: Mutex<Option<(PersonInput, &'static [u8])>>,
    has_broken: Mutex<bool>,
}

impl FakeCli {
    fn rows(&self) -> Vec<String> {
        let line = self.line.lock().expect("lock").clone();
        let shown = match self.cli {
            Cli::DrawsNothing => String::new(),
            Cli::DrawsTheEnd => line.chars().skip(1).collect(),
            Cli::DrawsLateAndKeeps if self.keys.lock().expect("lock").is_empty() => String::new(),
            Cli::Normal
            | Cli::PasteModeOff
            | Cli::DrawsLateAndKeeps
            | Cli::ListTakesEnter
            | Cli::BreaksOnce => line,
        };
        vec!["ready".to_owned(), format!("› {shown}")]
    }
}

impl TerminalRuntime for FakeCli {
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
        self.keys.lock().expect("lock").push(bytes.to_vec());
        let mut line = self.line.lock().expect("lock");
        for byte in bytes {
            if *byte == b'\r' && self.cli == Cli::ListTakesEnter {
                *line = line.replace("@login", "$logins");
            } else if *byte == b'\r' {
                line.clear();
            } else if self.cli != Cli::DrawsLateAndKeeps {
                line.pop();
            }
        }
        Ok(())
    }

    fn paste(&self, _agent_id: AgentId, _text: &str) -> Result<(), TerminalRuntimeError> {
        panic!("a name command is pasted only while the paste mode is on");
    }

    fn paste_if_bracketed(
        &self,
        _agent_id: AgentId,
        text: &str,
    ) -> Result<bool, TerminalRuntimeError> {
        if self.cli == Cli::PasteModeOff {
            return Ok(false);
        }
        self.line.lock().expect("lock").push_str(text);
        Ok(true)
    }

    fn resize(&self, agent_id: AgentId, _: TerminalSize) -> Result<bool, TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(agent_id))
    }

    fn stop(&self, agent_id: AgentId, _grace: Duration) -> Result<(), TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(agent_id))
    }

    fn is_running(&self, _agent_id: AgentId) -> bool {
        true
    }

    fn current_run(&self, _agent_id: AgentId) -> Option<RunId> {
        Some(RUN)
    }

    fn screen(&self, agent_id: AgentId) -> Option<ScreenView> {
        if !self.line.lock().expect("lock").is_empty()
            && let Some((person_input, keys)) = self.person_keys.lock().expect("lock").take()
        {
            person_input.stamp(agent_id, keys);
        }
        let is_pasted = !self.line.lock().expect("lock").is_empty();
        if self.cli == Cli::BreaksOnce && is_pasted {
            let had_broken = std::mem::replace(&mut *self.has_broken.lock().expect("lock"), true);
            assert!(had_broken, "the look at the screen broke");
        }
        let rows = self.rows();
        Some(ScreenView {
            cursor_row: rows.len() - 1,
            rows,
            cursor_column: 0,
        })
    }

    fn quiet_for(&self, _agent_id: AgentId) -> Option<Duration> {
        None
    }
}

/// What the typing of one name command did.
struct Typed {
    outcome: Option<NameTyping>,
    keys: Vec<Vec<u8>>,
    line: String,
    input: PersonInput,
    agent_id: AgentId,
}

impl Typed {
    /// A directive would go behind something that the office left.
    fn holds_directives(&self) -> bool {
        self.input.holds_text(self.agent_id, Some(RUN))
    }
}

fn typed_into(cli: Cli, person_keys: Option<&'static [u8]>) -> Typed {
    let input = PersonInput::default();
    let runtime = Arc::new(FakeCli {
        cli,
        line: Mutex::default(),
        keys: Mutex::default(),
        person_keys: Mutex::new(person_keys.map(|keys| (input.clone(), keys))),
        has_broken: Mutex::default(),
    });
    let agent_id = AgentId::generate();
    let writer = NameCommandWriter::with_line_wait(runtime.clone(), input.clone(), SHORT_WAIT);
    let outcome = match writer.paste(agent_id, COMMAND, NAME).expect("pasted") {
        NamePaste::Pasted(pasted) => Some(writer.settle(agent_id, pasted).expect("settled")),
        NamePaste::PasteModeOff | NamePaste::LineInUse => None,
    };
    let keys = runtime.keys.lock().expect("lock").clone();
    let line = runtime.line.lock().expect("lock").clone();
    Typed {
        outcome,
        keys,
        line,
        input,
        agent_id,
    }
}

#[test]
fn a_command_that_shows_gets_one_enter_and_counts_as_no_input() {
    let typed = typed_into(Cli::Normal, None);
    assert_eq!(typed.outcome, Some(NameTyping::Submitted));
    assert_eq!(typed.keys, [ENTER.to_vec()]);
    assert!(!typed.holds_directives());
    assert!(typed.input.had_no_typing(typed.agent_id));
}

#[test]
fn a_cli_with_its_paste_mode_off_gets_no_byte() {
    let typed = typed_into(Cli::PasteModeOff, None);
    assert_eq!(typed.outcome, None);
    assert_eq!(typed.keys, Vec::<Vec<u8>>::new());
    assert_eq!(typed.line, "");
}

#[test]
fn a_command_whose_check_panics_stays_and_holds_the_directives() {
    let typed = typed_into(Cli::BreaksOnce, None);
    assert_eq!(
        typed.outcome,
        Some(NameTyping::OfficeOnly(OFFICE_BROKE.to_owned()))
    );
    assert_eq!(typed.keys, Vec::<Vec<u8>>::new());
    assert_eq!(typed.line, LINE);
    assert!(typed.holds_directives());
}

#[test]
fn a_command_that_does_not_show_whole_is_removed_without_an_enter() {
    for cli in [Cli::DrawsNothing, Cli::DrawsTheEnd] {
        let typed = typed_into(cli, None);
        assert_eq!(typed.outcome, Some(NameTyping::Removed));
        assert_eq!(typed.keys, [vec![BACKSPACE; LINE.len()]]);
        assert_eq!(typed.line, "");
        assert!(!typed.holds_directives());
    }
}

#[test]
fn no_key_follows_a_click_or_a_letter_of_the_person_and_directives_wait() {
    for cli in [Cli::Normal, Cli::DrawsNothing] {
        for keys in [FOCUS_REPORT, b"x\x7f"] {
            let typed = typed_into(cli, Some(keys));
            assert_eq!(
                typed.outcome,
                Some(NameTyping::OfficeOnly(PERSON_ACTED.to_owned()))
            );
            assert_eq!(typed.keys, Vec::<Vec<u8>>::new());
            assert_eq!(typed.line, LINE);
            assert!(typed.holds_directives());
        }
    }
}

/// M1 of the code review: the queue looked at the line some time before the
/// paste, so a letter that came since then keeps the line free of the command.
#[test]
fn nothing_is_pasted_behind_a_letter_that_the_person_typed_before_it() {
    let input = PersonInput::default();
    let runtime = Arc::new(FakeCli {
        cli: Cli::Normal,
        line: Mutex::default(),
        keys: Mutex::default(),
        person_keys: Mutex::default(),
        has_broken: Mutex::default(),
    });
    let agent_id = AgentId::generate();
    let writer = NameCommandWriter::with_line_wait(runtime.clone(), input.clone(), SHORT_WAIT);
    input.stamp(agent_id, b"fix the");

    let paste = writer.paste(agent_id, COMMAND, NAME).expect("no error");

    assert!(matches!(paste, NamePaste::LineInUse));
    assert_eq!(*runtime.line.lock().expect("lock"), "");
    assert_eq!(runtime.keys.lock().expect("lock").len(), 0);
}

#[test]
fn a_command_that_stays_after_its_removal_holds_the_directives() {
    let typed = typed_into(Cli::DrawsLateAndKeeps, None);
    assert_eq!(
        typed.outcome,
        Some(NameTyping::OfficeOnly(COMMAND_STAYED.to_owned()))
    );
    assert!(typed.holds_directives());
}

#[test]
fn a_command_that_a_list_of_the_cli_changed_at_the_enter_holds_the_directives() {
    let typed = typed_into(Cli::ListTakesEnter, None);
    assert_eq!(
        typed.outcome,
        Some(NameTyping::OfficeOnly(NOT_SENT.to_owned()))
    );
    assert_eq!(typed.keys, [ENTER.to_vec()]);
    assert!(typed.holds_directives());
}
