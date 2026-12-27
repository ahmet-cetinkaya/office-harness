// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use kernel::AgentId;
use terminal_application::common::models::{RunId, ScreenQuestion};
use terminal_domain::services::{
    InputDraft, QuestionKeys, SentLine, query_answer_length, viewer_report_length, without_reports,
};

mod pace;
mod sending;

use sending::Sending;

use super::hook_sessions::HookSessions;
use super::wait_tracker::WaitTracker;

/// How long after a person's last input the office keeps directives out of
/// that terminal (0012/FR-002).
pub const PERSON_TYPING_PAUSE: Duration = Duration::from_secs(30);

/// Told of each line that a person or the office is about to send into an
/// agent's terminal.
pub type LineListener = Box<dyn Fn(AgentId) + Send + Sync>;

/// A line that a person sent to an agent in its terminal, apart from a choice
/// at a menu or a question of the screen, a command of the program, and a line
/// whose text no key showed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonLine {
    /// The person typed it.
    Own,
    /// The office typed it without Enter, and the person pressed Enter.
    OfOffice,
}

/// Told of each `PersonLine`.
pub type PersonLineListener = Box<dyn Fn(AgentId, PersonLine) + Send + Sync>;

/// Tells what the screen of an agent says of its questions now, or `None`
/// when its terminal does not run.
pub type ScreenQuestionReader = Box<dyn Fn(AgentId) -> Option<ScreenQuestion> + Send + Sync>;

/// How often a text shows at an agent's input line now, or `None` when its
/// terminal does not run.
pub type ShownTextCounter = Box<dyn Fn(AgentId, &str) -> Option<usize> + Send + Sync>;

/// How long a name command must be gone from the screen before its line counts
/// as clear, so that a redraw does not pass for one (0102/FR-003).
const LINE_CLEAR_AFTER: Duration = Duration::from_secs(1);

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

/// Where a question was seen (0094 Terms). It alone decides when the
/// question is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QuestionSource {
    PermissionAsk,
    Screen,
}

/// One question of one run. A number counts within a run, and each source
/// counts on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Question {
    source: QuestionSource,
    run: RunId,
    number: u64,
}

/// What the person typed at one question, which may turn out to be an answer
/// key (0094).
struct Answer {
    question: Question,
    keys: QuestionKeys,
    /// The input line without the keys of the question.
    line_without_keys: InputDraft,
}

/// A name command that the office could not remove from the input line of
/// `run`, because the person was there or the line kept it (0102/FR-003).
#[derive(Debug, Clone)]
pub struct LeftCommand {
    run: RunId,
    text: String,
    /// How often the text showed before the office typed it.
    shown_before: usize,
    /// The screen showed the command, so its absence means something.
    has_shown: bool,
    gone_since: Option<Instant>,
}

impl LeftCommand {
    #[must_use]
    pub fn new(run: RunId, text: String, shown_before: usize, has_shown: bool) -> Self {
        Self {
            run,
            text,
            shown_before,
            has_shown,
            gone_since: None,
        }
    }

    /// Reads the screen once more. True once the line is clear of the command.
    fn is_gone(&mut self, times_shown: usize, now: Instant) -> bool {
        if times_shown > self.shown_before {
            self.has_shown = true;
            self.gone_since = None;
            return false;
        }
        self.has_shown
            && now.duration_since(*self.gone_since.get_or_insert(now)) >= LINE_CLEAR_AFTER
    }
}

/// How often a person did anything in a terminal, a click too; the terminal's
/// own replies to the program's queries do not count. A count and not a time:
/// a key is stamped before it is written, so its time can be older than a
/// write of the office that it follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PersonActions(u64);

#[derive(Default)]
struct TerminalInput {
    last_input: Option<Instant>,
    person_actions: PersonActions,
    /// When a person last typed or pasted; the terminal's own replies to
    /// the program's queries do not count.
    last_person_typing: Option<Instant>,
    /// What the person typed at the input line and has not sent or cleared
    /// (0012 A5), the keys of an open question with it.
    draft: InputDraft,
    /// The keys of a question that is not known to be over.
    answer: Option<Answer>,
    /// The run into which the office typed text without Enter that waits
    /// for the person: a startup prompt or an unsubmitted directive.
    pending_office_text: Option<RunId>,
    /// A name command that stays at the input line until the line is clear.
    left_command: Option<LeftCommand>,
    /// When the office last typed a directive in (0019 A5).
    last_directive: Option<Instant>,
    /// The text of the office that is on its way into the terminal (0110).
    sending: Option<Sending>,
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
    person_line_listener: Arc<OnceLock<PersonLineListener>>,
    /// Told when a person types, for the question hold of a Pi run (0053 D9).
    hooks: Option<HookSessions>,
    /// Reads the question on an agent's screen (0094).
    screen_questions: Option<Arc<ScreenQuestionReader>>,
    /// Looks for a left name command (0102).
    shown_texts: Option<Arc<ShownTextCounter>>,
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

