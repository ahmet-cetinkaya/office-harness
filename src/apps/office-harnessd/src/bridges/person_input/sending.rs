// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a person types while the office sends a text into the same terminal
//! waits here and follows the text (0110).

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Instant;

use hierarchy_application::common::ports::HeldLine;
use kernel::AgentId;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::RunId;

use super::pace::Pace;
use super::{DirectiveHold, PersonInput, TerminalInput, person_bytes};

const CTRL_C: &[u8] = b"\x03";

static LAST_SENDING: AtomicU64 = AtomicU64::new(0);

/// How far the office has come with its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Nothing of the text is typed yet.
    LineChecked,
    /// The text is on its way, or the office waits until it shows.
    Typing,
    /// A person pressed Ctrl+C before the Enter.
    Interrupted,
    /// Nothing can stop the Enter any more, or it is out.
    Entered,
    /// The kept input goes to the CLI.
    Releasing,
}

/// One text of the office on its way into a terminal, with the input of the
/// person that came since its line was found free.
pub(super) struct Sending {
    id: u64,
    run: RunId,
    stage: Stage,
    kept: VecDeque<Vec<u8>>,
}

impl Sending {
    fn new(run: RunId) -> Self {
        Self {
            id: LAST_SENDING.fetch_add(1, Ordering::Relaxed) + 1,
            run,
            stage: Stage::LineChecked,
            kept: VecDeque::new(),
        }
    }

    /// Keeps `input`. Ctrl+C before the Enter ends the sending, unless a key
    /// or a paste waits before it (0110/FR-002).
    pub(super) fn keep(&mut self, input: Vec<u8>) {
        let can_still_stop = matches!(self.stage, Stage::LineChecked | Stage::Typing);
        if can_still_stop
            && person_bytes(&input) == CTRL_C
            && self.kept.iter().all(|it| !is_key_or_paste(it))
        {
            self.stage = Stage::Interrupted;
        }
        self.kept.push_back(input);
    }

    pub(super) fn has_kept_input(&self) -> bool {
        !self.kept.is_empty()
    }
}

enum NextKept {
    Input(Vec<u8>),
    /// All is out, but an Enter that comes now must still wait.
    NoneYet,
    Over,
}

/// False for a click, the wheel, and a change of the focus.
fn is_key_or_paste(input: &[u8]) -> bool {
    !person_bytes(input).is_empty()
}

/// Why nothing of a text was typed.
const INTERRUPTED_BEFORE_THE_TEXT: &str = "a person pressed Ctrl+C";
const SESSION_CHANGED: &str = "the session ended";

/// The input line of a run while the office types into it. When it ends, by
/// `end` or by its drop, the kept input follows.
pub struct TerminalLine {
    runtime: Arc<dyn TerminalRuntime>,
    person_input: PersonInput,
    agent_id: AgentId,
    sending: u64,
}

impl HeldLine for TerminalLine {}

impl Drop for TerminalLine {
    fn drop(&mut self) {
        self.person_input
            .release(&self.runtime, self.agent_id, self.sending);
    }
}

impl PersonInput {
    /// Holds the input line of the agent's run when nothing of a person holds
    /// it. The look and the hold are one step: a key that came before is seen,
    /// and one that comes later waits (0110/FR-001).
    #[must_use]
    pub fn hold_line(
        &self,
        runtime: &Arc<dyn TerminalRuntime>,
        agent_id: AgentId,
        is_for_task: bool,
    ) -> Option<TerminalLine> {
        let run = runtime.current_run(agent_id)?;
        let now = Instant::now();
        self.settle_answer(agent_id);
        self.settle_left_command(agent_id, now);
        let mut terminals = self.locked();
        let terminal = terminals.entry(agent_id).or_default();
        let is_free = match self.hold_of(terminal, Some(run), now) {
            None => true,
            Some(DirectiveHold::PendingOfficeText) => is_for_task && terminal.had_no_typing(),
            Some(_) => false,
        };
        if !is_free || terminal.sending.is_some() {
            return None;
        }
        let sending = Sending::new(run);
        let id = sending.id;
        terminal.sending = Some(sending);
        Some(TerminalLine {
            runtime: Arc::clone(runtime),
            person_input: self.clone(),
            agent_id,
            sending: id,
        })
    }

    /// The sending that holds the agent's line now.
    pub(in crate::bridges) fn sending_of(&self, agent_id: AgentId) -> Option<u64> {
        self.of_sending(agent_id, None, |sending| sending.id)
    }

