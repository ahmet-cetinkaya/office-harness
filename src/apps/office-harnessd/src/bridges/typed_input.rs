// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use kernel::AgentId;
use terminal_application::common::errors::TerminalRuntimeError;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::RunId;
use terminal_domain::events::{ProgramState, TerminalEvent};
use terminal_domain::services::{QuestionMarkers, shows_open_question_with};
use tokio::sync::broadcast::{Receiver, error::RecvError, error::TryRecvError};

use super::hook_sessions::HookSessions;
use super::person_input::PersonInput;
use super::terminal_events::AgentTerminalEvent;
use crate::bootstrap::ServerLog;

/// The program stem of the Pi CLI, which makes an agent of kind `pi`.
const PI_PROGRAM: &str = "pi";

/// True when the program stem is that of Pi (0053 D3).
#[must_use]
pub fn is_pi_program(stem: Option<&str>) -> bool {
    stem == Some(PI_PROGRAM)
}

/// How often the startup prompt of Pi checks again, besides at each terminal
/// event (0053 D9).
const RECHECK_INTERVAL: Duration = Duration::from_millis(50);

/// How long the startup prompt of Pi waits for the child to turn bracketed
/// paste on, once nothing else holds it back (0053 D9).
const BRACKETED_PASTE_WAIT: Duration = Duration::from_secs(30);

/// The session note when the startup prompt of Pi was not typed.
pub const NOT_TYPED_NOTE: &str =
    "the startup prompt was not typed: pi did not turn bracketed paste on";

/// The session note when input reached the Pi run before its startup prompt.
pub const INPUT_CAME_FIRST_NOTE: &str =
    "the startup prompt was not typed: input reached pi before it";

/// Types `text` into the agent's terminal after the run's first output, as a
/// paste: wrapped in the bracketed-paste markers when the CLI turned that
/// mode on, so a line break does not submit early. The text is never
/// submitted: the first screen of a CLI may be a trust or permission dialog,
/// and an Enter from here could accept it, so the user submits. The text
/// never passes through a shell or a command line (D5). `events` must have
/// been subscribed before the run started, so its first output is not
/// missed. A failure other than a child that ended is logged. A pasted
/// prompt waits for the person, so `person_input` holds directives back
/// until the person types (0012 A11).
pub fn type_after_first_output(
    runtime: Arc<dyn TerminalRuntime>,
    mut events: Receiver<AgentTerminalEvent>,
    agent_id: AgentId,
    text: String,
    log: ServerLog,
    person_input: PersonInput,
) {
    let Some(run) = runtime.current_run(agent_id) else {
        return;
    };
    thread::spawn(move || {
        if !wait_for_first_output(&mut events, agent_id, run) {
            return;
        }
        match paste_into_run(&*runtime, agent_id, run, &text) {
            Ok(true) => person_input.office_text_left(agent_id, run),
            Ok(false) => {}
            Err(error) => log.error(&format!(
                "the startup prompt could not be typed in: {error}"
            )),
        }
    });
}

/// What the startup prompt of Pi needs to wait for the right moment.
pub struct PiPromptServices {
    pub runtime: Arc<dyn TerminalRuntime>,
    /// Whether a Pi question is open, from its reports.
    pub hooks: HookSessions,
    pub person_input: PersonInput,
    pub log: ServerLog,
}

/// Types `text` into a Pi agent's terminal as a paste, once no question is
/// open (0053 D9): the question hold is closed, the Pi screen check finds no
/// question, and the first report that is not blocked has come or one quiet
/// period has passed after the first output. It checks again at each terminal
/// event and at an interval, once more right before the paste, and pastes
/// only while the child has bracketed paste on, so that a line break of the
/// text can never act as Enter in a list. The text is never submitted. It
/// stops when the run ends, and also, with a session note, when typing that
/// answered no question or a directive reached the run first. `events` must have been subscribed before the
/// run started.
pub fn type_startup_prompt_of_pi(
    services: PiPromptServices,
    events: Receiver<AgentTerminalEvent>,
    agent_id: AgentId,
    text: String,
) {
    let Some(run) = services.runtime.current_run(agent_id) else {
        return;
    };
    thread::spawn(move || {
        let wait = PromptWait {
            services,
            agent_id,
            run,
            timing: PromptTiming::default(),
        };
        wait.until_typed(events, &text);
    });
}

#[derive(Clone, Copy)]
struct PromptTiming {
    recheck: Duration,
    bracketed_paste_wait: Duration,
}

