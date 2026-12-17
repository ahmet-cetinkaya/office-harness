// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use kernel::AgentId;
use terminal_application::common::models::RunId;
use terminal_domain::services::{InputDraft, SentLine, is_typing};

use super::hook_sessions::HookSessions;
use super::wait_tracker::WaitTracker;

/// How long after a person's last input the office keeps directives out of
/// that terminal (0012/FR-002).
pub const PERSON_TYPING_PAUSE: Duration = Duration::from_secs(30);

/// Told of each line that a person or the office is about to send into an
/// agent's terminal.
pub type LineListener = Box<dyn Fn(AgentId) + Send + Sync>;

/// Which of the person's holds keeps directives out of a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectiveHold {
    /// The person typed within the typing pause.
    PersonTyped,
    /// The person's typed text waits unsent at the input line.
    UnsentPersonText,
    /// Office text typed without Enter waits for the person.
    PendingOfficeText,
}

#[derive(Default)]
struct TerminalInput {
    last_input: Option<Instant>,
    /// When a person last typed or pasted; the terminal's own replies to
    /// the program's queries do not count.
    last_person_typing: Option<Instant>,
    /// What the person typed at the input line and has not sent or cleared
    /// (0012 A5).
    draft: InputDraft,
    /// The run into which the office typed text without Enter that waits
    /// for the person: a startup prompt or an unsubmitted directive.
    pending_office_text: Option<RunId>,
    /// When the office last typed a directive in (0019 A5).
    last_directive: Option<Instant>,
}

/// What people type into each terminal, as far as directives need it: when
/// they last typed, whether text they typed waits unsent (0012 A5), and
/// whether text the office typed without Enter still waits for them (0012
/// A11). Each input of a person or of the office is also a wait end for the
/// wait tracker (0022 D2). Clones share one record.
#[derive(Clone, Default)]
pub struct PersonInput {
    terminals: Arc<Mutex<HashMap<AgentId, TerminalInput>>>,
    waits: WaitTracker,
    typing_pause: Arc<OnceLock<Duration>>,
    line_listener: Arc<OnceLock<LineListener>>,
    /// Told when a person types, for the question hold of a Pi run (0053 D9).
    hooks: Option<HookSessions>,
}

impl PersonInput {
    /// Records into `waits`, so that the tracker that the status code asks
    /// is the one that these inputs end waits in.
    #[must_use]
    pub fn with_wait_tracker(mut self, waits: WaitTracker) -> Self {
        self.waits = waits;
        self
    }

    /// Tells `hooks` of each input that a person typed or pasted, with its
    /// instant.
    #[must_use]
    pub fn with_hook_sessions(mut self, hooks: HookSessions) -> Self {
        self.hooks = Some(hooks);
        self
    }

    /// The tracker that this record tells of wait ends.
    #[must_use]
    pub fn wait_tracker(&self) -> &WaitTracker {
        &self.waits
    }

    /// Sets the typing pause for every clone; tests shorten it. Only the
    /// first call counts, and later calls change nothing.
    pub fn set_typing_pause(&self, typing_pause: Duration) {
        let _ = self.typing_pause.set(typing_pause);
    }

    /// Sets the listener of sent lines for every clone. Only the first call
    /// counts, and later calls change nothing.
    pub fn set_line_listener(&self, listener: LineListener) {
        let _ = self.line_listener.set(listener);
    }

    /// Called before the line reaches the CLI, so that a listener that looks
    /// for what the line creates starts in time.
    fn line_sent(&self, agent_id: AgentId) {
        if let Some(listener) = self.line_listener.get() {
            listener(agent_id);
        }
    }