    /// The office is about to type the text.
    ///
    /// # Errors
    /// Why it must type nothing.
    pub(in crate::bridges) fn begin_text(
        &self,
        agent_id: AgentId,
        id: u64,
    ) -> Result<(), &'static str> {
        self.of_sending(agent_id, Some(id), |sending| {
            if sending.stage == Stage::Interrupted {
                return Err(INTERRUPTED_BEFORE_THE_TEXT);
            }
            sending.stage = Stage::Typing;
            Ok(())
        })
        .unwrap_or(Err(SESSION_CHANGED))
    }

    pub(in crate::bridges) fn is_interrupted(&self, agent_id: AgentId, id: u64) -> bool {
        self.of_sending(agent_id, Some(id), |sending| {
            sending.stage == Stage::Interrupted
        })
        .unwrap_or(false)
    }

    /// The office is about to press Enter. False when a person pressed Ctrl+C
    /// first; from now on Ctrl+C waits like any key.
    pub(in crate::bridges) fn begin_enter(&self, agent_id: AgentId, id: u64) -> bool {
        self.of_sending(agent_id, Some(id), |sending| {
            if sending.stage == Stage::Interrupted {
                return false;
            }
            sending.stage = Stage::Entered;
            true
        })
        .unwrap_or(false)
    }

    /// Ends the sending: the kept input goes to the CLI on a thread of its own,
    /// so that the caller, which can hold locks, waits for none of it. Nothing
    /// to do for a sending that ended or whose session was replaced.
    pub(in crate::bridges) fn release(
        &self,
        runtime: &Arc<dyn TerminalRuntime>,
        agent_id: AgentId,
        id: u64,
    ) {
        let Some((run, follows_enter)) = self.begin_release(agent_id, id) else {
            return;
        };
        let (runtime, person_input) = (Arc::clone(runtime), self.clone());
        thread::spawn(move || {
            let screen = || runtime.screen(agent_id).unwrap_or_default();
            let mut pace = Pace::new(follows_enter, screen);
            loop {
                let input = match person_input.next_kept(agent_id, id, pace.is_enter_free()) {
                    NextKept::Input(input) => input,
                    NextKept::NoneYet => {
                        pace.wait_for_input();
                        continue;
                    }
                    NextKept::Over => return,
                };
                pace.wait_before(&input);
                // A key for an ended session is no typing in the next one.
                if !person_input.is_sending(agent_id, id) {
                    return;
                }
                person_input.stamp(agent_id, &input);
                if runtime.write_to_run(agent_id, run, &input).is_err() {
                    // The session ended, and its input with it.
                    person_input.forget_sending(agent_id, id);
                    return;
                }
            }
        });
    }

    /// The run whose kept input is to follow now, and whether it follows the
    /// Enter of the office. A sending without kept input is over at once.
    fn begin_release(&self, agent_id: AgentId, id: u64) -> Option<(RunId, bool)> {
        let mut terminals = self.locked();
        let terminal = terminals.get_mut(&agent_id)?;
        let sending = terminal
            .sending
            .as_mut()
            .filter(|sending| sending.id == id && sending.stage != Stage::Releasing)?;
        if sending.kept.is_empty() {
            terminal.sending = None;
            return None;
        }
        let follows_enter = sending.stage == Stage::Entered;
        sending.stage = Stage::Releasing;
        Some((sending.run, follows_enter))
    }

    /// The next kept input. Without one a sending that `may_end` is over in the
    /// same step, so later input never overtakes kept input.
    fn next_kept(&self, agent_id: AgentId, id: u64, may_end: bool) -> NextKept {
        let mut terminals = self.locked();
        let Some(terminal) = terminals.get_mut(&agent_id) else {
            return NextKept::Over;
        };
        let Some(sending) = terminal.sending.as_mut().filter(|it| it.id == id) else {
            return NextKept::Over;
        };
        match sending.kept.pop_front() {
            Some(input) => NextKept::Input(input),
            None if may_end => {
                terminal.sending = None;
                NextKept::Over
            }
            None => NextKept::NoneYet,
        }
    }

    fn is_sending(&self, agent_id: AgentId, id: u64) -> bool {
        self.of_sending(agent_id, Some(id), |_| ()).is_some()
    }

    fn forget_sending(&self, agent_id: AgentId, id: u64) {
        if let Some(terminal) = self.locked().get_mut(&agent_id) {
            terminal.sending.take_if(|sending| sending.id == id);
        }
    }

    /// Reads or changes the sending of the agent, when it is `id` or any.
    fn of_sending<T>(
        &self,
        agent_id: AgentId,
        id: Option<u64>,
        act: impl FnOnce(&mut Sending) -> T,
    ) -> Option<T> {
        self.locked()
            .get_mut(&agent_id)
            .and_then(|terminal| terminal.sending.as_mut())
            .filter(|sending| id.is_none_or(|id| sending.id == id))
            .map(act)
    }
}

impl TerminalInput {
    /// Whether the kept input of a sending counts as typing of a person.
    pub(super) fn has_kept_input(&self) -> bool {
        self.sending.as_ref().is_some_and(Sending::has_kept_input)
    }
}