    /// Reads the questions on the screens from `reader`, so that an answer key
    /// at one stops counting as unsent text (0094/FR-001).
    #[must_use]
    pub fn with_screen_questions(mut self, reader: ScreenQuestionReader) -> Self {
        self.screen_questions = Some(Arc::new(reader));
        self
    }

    /// Looks with `counter` whether a name command that the office left at an
    /// input line is still there.
    #[must_use]
    pub fn with_shown_texts(mut self, counter: ShownTextCounter) -> Self {
        self.shown_texts = Some(Arc::new(counter));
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

    /// Sets the listener of the person's lines for every clone. Only the first
    /// call counts, and later calls change nothing.
    pub fn set_person_line_listener(&self, listener: PersonLineListener) {
        let _ = self.person_line_listener.set(listener);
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

    /// The question that is open in the agent's terminal now. In an exact
    /// session only a permission ask is one (0094 Terms).
    fn open_question(&self, agent_id: AgentId) -> Option<Question> {
        if let Some(hooks) = &self.hooks {
            if let Some((run, number)) = hooks.asked_question(agent_id) {
                return Some(Question {
                    source: QuestionSource::PermissionAsk,
                    run,
                    number,
                });
            }
            if hooks.is_exact(agent_id) {
                return None;
            }
        }
        self.screen_question(agent_id)
            .filter(|on_screen| on_screen.shows)
            .map(|on_screen| Question {
                source: QuestionSource::Screen,
                run: on_screen.run,
                number: on_screen.number,
            })
    }

    fn screen_question(&self, agent_id: AgentId) -> Option<ScreenQuestion> {
        self.screen_questions.as_ref()?(agent_id)
    }

    /// A menu, such as that of `/model`, looks like a question on the screen.
    /// Hooks do not tell of it, so the screen counts in an exact session too.
    fn shows_a_menu(&self, agent_id: AgentId) -> bool {
        self.screen_question(agent_id)
            .is_some_and(|on_screen| on_screen.shows)
    }

    fn is_over(&self, agent_id: AgentId, question: Question) -> bool {
        let open = (question.run, question.number);
        match question.source {
            QuestionSource::PermissionAsk => {
                let asked = self
                    .hooks
                    .as_ref()
                    .and_then(|it| it.asked_question(agent_id));
                asked != Some(open)
            }
            QuestionSource::Screen => self
                .screen_question(agent_id)
                .is_none_or(|it| (it.run, it.number) != open || it.is_over),
        }
    }

    /// Ends the keys of a question that is over, so that an answer key counts
    /// no more (0094/FR-001). Nothing tells when a question ends, so each
    /// reader of the draft calls this first. The question is asked for
    /// outside the lock, and the answer counts only for that question.
    fn settle_answer(&self, agent_id: AgentId) {
        let question = self
            .locked()
            .get(&agent_id)
            .and_then(|terminal| terminal.answer.as_ref())
            .map(|answer| answer.question);
        if let Some(question) = question.filter(|it| self.is_over(agent_id, *it))
            && let Some(terminal) = self.locked().get_mut(&agent_id)
        {
            terminal.end_question(question);
        }
    }

    /// Takes one input of a window and gives what goes to the CLI now: all of
    /// it, or nothing while the office sends a text there, because then it
    /// waits and follows that text (0110/FR-001). Only the answers of the
    /// terminal to the CLI never wait.
    #[must_use]
    pub fn receive(&self, agent_id: AgentId, bytes: Vec<u8>) -> Vec<u8> {
        let passing = self.keep_while_sending(agent_id, bytes);
        if !passing.is_empty() {
            self.stamp(agent_id, &passing);
        }
        passing
    }

    /// Keeps the input when the office sends. Otherwise it marks it in the
    /// same step, so that no sending starts before the input is out.
    fn keep_while_sending(&self, agent_id: AgentId, bytes: Vec<u8>) -> Vec<u8> {
        let mut terminals = self.locked();
        let terminal = terminals.entry(agent_id).or_default();
        let Some(sending) = &mut terminal.sending else {
            terminal.last_input = Some(Instant::now());
            return bytes;
        };
        let of_person = without_answers(&bytes);
        if of_person.is_empty() {
            return bytes;
        }
        let answers = answers_alone(&bytes);
        sending.keep(of_person);
        answers
    }

    /// An input reached the terminal: it updates the person's unsent text.
    /// Only a key or a paste of the person ends the wait of office text; a
    /// report that the terminal sends on its own, such as a focus report at
    /// a click, leaves that text at the input line (0012/FR-002).
    pub fn stamp(&self, agent_id: AgentId, bytes: &[u8]) {
        self.stamp_at(agent_id, bytes, Instant::now());
    }

    fn stamp_at(&self, agent_id: AgentId, bytes: &[u8], at: Instant) {
        // Before the status event that the input causes (0022 D2).
        self.waits.wait_end(agent_id);
        // The terminal's own replies are no text at the input line, so the
        // unsent text is read from the person's bytes alone.
        let keys = person_bytes(bytes);
        let typed_by_person = !keys.is_empty();
        self.settle_answer(agent_id);
        let question = typed_by_person
            .then(|| self.open_question(agent_id))
            .flatten();
        let is_choice = typed_by_person && (question.is_some() || self.shows_a_menu(agent_id));
        let (sends_a_line, person_line) = {
            let mut terminals = self.locked();
            let terminal = terminals.entry(agent_id).or_default();
            terminal.last_input = Some(at);
            if !without_answers(bytes).is_empty() {
                terminal.person_actions.0 += 1;
            }
            let office_text_waited = terminal.pending_office_text.is_some();
            if typed_by_person {
                terminal.last_person_typing = Some(at);
                terminal.pending_office_text = None;
            }
            match terminal.read_input(&keys, question, is_choice) {
                SentLine::WithText => (true, Some(PersonLine::Own)),
                SentLine::Command | SentLine::Unseen => (true, None),
                SentLine::Empty => (
                    office_text_waited,
                    office_text_waited.then_some(PersonLine::OfOffice),
                ),
                SentLine::Nothing => (false, None),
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
        if let (Some(line), Some(listener)) = (person_line, self.person_line_listener.get()) {
            listener(agent_id, line);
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
    /// person until their next key or paste, or the run's end.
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

    /// Runs `write`, which puts text of the office at the input line, only
    /// while nothing of the person holds the line. Both are one step, so no
    /// key of the person gets between them. Answers what the person did until
    /// then, for `write_unless_person_acted` (0102 D5a).
    pub fn write_at_free_line<T>(
        &self,
        agent_id: AgentId,
        current_run: RunId,
        write: impl FnOnce() -> T,
    ) -> Option<(T, PersonActions)> {
        let now = Instant::now();
        self.settle_answer(agent_id);
        self.settle_left_command(agent_id, now);
        let mut terminals = self.locked();
        let terminal = terminals.entry(agent_id).or_default();
        let is_held =
            terminal.sending.is_some() || self.hold_of(terminal, Some(current_run), now).is_some();
        (!is_held).then(|| (write(), terminal.person_actions))
    }

    /// Runs `write`, which sends keys of the office, only when the person did
    /// nothing in the terminal since `before`. Both are one step: a key of the
    /// person that comes now reaches the terminal after those keys (0102 D5a).
    pub fn write_unless_person_acted<T>(
        &self,
        agent_id: AgentId,
        before: PersonActions,
        write: impl FnOnce() -> T,
    ) -> Option<T> {
        let terminals = self.locked();
        let now = terminals
            .get(&agent_id)
            .map_or(PersonActions(0), |terminal| terminal.person_actions);
        (now == before).then(write)
    }

    /// The office leaves a name command at the input line. It holds directives
    /// until the person sends or clears the line, or until the screen showed
    /// the command and shows it no more (0102/FR-003).
    pub fn name_command_left(&self, agent_id: AgentId, command: LeftCommand) {
        self.locked().entry(agent_id).or_default().left_command = Some(command);
    }

    /// Ends the wait of a left name command that the screen shows no more.
    /// Nothing tells of that, so each reader calls this first. The screen is
    /// read outside the lock.
    fn settle_left_command(&self, agent_id: AgentId, now: Instant) {
        let left = self
            .locked()
            .get(&agent_id)
            .and_then(|terminal| terminal.left_command.clone());
        let (Some(left), Some(counter)) = (left, &self.shown_texts) else {
            return;
        };
        let Some(times_shown) = counter(agent_id, &left.text) else {
            return;
        };
        if let Some(terminal) = self.locked().get_mut(&agent_id) {
            terminal
                .left_command
                .take_if(|command| command.is_gone(times_shown, now));
        }
    }

    /// True when, since the agent's session started, no person typed or
    /// pasted into its terminal and the office typed no directive into it.
    /// The terminal's own replies to the program's queries do not count, and
    /// office text that waits there (the startup prompt) is not input: a task
    /// joins it (0052 D5).
    #[must_use]
    pub fn had_no_typing(&self, agent_id: AgentId) -> bool {
        self.locked()
            .get(&agent_id)
            .is_none_or(TerminalInput::had_no_typing)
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
        self.settle_answer(agent_id);
        self.settle_left_command(agent_id, now);
        self.hold_of(self.locked().get(&agent_id)?, current_run, now)
    }

    fn hold_of(
        &self,
        terminal: &TerminalInput,
        current_run: Option<RunId>,
        now: Instant,
    ) -> Option<DirectiveHold> {
        let typed_within_the_pause = terminal
            .last_input
            .is_some_and(|at| now.duration_since(at) < self.typing_pause());
        if typed_within_the_pause || terminal.has_kept_input() {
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
        self.settle_answer(agent_id);
        self.settle_left_command(agent_id, Instant::now());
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

/// What a person typed or pasted of an input, the one judge of that: a
/// terminal's own replies are not that. The replies that `is_typing` counts
/// as typing are left out here too: a cursor position report (a person's
/// Ctrl+F3 sends the same bytes and edits no text), the status report, and
/// the answers to the kitty keyboard query and the color scheme report that
/// Pi asks for.
fn person_bytes(bytes: &[u8]) -> Vec<u8> {
    without_reports(bytes, |input| {
        terminal_report_length(input).or_else(|| viewer_report_length(input))
    })
}

/// What a person did, a click or a change of the focus too: the input without
/// the answers of the terminal to the queries of the CLI.
fn without_answers(bytes: &[u8]) -> Vec<u8> {
    without_reports(bytes, |input| {
        terminal_report_length(input).or_else(|| query_answer_length(input))
    })
}

/// The answers of the terminal to the queries of the CLI, without the rest.
fn answers_alone(bytes: &[u8]) -> Vec<u8> {
    let mut answers = Vec::new();
    let _ = without_reports(bytes, |input| {
        let length = terminal_report_length(input).or_else(|| query_answer_length(input))?;
        answers.extend_from_slice(&input[..length]);
        Some(length)
    });
    answers
}

/// The length of the report at the start of `input`: `ESC [ row ; column R`,
/// `ESC [ 0 n`
/// (status), or `ESC [ ?` and numbers ended by `u` (keyboard flags) or `n` (color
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
        (false, b'n') => &body[..numbers_end] == b"0",
        _ => false,
    };
    is_report.then_some(input.len() - body.len() + numbers_end + 1)
}

impl TerminalInput {
    /// Counts one input at the line. `question` is the open question that the
    /// person typed at. A key at any open question belongs to the answer that
    /// is not over yet, so two keys can never pass as two answer keys.
    /// `is_choice` says that the keys choose on the screen and are no text at
    /// the input line.
    fn read_input(
        &mut self,
        bytes: &[u8],
        question: Option<Question>,
        is_choice: bool,
    ) -> SentLine {
        if let Some(question) = question {
            self.answer
                .get_or_insert_with(|| Answer {
                    question,
                    keys: QuestionKeys::default(),
                    line_without_keys: self.draft.clone(),
                })
                .keys
                .feed(bytes);
        } else if let Some(answer) = &mut self.answer {
            let _ = answer.line_without_keys.feed(bytes);
        }
        let line_ends = self.draft.line_ends();
        let sent = if is_choice {
            self.draft.feed_choice(bytes)
        } else {
            self.draft.feed(bytes)
        };
        if self.draft.line_ends() > line_ends {
            self.left_command = None;
        }
        sent
    }

    fn had_no_typing(&self) -> bool {
        self.last_person_typing.is_none()
            && self.last_directive.is_none()
            && self.left_command.is_none()
    }

    fn end_question(&mut self, question: Question) {
        let answer = self.answer.take_if(|answer| answer.question == question);
        if let Some(answer) = answer.filter(|answer| answer.keys.are_an_answer_key()) {
            self.draft = answer.line_without_keys;
        }
    }

    /// Office text from an older run is ignored.
    fn office_text_waits(&self, current_run: Option<RunId>) -> bool {
        let left_in = self.left_command.as_ref().map(|command| command.run);
        current_run.is_some() && (self.pending_office_text == current_run || left_in == current_run)
    }

    fn has_waiting_text(&self, current_run: Option<RunId>) -> bool {
        self.draft.is_unsent() || self.office_text_waits(current_run)
    }
}

#[cfg(test)]
#[path = "person_input.tests.rs"]
mod tests;