impl Default for PromptTiming {
    fn default() -> Self {
        Self {
            recheck: RECHECK_INTERVAL,
            bracketed_paste_wait: BRACKETED_PASTE_WAIT,
        }
    }
}

/// What lets the startup prompt of Pi go on after the first output.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Release {
    #[default]
    Waiting,
    /// The first report that is not blocked came.
    Report,
    /// One quiet period passed.
    QuietPeriod,
}

/// What the run's events have told so far.
#[derive(Default)]
struct StartupEvents {
    first_output: bool,
    release: Release,
    /// The program status events of the run that this reader has seen.
    program_events_seen: u64,
    /// This reader's receiver lost events, so its counts cannot be trusted.
    lagged: bool,
    /// A `blocked` report came: Pi asked a question in this run.
    question_reported: bool,
}

impl StartupEvents {
    /// The status reports or the quiet period have shown the screen as it
    /// will stay until a person answers.
    fn settled(&self) -> bool {
        self.first_output && self.release != Release::Waiting
    }

    fn read(&mut self, event: TerminalEvent) {
        match event {
            TerminalEvent::FirstOutput => self.first_output = true,
            TerminalEvent::QuietPeriod => self.release_by(Release::QuietPeriod),
            TerminalEvent::ProgramStatusDropped { .. } => self.program_events_seen += 1,
            TerminalEvent::ProgramStatus { state, .. } => {
                self.program_events_seen += 1;
                if state == ProgramState::Blocked {
                    self.question_reported = true;
                } else {
                    self.release_by(Release::Report);
                }
            }
            _ => {}
        }
    }

    /// Only what came after the first output releases the prompt.
    fn release_by(&mut self, release: Release) {
        if self.first_output && self.release == Release::Waiting {
            self.release = release;
        }
    }
}

struct PromptWait {
    services: PiPromptServices,
    agent_id: AgentId,
    run: RunId,
    timing: PromptTiming,
}

/// How a wait step of the startup prompt ends.
enum Step {
    Wait,
    Done,
}

impl PromptWait {
    fn until_typed(&self, mut events: Receiver<AgentTerminalEvent>, text: &str) {
        let mut read_so_far = StartupEvents::default();
        let mut bracketed_wait_began: Option<Instant> = None;
        let mut question_seen = false;
        loop {
            if !self.read_events(&mut events, &mut read_so_far) {
                return;
            }
            self.settle_after_a_lag(&mut read_so_far);
            // Seen at every step, so an answer that came before the prompt
            // was due does not count as typing at the editor.
            question_seen |= read_so_far.question_reported || self.screen_shows_question();
            if read_so_far.settled() && self.question_is_clear(&read_so_far, &mut question_seen) {
                let began = *bracketed_wait_began.get_or_insert_with(Instant::now);
                match self.paste(text, began, question_seen) {
                    Step::Done => return,
                    Step::Wait => {}
                }
            } else {
                bracketed_wait_began = None;
            }
            thread::sleep(self.timing.recheck);
        }
    }

    /// Reads every event that waits. False when the run ended or the events
    /// stopped.
    fn read_events(
        &self,
        events: &mut Receiver<AgentTerminalEvent>,
        read_so_far: &mut StartupEvents,
    ) -> bool {
        let ended = self.services.runtime.current_run(self.agent_id) != Some(self.run)
            || !self.services.runtime.is_running(self.agent_id);
        if ended {
            return false;
        }
        loop {
            match events.try_recv() {
                Ok(item) if item.agent_id == self.agent_id && item.run == self.run => {
                    if matches!(item.event, TerminalEvent::Exited { .. }) {
                        return false;
                    }
                    read_so_far.read(item.event);
                }
                Ok(_) => {}
                // Events were dropped: the output has begun by now.
                Err(TryRecvError::Lagged(_)) => {
                    read_so_far.first_output = true;
                    read_so_far.lagged = true;
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Closed) => return false,
            }
        }
    }

    /// The status machine has taken in every report that was read, the
    /// question hold is closed, and the screen shows no question.
    ///
    /// After a lag the counts of this reader are no longer right, so the
    /// check goes without the barrier; the lag opened the hold, which ends
    /// here once the screen shows no Pi question.
    ///
    /// The barrier cannot wait for ever: a start holds the status order, so
    /// the status bridge applies the events of a run only after its session
    /// record exists, and it applies each one it reads.
    /// `question_seen` turns true once a question or another typing block
    /// held the prompt back.
    fn question_is_clear(&self, read_so_far: &StartupEvents, question_seen: &mut bool) -> bool {
        let pending = !read_so_far.lagged
            && self
                .services
                .hooks
                .program_events_pending(self.agent_id, read_so_far.program_events_seen);
        if pending {
            return false;
        }
        self.services
            .hooks
            .release_hold_of_lost_report(self.agent_id, || self.screen_is_clear());
        let is_clear = !self.services.hooks.blocks_typing(self.agent_id) && self.screen_is_clear();
        *question_seen |= !is_clear;
        is_clear
    }

