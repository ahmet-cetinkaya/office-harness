// SPDX-License-Identifier: AGPL-3.0-or-later

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use hierarchy_application::common::ports::NameTyping;
use kernel::AgentId;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::RunId;
use terminal_domain::services::times_command_shows;

use super::person_input::{LeftCommand, PersonActions, PersonInput};

/// How long the input line has to show a pasted name command, and to lose a
/// removed one.
const LINE_WAIT: Duration = Duration::from_secs(2);
const LINE_POLL: Duration = Duration::from_millis(50);

const ENTER: &[u8] = b"\r";
const BACKSPACE: u8 = 0x7f;

pub const PASTE_MODE_OFF: &str =
    "the CLI has its paste mode off, so the office typed no name command";
pub const PERSON_ACTED: &str = "the person typed or clicked before the name command was sent, so it waits at the input line; directives wait until the line is clear";
pub const COMMAND_STAYED: &str = "the name command could not be removed from the input line; directives wait until the line is clear";
pub const NOT_SENT: &str = "the CLI did not take the name command, so it waits at the input line; directives wait until the line is clear";
pub const OFFICE_BROKE: &str = "the office had an internal error after it typed the name command, so it may wait at the input line; directives wait until the line is clear";
const NOT_RUNNING: &str = "the agent does not run";

/// One text at the input line, with how often it showed there before.
#[derive(Clone)]
struct LineText {
    text: String,
    shown_before: usize,
}

/// A name command that is on its way to the input line.
pub struct PastedCommand {
    run: RunId,
    whole: LineText,
    /// The command without the last word of the name, which is what stays when
    /// a list of the CLI takes the Enter and changes that word.
    beginning: LineText,
    /// What the person did until the paste: anything more keeps the office
    /// from pressing a key.
    person_actions: PersonActions,
}

/// What became of the paste of a name command.
pub enum NamePaste {
    Pasted(PastedCommand),
    /// Nothing was typed: the CLI has its paste mode off.
    PasteModeOff,
    /// Nothing was typed: the person types or has unsent text at the line.
    LineInUse,
}

/// Types the name command of a renamed session (0102 D5a): one paste while the
/// paste mode is on, then the Enter only once the whole command shows. A
/// command that does not show is removed again, and one that stays after the
/// Enter holds the directives. No key of the office follows an action of the
/// person.
pub struct NameCommandWriter {
    runtime: Arc<dyn TerminalRuntime>,
    person_input: PersonInput,
    line_wait: Duration,
}

impl NameCommandWriter {
    #[must_use]
    pub fn new(runtime: Arc<dyn TerminalRuntime>, person_input: PersonInput) -> Self {
        Self::with_line_wait(runtime, person_input, LINE_WAIT)
    }

    #[must_use]
    pub fn with_line_wait(
        runtime: Arc<dyn TerminalRuntime>,
        person_input: PersonInput,
        line_wait: Duration,
    ) -> Self {
        Self {
            runtime,
            person_input,
            line_wait,
        }
    }

    /// Pastes `command` with `name`, or types nothing and says why. A space ends
    /// the line: without it a last word such as `@src` opens a list in `codex`,
    /// which takes the Enter. The person's line is looked at again in the step
    /// of the paste, because the queue looked at it some time before.
    ///
    /// # Errors
    /// The runtime's message when the agent does not run or the write fails.
    pub fn paste(&self, agent_id: AgentId, command: &str, name: &str) -> Result<NamePaste, String> {
        let run = self
            .runtime
            .current_run(agent_id)
            .ok_or_else(|| NOT_RUNNING.to_owned())?;
        let name_without_end = name.rsplit_once(' ').map_or("", |(start, _)| start);
        let line = format!("{command}{name} ");
        let beginning = self.line_text(agent_id, format!("{command}{name_without_end}"));
        let whole = self.line_text(agent_id, line.clone());
        let written = self.person_input.write_at_free_line(agent_id, run, || {
            self.runtime.paste_if_bracketed(agent_id, &line)
        });
        let Some((is_pasted, person_actions)) = written else {
            return Ok(NamePaste::LineInUse);
        };
        if !is_pasted.map_err(|error| error.to_string())? {
            return Ok(NamePaste::PasteModeOff);
        }
        Ok(NamePaste::Pasted(PastedCommand {
            run,
            whole,
            beginning,
            person_actions,
        }))
    }

    /// Sends the pasted command, or removes it when the line does not show it
    /// in time. After a panic the command counts as left at the line.
    ///
    /// # Errors
    /// The runtime's message when a key could not be written.
    pub fn settle(&self, agent_id: AgentId, pasted: PastedCommand) -> Result<NameTyping, String> {
        let (run, whole) = (pasted.run, pasted.whole.clone());
        let settling =
            panic::catch_unwind(AssertUnwindSafe(|| self.send_or_remove(agent_id, pasted)));
        settling.unwrap_or_else(|_| {
            self.leave(agent_id, run, whole, false);
            Ok(NameTyping::OfficeOnly(OFFICE_BROKE.to_owned()))
        })
    }

    fn send_or_remove(
        &self,
        agent_id: AgentId,
        pasted: PastedCommand,
    ) -> Result<NameTyping, String> {
        let is_shown = self.wait_until(|| self.shows(agent_id, &pasted.whole));
        let keys = if is_shown {
            ENTER.to_vec()
        } else {
            // One for each character: a CLI that deletes more with one key
            // gets some for an empty line, where they change nothing.
            vec![BACKSPACE; pasted.whole.text.chars().count()]
        };
        let written =
            self.person_input
                .write_unless_person_acted(agent_id, pasted.person_actions, || {
                    self.runtime.write_input(agent_id, &keys)
                });
        let Some(written) = written else {
            self.leave(agent_id, pasted.run, pasted.whole, is_shown);
            return Ok(NameTyping::OfficeOnly(PERSON_ACTED.to_owned()));
        };
        written.map_err(|error| error.to_string())?;
        let (gone, left, outcome) = if is_shown {
            (NameTyping::Submitted, pasted.beginning, NOT_SENT)
        } else {
            (NameTyping::Removed, pasted.whole, COMMAND_STAYED)
        };
        if self.wait_until(|| !self.shows(agent_id, &left)) {
            return Ok(gone);
        }
        self.leave(agent_id, pasted.run, left, true);
        Ok(NameTyping::OfficeOnly(outcome.to_owned()))
    }

    fn leave(&self, agent_id: AgentId, run: RunId, left: LineText, has_shown: bool) {
        self.person_input.name_command_left(
            agent_id,
            LeftCommand::new(run, left.text, left.shown_before, has_shown),
        );
    }

    fn line_text(&self, agent_id: AgentId, text: String) -> LineText {
        LineText {
            shown_before: self.times_shown(agent_id, &text),
            text,
        }
    }

    fn shows(&self, agent_id: AgentId, line: &LineText) -> bool {
        self.times_shown(agent_id, &line.text) > line.shown_before
    }

    fn times_shown(&self, agent_id: AgentId, text: &str) -> usize {
        self.runtime
            .screen(agent_id)
            .map_or(0, |screen| times_command_shows(&screen, text))
    }

    fn wait_until(&self, is_so: impl Fn() -> bool) -> bool {
        let deadline = Instant::now() + self.line_wait;
        loop {
            if is_so() {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            thread::sleep(LINE_POLL);
        }
    }
}

#[cfg(test)]
#[path = "name_command_writer.tests.rs"]
mod tests;