    fn typing_pause(&self) -> Duration {
        self.typing_pause
            .get()
            .copied()
            .unwrap_or(PERSON_TYPING_PAUSE)
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<AgentId, TerminalInput>> {
        self.terminals
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// A person's input reached the terminal: it updates their unsent text,
    /// and it ends the wait of any office text, since the person has seen
    /// the terminal.
    pub fn stamp(&self, agent_id: AgentId, bytes: &[u8]) {
        self.stamp_at(agent_id, bytes, Instant::now());
    }

    fn stamp_at(&self, agent_id: AgentId, bytes: &[u8], at: Instant) {
        // Before the status event that the input causes (0022 D2).
        self.waits.wait_end(agent_id);
        let typed_by_person = is_person_input(bytes);
        let sends_a_line = {
            let mut terminals = self.locked();
            let terminal = terminals.entry(agent_id).or_default();
            terminal.last_input = Some(at);
            if typed_by_person {
                terminal.last_person_typing = Some(at);
            }
            let office_text_waited = terminal.pending_office_text.take().is_some();
            match terminal.draft.feed(bytes) {
                SentLine::WithText => true,
                SentLine::Empty => office_text_waited,
                SentLine::Nothing => false,
            }
        };
        if let Some(hooks) = self.hooks.as_ref().filter(|_| typed_by_person) {
            hooks.person_typed(agent_id, at);
            if sends_a_line {
                hooks.person_submitted(agent_id, at);
            }
        }
        if sends_a_line {
            self.line_sent(agent_id);
        }
    }

    /// The office is about to press Enter after a directive it typed.
    pub fn office_line_sending(&self, agent_id: AgentId) {
        self.line_sent(agent_id);
    }

    /// True when a person's input reached the agent's terminal at or after
    /// `since` (0019 A5).
    #[must_use]
    pub fn typed_since(&self, agent_id: AgentId, since: Instant) -> bool {
        self.locked()
            .get(&agent_id)
            .and_then(|terminal| terminal.last_input)
            .is_some_and(|at| at >= since)
    }

    /// The office is about to type a directive into the agent's terminal.
    pub fn directive_typed(&self, agent_id: AgentId) {
        self.waits.wait_end(agent_id);
        self.locked().entry(agent_id).or_default().last_directive = Some(Instant::now());
    }

    /// True when the office typed a directive into the agent's terminal at
    /// or after `since` (0019 A5).
    #[must_use]
    pub fn directive_typed_since(&self, agent_id: AgentId, since: Instant) -> bool {
        self.locked()
            .get(&agent_id)
            .and_then(|terminal| terminal.last_directive)
            .is_some_and(|at| at >= since)
    }

    /// A new session starts with an empty input line.
    pub fn session_started(&self, agent_id: AgentId) {
        self.locked().remove(&agent_id);
    }

    /// The office typed text without Enter into `run`, which waits for the
    /// person until their next input or the run's end.
    pub fn office_text_left(&self, agent_id: AgentId, run: RunId) {
        self.waits.wait_end(agent_id);
        self.locked()
            .entry(agent_id)
            .or_default()
            .pending_office_text = Some(run);
    }

    /// The office pressed Enter in `run`: the office text that waited at the
    /// input line went with it, so it holds nothing more (0052 D5).
    pub fn office_text_submitted(&self, agent_id: AgentId, run: RunId) {
        if let Some(terminal) = self.locked().get_mut(&agent_id)
            && terminal.pending_office_text == Some(run)
        {
            terminal.pending_office_text = None;
        }
    }

    /// True when, since the agent's session started, no person's input
    /// reached its terminal and the office typed no directive into it. Office
    /// text that waits there (the startup prompt) is not input: a task joins
    /// it (0052 D5).
    #[must_use]
    pub fn had_no_input(&self, agent_id: AgentId) -> bool {
        self.locked().get(&agent_id).is_none_or(|terminal| {
            terminal.last_input.is_none() && terminal.last_directive.is_none()
        })
    }

    /// True when, since the agent's session started, no person typed or
    /// pasted into its terminal and the office typed no directive into it.
    /// Unlike `had_no_input`, the terminal's own replies to the program's
    /// queries do not count.
    #[must_use]
    pub fn had_no_typing(&self, agent_id: AgentId) -> bool {
        self.locked().get(&agent_id).is_none_or(|terminal| {
            terminal.last_person_typing.is_none() && terminal.last_directive.is_none()
        })
    }

    /// True while a person typed within the pause, their typed text waits
    /// unsent, or office text waits for them in the agent's current run.
    /// Office text from an older run is ignored.
    #[must_use]
    pub fn holds_directives(&self, agent_id: AgentId, current_run: Option<RunId>) -> bool {
        self.holds_directives_at(agent_id, current_run, Instant::now())
    }

    fn holds_directives_at(
        &self,
        agent_id: AgentId,
        current_run: Option<RunId>,
        now: Instant,
    ) -> bool {
        self.directive_hold_at(agent_id, current_run, now).is_some()
    }

    /// Which hold keeps directives out of the agent's terminal, the first
    /// that applies in the order of `DirectiveHold` (0058/FR-002).
    #[must_use]
    pub fn directive_hold(
        &self,
        agent_id: AgentId,
        current_run: Option<RunId>,
    ) -> Option<DirectiveHold> {
        self.directive_hold_at(agent_id, current_run, Instant::now())
    }

    fn directive_hold_at(
        &self,
        agent_id: AgentId,
        current_run: Option<RunId>,
        now: Instant,
    ) -> Option<DirectiveHold> {
        let terminals = self.locked();
        let terminal = terminals.get(&agent_id)?;
        if terminal
            .last_input
            .is_some_and(|at| now.duration_since(at) < self.typing_pause())
        {
            Some(DirectiveHold::PersonTyped)
        } else if terminal.draft.is_unsent() {
            Some(DirectiveHold::UnsentPersonText)
        } else if terminal.office_text_waits(current_run) {
            Some(DirectiveHold::PendingOfficeText)
        } else {
            None
        }
    }

    /// True while the person's typed text waits unsent at the input line, or
    /// office text waits for them in the agent's current run. A sleep would
    /// lose that text (0018/FR-002 e).
    #[must_use]
    pub fn holds_text(&self, agent_id: AgentId, current_run: Option<RunId>) -> bool {
        self.locked()
            .get(&agent_id)
            .is_some_and(|terminal| terminal.has_waiting_text(current_run))
    }

    /// How long ago a person's input last reached the agent's terminal, or
    /// `None` when none did since the server started.
    #[must_use]
    pub fn since_last_input(&self, agent_id: AgentId) -> Option<Duration> {
        self.locked()
            .get(&agent_id)
            .and_then(|terminal| terminal.last_input)
            .map(|at| at.elapsed())
    }
}

/// What a person typed or pasted, for the question hold: a terminal's own
/// replies are not that. The replies that `is_typing` counts as typing are
/// left out here too: a cursor position report (a person's Ctrl+F3 sends the
/// same bytes, so the hold only ends later for it), and the answers to the
/// kitty keyboard query and the color scheme report that Pi asks for.
fn is_person_input(bytes: &[u8]) -> bool {
    let mut kept = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if let Some(length) = terminal_report_length(&bytes[index..]) {
            index += length;
        } else {
            kept.push(bytes[index]);
            index += 1;
        }
    }
    is_typing(&kept)
}

/// The length of the report at the start of `input`: `ESC [ row ; column R`,
/// or `ESC [ ?` and numbers ended by `u` (keyboard flags) or `n` (color
/// scheme).
fn terminal_report_length(input: &[u8]) -> Option<usize> {
    let body = input.strip_prefix(b"\x1b[")?;
    let (private, body) = match body.strip_prefix(b"?") {
        Some(rest) => (true, rest),
        None => (false, body),
    };
    let numbers_end = body
        .iter()
        .position(|byte| !(byte.is_ascii_digit() || *byte == b';'))?;
    let is_report = match (private, body[numbers_end]) {
        (true, b'u' | b'n') => numbers_end > 0,
        (false, b'R') => body[..numbers_end].split(|byte| *byte == b';').count() == 2,
        _ => false,
    };
    is_report.then_some(input.len() - body.len() + numbers_end + 1)
}

impl TerminalInput {
    /// Office text from an older run is ignored.
    fn office_text_waits(&self, current_run: Option<RunId>) -> bool {
        self.pending_office_text.is_some() && self.pending_office_text == current_run
    }

    fn has_waiting_text(&self, current_run: Option<RunId>) -> bool {
        self.draft.is_unsent() || self.office_text_waits(current_run)
    }
}

#[cfg(test)]
#[path = "person_input.tests.rs"]
mod tests;