    /// The run's screen shows no Pi question; no screen yet counts as not
    /// clear.
    fn screen_is_clear(&self) -> bool {
        self.services
            .runtime
            .screen(self.agent_id)
            .is_some_and(|screen| !shows_open_question_with(&screen, QuestionMarkers::Pi))
    }

    /// The run's screen shows a Pi question.
    fn screen_shows_question(&self) -> bool {
        self.services
            .runtime
            .screen(self.agent_id)
            .is_some_and(|screen| shows_open_question_with(&screen, QuestionMarkers::Pi))
    }

    /// A lost event may have been the quiet period: a run that has been quiet
    /// for one quiet period has had it.
    fn settle_after_a_lag(&self, read_so_far: &mut StartupEvents) {
        let quiet_period = self.services.person_input.wait_tracker().quiet_period();
        if read_so_far.lagged
            && self
                .services
                .runtime
                .quiet_for(self.agent_id)
                .is_some_and(|quiet| quiet >= quiet_period)
        {
            read_so_far.release_by(Release::QuietPeriod);
        }
    }

    /// Pastes right after the check of the question, in the same step.
    /// `Done` once the prompt is pasted, the run ended, typing that answered
    /// no question or a directive came first, or the wait for bracketed paste
    /// ran out.
    fn paste(&self, text: &str, bracketed_wait_began: Instant, question_seen: bool) -> Step {
        // A newer start of the agent must not receive this run's prompt.
        if self.services.runtime.current_run(self.agent_id) != Some(self.run) {
            return Step::Done;
        }
        // Typing or a directive came first, not an answer to a question: a
        // prompt pasted after it would wait for an Enter that nobody gives,
        // and hold every later directive.
        if !question_seen && !self.services.person_input.had_no_typing(self.agent_id) {
            self.services
                .hooks
                .append_note(self.agent_id, INPUT_CAME_FIRST_NOTE);
            return Step::Done;
        }
        match self
            .services
            .runtime
            .paste_if_bracketed(self.agent_id, text)
        {
            Ok(true) => {
                self.services
                    .person_input
                    .office_text_left(self.agent_id, self.run);
                Step::Done
            }
            Ok(false) if bracketed_wait_began.elapsed() >= self.timing.bracketed_paste_wait => {
                self.services
                    .hooks
                    .append_note(self.agent_id, NOT_TYPED_NOTE);
                Step::Done
            }
            Ok(false) => Step::Wait,
            Err(TerminalRuntimeError::NotRunning(_)) => Step::Done,
            Err(error) => {
                self.services.log.error(&format!(
                    "the startup prompt could not be typed in: {error}"
                ));
                Step::Done
            }
        }
    }
}

/// Pastes only into the run that asked for it: a newer start of the agent
/// must not receive the earlier run's prompt. A child that ended meanwhile
/// has nobody to type to, which is not a failure. True when it pasted.
fn paste_into_run(
    runtime: &dyn TerminalRuntime,
    agent_id: AgentId,
    run: RunId,
    text: &str,
) -> Result<bool, TerminalRuntimeError> {
    if runtime.current_run(agent_id) != Some(run) {
        return Ok(false);
    }
    match runtime.paste(agent_id, text) {
        Ok(()) => Ok(true),
        Err(TerminalRuntimeError::NotRunning(_)) => Ok(false),
        Err(error) => Err(error),
    }
}

/// True when the run produced output, and false when it ended first or the
/// events stopped.
fn wait_for_first_output(
    events: &mut Receiver<AgentTerminalEvent>,
    agent_id: AgentId,
    run: RunId,
) -> bool {
    loop {
        match events.blocking_recv() {
            Ok(item) if item.agent_id == agent_id && item.run == run => match item.event {
                TerminalEvent::FirstOutput => return true,
                TerminalEvent::Exited { .. } => return false,
                _ => {}
            },
            Ok(_) => {}
            // Events were dropped: the output has begun by now.
            Err(RecvError::Lagged(_)) => return true,
            Err(RecvError::Closed) => return false,
        }
    }
}

#[cfg(test)]
#[path = "typed_input.tests.rs"]
mod tests;
