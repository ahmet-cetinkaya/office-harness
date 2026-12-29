// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Write as _;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use agent_application::commands::resume_agent::{ContinueRefusal, ResumeAgentHandler};
use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::briefing_gifts::BriefingGifts;
use agent_application::common::briefing_service::BriefingService;
use agent_application::common::errors::ApplicationError;
use agent_application::common::interfaces::{AgentStore, Clock};
use agent_application::common::models::AgentAction;
use agent_application::common::models::{BriefingSource, ChangeNote, GivenBriefing, SessionHolds};
use agent_domain::enums::AgentStatus;
use agent_domain::services::command_program_stem;
use agent_domain::services::{
    Briefing, BriefingPart, BriefingWay, CutPart, Holding, PartName, Telling, telling,
};
use agent_domain::value_objects::{AgentCommand, Objective, TaskSource, TaskText};
use agent_presentation::agent_task_event;
use agent_presentation::mappings::agent_changed_event;
use hierarchy_application::commands::send_directive::{Origin, Sender, WaitingDirective};
use hierarchy_application::common::ports::{
    BriefingText, BriefingTexts, Delivery, DirectiveJournal, DirectiveReceipt, DirectiveTarget,
    DirectiveWriter, HeldLine, KeptChange, PersonChange, Receiving, ReportJournal, StartBriefing,
    StartHolds, TempObjectives, UnreadableBriefing, WaitCause, WakeStage as QueueWakeStage,
};
use hierarchy_domain::DIRECTIVE_MAX_CHARS;
use jiff::tz::TimeZone;
use kernel::{Actor, AgentId, ScheduleId};
use sha2::{Digest, Sha256};
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::RunId;
use terminal_domain::services::{
    OpencodeStartScreen, QuestionMarkers, shows_open_question_with, shows_typed_text,
};
use terminal_domain::value_objects::ScreenView;

use super::answer_outcomes::typed_line_of;
use super::briefing_watch::takes_briefing_updates;
use super::typed_input::is_pi_program;
use super::{
    DirectiveHold, HookSessions, PersonInput, ScheduleLabels, SleepingAgents, SystemClock,
    TypingBlock, WakeBook, WakeStage,
};
use crate::bootstrap::StorageAlerts;
use crate::server::{EventHub, ResumeGuard};

/// The CLIs whose recorded screens show their selection mark also before a
/// text that the person sent.
const PROGRAMS_WITH_MARKED_SENT_TEXT: [&str; 3] = ["claude", "codex", "gemini"];

/// The markers that the screen check of an agent with `command` reads: only
/// an agent of kind `pi` gets those of Pi (0053 OD-3).
#[must_use]
pub fn question_markers(command: &AgentCommand) -> QuestionMarkers {
    match command_program_stem(command).as_deref() {
        program if is_pi_program(program) => QuestionMarkers::Pi,
        Some(program) if PROGRAMS_WITH_MARKED_SENT_TEXT.contains(&program) => {
            QuestionMarkers::MarkedSentText
        }
        _ => QuestionMarkers::Standard,
    }
}

/// The program stem of the CLI whose start screen the office reads before it
/// types.
const OPENCODE_PROGRAM: &str = "opencode";

/// The longest text the journal keeps: the directive bound itself, so the
/// journal never holds more than a directive may carry.
const JOURNAL_MAX_CHARS: usize = DIRECTIVE_MAX_CHARS;

/// The hex digits of the hash that names what a capped text dropped.
const HASH_HEX_CHARS: usize = 16;

/// The words around the text in the detail of a person's change: the fixed
/// words, the kind label, the task id, and the schedule name and short id.
/// The longest of them (a task id of 32 characters, a schedule name of 100)
/// stays below it, which a test checks.
pub(super) const PERSON_CHANGE_FRAME_MAX_CHARS: usize = 256;

/// The detail of a withdrawal keeps the text whole, so its bound is the text
/// bound plus the frame, not `JOURNAL_MAX_CHARS` (0058/D8).
const WITHDRAWN_DETAIL_MAX_CHARS: usize = DIRECTIVE_MAX_CHARS + PERSON_CHANGE_FRAME_MAX_CHARS;

/// The detail of an edit holds the old and the new text, each up to the text
/// bound, so neither is cut (0058/D8).
const EDITED_DETAIL_MAX_CHARS: usize = 2 * DIRECTIVE_MAX_CHARS + PERSON_CHANGE_FRAME_MAX_CHARS;

const TEMP_OBJECTIVE_LABEL: &str = "temp objective";

const ANSWER_LABEL: &str = "answer";
const REFERENCES_LABEL: &str = "references";

/// How many characters of a schedule's id its short form in a detail keeps,
/// as the desktop shows it.
const SCHEDULE_ID_SHORT_CHARS: usize = 8;

/// How long a typed directive may take to show at the input line before the
/// office gives up on its Enter (0012/FR-003).
const INPUT_LINE_WAIT: Duration = Duration::from_secs(2);

/// How often the screen is read while the office waits for the text.
const INPUT_LINE_POLL: Duration = Duration::from_millis(50);

/// How often the screen is read in the first moments, when a CLI that echoes
/// its input shows the text at once. The next texts for the same agent wait
/// for each delivery, so a full poll period would add up.
const INPUT_LINE_FAST_POLL: Duration = Duration::from_millis(5);

/// How long the fast poll lasts before the plain poll takes over.
const INPUT_LINE_FAST_WINDOW: Duration = Duration::from_millis(250);

/// How long the text has shown before the Enter. `gemini` takes an Enter
/// within 40 ms after a paste for a line break and does not send the text.
const ENTER_PAUSE: Duration = Duration::from_millis(100);

const ENTER: &[u8] = b"\r";

/// The status word of a target that no longer exists: the word the agent row
/// shows for a session that is gone.
const MISSING_AGENT_STATUS_WORD: &str = "stopped";

/// Tells whether a directive or a report can wake an asleep agent, for the
/// check at sending (0059/FR-001, 0097/FR-004). The agent module answers it.
pub trait ContinueCheck: Send + Sync {
    /// # Errors
    /// The reason why the session cannot be continued, as text to show, or
    /// the failed lookup.
    fn can_wake_for_entry(
        &self,
        agent_id: AgentId,
        going_to_sleep: bool,
    ) -> Result<(), ContinueRefusal>;
}

impl ContinueCheck for ResumeAgentHandler {
    fn can_wake_for_entry(
        &self,
        agent_id: AgentId,
        going_to_sleep: bool,
    ) -> Result<(), ContinueRefusal> {
        Self::can_wake_for_entry(self, agent_id, going_to_sleep)
    }
}

/// Answers the hierarchy's target port: whether the member's session runs,
/// the name a refusal shows, and whether a directive may be typed now
/// (0012/FR-002) from the stored status, the person input, and the screen.
pub struct DirectiveTargetBridge {
    agents: Arc<dyn AgentStore>,
    runtime: Arc<dyn TerminalRuntime>,
    person_input: PersonInput,
    sleeping: SleepingAgents,
    /// A permission ask or a compaction keeps the directive in its queue
    /// (0024/FR-016).
    hooks: HookSessions,
    /// The agents that a bulk resume still checks (0063/D4).
    resume_guard: ResumeGuard,
    /// The wakes that run or wait (0059/D2).
    wake_book: Option<WakeBook>,
    /// Whether an asleep receiver can be woken for a directive; a host without
    /// it refuses every receiver that does not run, as before.
    continuation: Option<Arc<dyn ContinueCheck>>,
}

impl DirectiveTargetBridge {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        runtime: Arc<dyn TerminalRuntime>,
        person_input: PersonInput,
    ) -> Self {
        Self {
            agents,
            runtime,
            person_input,
            sleeping: SleepingAgents::default(),
            hooks: HookSessions::default(),
            resume_guard: ResumeGuard::default(),
            wake_book: None,
            continuation: None,
        }
    }

    /// Shares the guard that a bulk resume holds while it checks an agent, so
    /// the waiting entries of that agent stay kept (0063/D4).
    #[must_use]
    pub fn with_resume_guard(mut self, resume_guard: ResumeGuard) -> Self {
        self.resume_guard = resume_guard;
        self
    }

    /// Shares the state that the reports of `claude` sessions keep (0024).
    #[must_use]
    pub fn with_hook_sessions(mut self, hooks: HookSessions) -> Self {
        self.hooks = hooks;
        self
    }

    /// The agents going to sleep, which count as asleep and not running
    /// (0018/FR-005).
    #[must_use]
    pub fn with_sleeping(mut self, sleeping: SleepingAgents) -> Self {
        self.sleeping = sleeping;
        self
    }

    /// Shares the book of the wakes that run, so the entries of an agent that
    /// is being woken wait (0059/D6).
    #[must_use]
    pub fn with_wake_book(mut self, wake_book: WakeBook) -> Self {
        self.wake_book = Some(wake_book);
        self
    }

    /// Lets directives and reports reach an asleep receiver whose last session
    /// `continuation` can continue (0059/FR-001).
    #[must_use]
    pub fn with_continuation(mut self, continuation: Arc<dyn ContinueCheck>) -> Self {
        self.continuation = Some(continuation);
        self
    }

    /// A screen the office cannot read counts as busy: it cannot tell that
    /// no question shows.
    fn screen_is_clear(&self, agent_id: AgentId, markers: QuestionMarkers) -> bool {
        self.runtime
            .screen(agent_id)
            .is_some_and(|screen| !shows_open_question_with(&screen, markers))
    }

    /// True while an agent of kind `opencode` has not settled on its model: a
    /// text typed before that goes to a model the person did not choose. The
    /// start screen shows the default of the program just before the chosen
    /// model, so a named model counts only after a quiet period.
    fn still_picks_its_model(&self, agent_id: AgentId) -> bool {
        match self
            .runtime
            .screen(agent_id)
            .as_ref()
            .map(OpencodeStartScreen::read)
        {
            Some(OpencodeStartScreen::Loading) => true,
            Some(OpencodeStartScreen::NamesAModel) => self
                .runtime
                .quiet_for(agent_id)
                .is_some_and(|quiet| quiet < self.hooks.quiet_period()),
            Some(OpencodeStartScreen::Left) | None => false,
        }
    }
}

impl DirectiveTarget for DirectiveTargetBridge {
    fn is_running(&self, agent_id: AgentId) -> Result<bool, String> {
        // A store failure is the error it is: the caller must
        // not read a broken store as a stopped member.
        self.agents
            .find(agent_id)
            .map(|found| {
                found.is_some_and(|agent| {
                    agent.status.is_running() && !self.sleeping.contains(agent_id)
                })
            })
            .map_err(|error| error.to_string())
    }

    /// A receiver that runs takes the entry now; one that is asleep or going to
    /// sleep takes it after a wake, unless its last session cannot be continued.
    fn receiving(&self, agent_id: AgentId) -> Result<Receiving, String> {
        let status = self.stored_status(agent_id)?;
        let is_asleep = status == Some(AgentStatus::Asleep);
        let is_running = status.is_some_and(AgentStatus::is_running);
        // The sleep stores `asleep` before it ends the session, so a mark
        // that is still set covers that last moment too.
        let going_to_sleep = (is_running || is_asleep) && self.sleeping.contains(agent_id);
        if is_running && !going_to_sleep {
            return Ok(Receiving::Runs);
        }
        let Some(continuation) = self
            .continuation
            .as_ref()
            .filter(|_| is_asleep || going_to_sleep)
        else {
            return Ok(Receiving::NotRunning);
        };
        match continuation.can_wake_for_entry(agent_id, going_to_sleep) {
            Ok(()) => Ok(Receiving::Wakes { going_to_sleep }),
            Err(ContinueRefusal::Reason(reason)) => Ok(Receiving::CannotContinue { reason }),
            Err(ContinueRefusal::Unreadable(error)) => Err(error),
        }
    }

    fn is_asleep(&self, agent_id: AgentId) -> bool {
        if self.sleeping.contains(agent_id) {
            return true;
        }
        self.agents
            .find(agent_id)
            .ok()
            .flatten()
            .is_some_and(|agent| agent.status == AgentStatus::Asleep)
    }

    fn name_of(&self, agent_id: AgentId) -> Option<String> {
        self.agents
            .find(agent_id)
            .ok()
            .flatten()
            .map(|agent| agent.name.to_string())
    }

    /// Asked when a report is pushed, while its sender still exists; the
    /// queue keeps the answer on the entry (0020 D6).
    fn is_temp(&self, agent_id: AgentId) -> bool {
        self.agents
            .find(agent_id)
            .ok()
            .flatten()
            .is_some_and(|agent| agent.temp.is_some())
    }

    fn is_deleted(&self, agent_id: AgentId) -> bool {
        matches!(self.agents.find(agent_id), Ok(None))
    }

    fn is_archived(&self, agent_id: AgentId) -> bool {
        self.agents
            .find(agent_id)
            .ok()
            .flatten()
            .is_some_and(|agent| agent.is_archived())
    }

    fn wait_cause(&self, agent_id: AgentId, for_task: bool) -> Result<WaitCause, String> {
        self.wait_cause_of_target(agent_id, for_task)
    }

    fn keeps_entries(&self, agent_id: AgentId) -> Result<bool, String> {
        Ok(self
            .stored_status(agent_id)?
            .is_some_and(|status| self.keeps_entries_in(agent_id, status)))
    }

    fn runs(&self, agent_id: AgentId) -> Result<bool, String> {
        Ok(self.stored_status(agent_id)?.is_some_and(|status| {
            matches!(status, AgentStatus::Working | AgentStatus::WaitingForInput)
                && !self.keeps_entries_in(agent_id, status)
                && !self.sleeping.contains(agent_id)
        }))
    }

    /// A kept entry of an asleep target counts on from the time already
    /// counted: a wake or the 10 minutes decide it (0059/D6).
    fn counts_on(&self, agent_id: AgentId) -> Result<bool, String> {
        Ok(self.runs(agent_id)? || self.stored_status(agent_id)? == Some(AgentStatus::Asleep))
    }
}

impl DirectiveTargetBridge {
    /// The stored status of the agent, or `None` for a missing agent.
    fn stored_status(&self, agent_id: AgentId) -> Result<Option<AgentStatus>, String> {
        self.agents
            .find(agent_id)
            .map(|found| found.map(|agent| agent.status))
            .map_err(|error| error.to_string())
    }

    fn command_of(&self, agent_id: AgentId) -> Result<Option<AgentCommand>, String> {
        self.agents
            .find(agent_id)
            .map(|found| found.map(|agent| agent.command))
            .map_err(|error| error.to_string())
    }

    /// The target keeps its entries while it shows `interrupted` or a bulk
    /// resume still checks it (0063/D4).
    fn keeps_entries_in(&self, agent_id: AgentId, status: AgentStatus) -> bool {
        status == AgentStatus::Interrupted || self.resume_guard.contains(agent_id)
    }

    /// The stage of the wake that holds the queue: a wake of the book, or the
    /// sleep that goes on (the stored status still reads `waiting for input`
    /// during the grace period of the stop).
    fn wake_stage(&self, agent_id: AgentId) -> Option<QueueWakeStage> {
        self.wake_book
            .as_ref()
            .and_then(|book| book.stage(agent_id))
            .or_else(|| {
                self.sleeping
                    .contains(agent_id)
                    .then_some(WakeStage::GoingToSleep)
            })
            .map(queue_stage)
    }

    /// The first condition that holds the target, in the order of the spec
    /// (0058/FR-002), one check per cause. With `ignore_waiting_startup_prompt`,
    /// the office text that waits in a run that had no other typing does not
    /// hold the target, because a task joins that prompt (0052 D5, D8).
    fn wait_cause_of_target(
        &self,
        agent_id: AgentId,
        ignore_waiting_startup_prompt: bool,
    ) -> Result<WaitCause, String> {
        if let Some(stage) = self.wake_stage(agent_id) {
            return Ok(WaitCause::BeingWoken(stage));
        }
        let status = self.stored_status(agent_id)?;
        let keeps = status.is_some_and(|status| self.keeps_entries_in(agent_id, status));
        match status {
            Some(AgentStatus::Working | AgentStatus::WaitingForInput) if keeps => {
                return Ok(WaitCause::ResumeCheck);
            }
            Some(AgentStatus::WaitingForInput) => {}
            Some(AgentStatus::Working) => return Ok(WaitCause::WorkingOnTurn),
            _ => return Ok(not_running(status, keeps)),
        }
        let hold = self
            .person_input
            .directive_hold(agent_id, self.runtime.current_run(agent_id));
        match hold {
            Some(DirectiveHold::PersonTyped) => return Ok(WaitCause::PersonTyped),
            Some(DirectiveHold::UnsentPersonText) => return Ok(WaitCause::UnsentPersonText),
            Some(DirectiveHold::PendingOfficeText)
                if !(ignore_waiting_startup_prompt
                    && self.person_input.had_no_typing(agent_id)) =>
            {
                return Ok(WaitCause::PendingOfficeText);
            }
            _ => {}
        }
        // A Pi question that no person has answered holds the target as a
        // question on the screen, also after it left the screen (0053 D9).
        let command = self.command_of(agent_id)?;
        let markers = command
            .as_ref()
            .map_or(QuestionMarkers::Standard, question_markers);
        self.hooks.release_hold_of_lost_report(agent_id, || {
            self.screen_is_clear(agent_id, QuestionMarkers::Pi)
        });
        if self.hooks.question_hold_open(agent_id) || !self.screen_is_clear(agent_id, markers) {
            return Ok(WaitCause::QuestionOnScreen);
        }
        if command.as_ref().is_some_and(is_opencode) && self.still_picks_its_model(agent_id) {
            return Ok(not_running(Some(AgentStatus::Starting), keeps));
        }
        Ok(match self.hooks.typing_block(agent_id) {
            Some(TypingBlock::PermissionAsk) => WaitCause::PermissionAskOpen,
            Some(TypingBlock::Compaction) => WaitCause::CompactionRuns,
            None => WaitCause::Ready,
        })
    }
}

fn is_opencode(command: &AgentCommand) -> bool {
    command_program_stem(command).as_deref() == Some(OPENCODE_PROGRAM)
}

/// The cause for a status that takes no input and is not a turn. A session
/// that is gone drains the queue; a starting one only waits, a target that
/// keeps its entries never drains them (0063/D5), and an asleep one keeps them
/// for a wake or their 10 minutes (0059/D6).
fn not_running(status: Option<AgentStatus>, keeps_entries: bool) -> WaitCause {
    let waits = keeps_entries
        || status.is_some_and(|status| status.is_running() || status == AgentStatus::Asleep);
    WaitCause::NotRunning {
        status_word: status
            .map_or(MISSING_AGENT_STATUS_WORD, AgentStatus::as_str)
            .to_owned(),
        drains: !waits,
    }
}

/// The stage of the wake that holds the agent's queue, from the wake book or,
/// before any wake runs, from the sleep that is going on.
fn queue_stage(stage: WakeStage) -> QueueWakeStage {
    match stage {
        WakeStage::GoingToSleep => QueueWakeStage::GoingToSleep,
        WakeStage::Waking => QueueWakeStage::Waking,
        WakeStage::Checking => QueueWakeStage::Checking,
    }
}

/// Delivers one directive: the text as one paste, marked as a paste when
/// the CLI asked for that, then the Enter only once the text, or a paste
/// placeholder, shows at the input line (0012/FR-003). Text that got no
/// Enter holds the target's next directives until a person types there
/// (0012 A11). The member still receives the text as one input (SC-006).
pub struct DirectiveWriterBridge {
    runtime: Arc<dyn TerminalRuntime>,
    person_input: PersonInput,
    input_line_wait: Duration,
    enter_pause: Duration,
}

impl DirectiveWriterBridge {
    #[must_use]
    pub fn new(runtime: Arc<dyn TerminalRuntime>, person_input: PersonInput) -> Self {
        Self {
            runtime,
            person_input,
            input_line_wait: INPUT_LINE_WAIT,
            enter_pause: ENTER_PAUSE,
        }
    }

    /// Types `text` and presses Enter once it shows. `sending` is the hold of
    /// the line that the caller took, which a person can interrupt.
    fn type_text(
        &self,
        agent_id: AgentId,
        text: &str,
        sending: Option<u64>,
    ) -> Result<Delivery, String> {
        let before = self.runtime.screen(agent_id).unwrap_or_default();
        let run = self.runtime.current_run(agent_id);
        if let Some(id) = sending {
            self.person_input.begin_text(agent_id, id)?;
        }
        // Stamped before the paste, so a sign-in watch never reads the
        // directive as the CLI's own screen (0019 A5).
        self.person_input.directive_typed(agent_id);
        let typing = panic::catch_unwind(AssertUnwindSafe(|| {
            self.paste_and_enter(agent_id, text, &before, run, sending)
        }));
        // The text may stand at the line with no Enter, so the next one must
        // not join it.
        typing.unwrap_or_else(|_| {
            self.leave_text(agent_id, run);
            Ok(Delivery::Unsubmitted)
        })
    }

    fn paste_and_enter(
        &self,
        agent_id: AgentId,
        text: &str,
        before: &ScreenView,
        run: Option<RunId>,
        sending: Option<u64>,
    ) -> Result<Delivery, String> {
        self.runtime
            .paste(agent_id, text)
            .map_err(|error| error.to_string())?;
        let is_interrupted =
            || sending.is_some_and(|id| self.person_input.is_interrupted(agent_id, id));
        let may_enter = self.text_showed(agent_id, before, text, is_interrupted)
            && sending.is_none_or(|id| self.person_input.begin_enter(agent_id, id));
        if may_enter {
            self.person_input.office_line_sending(agent_id);
            self.runtime
                .write_input(agent_id, ENTER)
                .map_err(|error| error.to_string())?;
            if let Some(run) = run {
                self.person_input.office_text_submitted(agent_id, run);
            }
            return Ok(Delivery::Submitted);
        }
        // Noted before the kept input follows, so an Enter in it ends the
        // wait of this text (0110/PB-5).
        self.leave_text(agent_id, run);
        Ok(if is_interrupted() {
            Delivery::Interrupted
        } else {
            Delivery::Unsubmitted
        })
    }

    fn leave_text(&self, agent_id: AgentId, run: Option<RunId>) {
        if let Some(run) = run {
            self.person_input.office_text_left(agent_id, run);
        }
    }

    /// Reads the screen until the typed text shows and the pause before the
    /// Enter is over, a person interrupts, or the wait ends. True when the
    /// text still shows at the last look.
    fn text_showed(
        &self,
        agent_id: AgentId,
        before: &ScreenView,
        text: &str,
        is_interrupted: impl Fn() -> bool,
    ) -> bool {
        let started = Instant::now();
        let mut first_shown = None;
        loop {
            let shows = self
                .runtime
                .screen(agent_id)
                .is_some_and(|after| shows_typed_text(before, &after, text));
            let now = Instant::now();
            if shows && now.duration_since(*first_shown.get_or_insert(now)) >= self.enter_pause {
                return true;
            }
            let pause = first_shown.map_or(Duration::ZERO, |_| self.enter_pause);
            if is_interrupted() || now >= started + self.input_line_wait + pause {
                return false;
            }
            let poll = if started.elapsed() < INPUT_LINE_FAST_WINDOW {
                INPUT_LINE_FAST_POLL
            } else {
                INPUT_LINE_POLL
            };
            thread::sleep(poll);
        }
    }
}

impl DirectiveWriter for DirectiveWriterBridge {
    fn hold_line(&self, target: AgentId, is_for_task: bool) -> Option<Box<dyn HeldLine>> {
        let line = self
            .person_input
            .hold_line(&self.runtime, target, is_for_task)?;
        Some(Box::new(line))
    }

    fn deliver_answer(&self, answer: &WaitingDirective) -> Result<Delivery, String> {
        let now_millis = jiff::Timestamp::now().as_millisecond();
        let line = typed_line_of(answer, now_millis, &TimeZone::system());
        self.deliver(answer.target, &line)
    }

    fn deliver(&self, agent_id: AgentId, text: &str) -> Result<Delivery, String> {
        let sending = self.person_input.sending_of(agent_id);
        let delivery = self.type_text(agent_id, text, sending);
        if let Some(id) = sending {
            // Now, and not when the caller has recorded the delivery.
            self.person_input.release(&self.runtime, agent_id, id);
        }
        delivery
    }
}

/// Held while a task text is stored and its `agent.task` event is published,
/// so that clients see the events in the order the texts were stored (0011).
///
/// Lock order: `write_order` (the directive handler) or `StatusOrder` (the
/// agent gateway) comes first. Nothing that takes either of those runs while
/// this one is held. A new task session started under it withdraws the
/// agent's waiting answer, which takes the directive handler's locks after
/// this one; no holder of those takes this lock (0055/D10).
pub type TaskOrder = Arc<Mutex<()>>;

/// Keeps the text of a received directive as the target's task text (0011,
/// FR-002) and publishes `agent.task` to every client. The time is the
/// server clock at receipt. A failed store write is the bridge's to report:
/// the directive is already in the terminal, so it still answers Ok.
pub struct DirectiveReceiptBridge {
    agents: Arc<dyn AgentStore>,
    events: EventHub,
    alerts: StorageAlerts,
    task_order: TaskOrder,
}

impl DirectiveReceiptBridge {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        events: EventHub,
        alerts: StorageAlerts,
        task_order: TaskOrder,
    ) -> Self {
        Self {
            agents,
            events,
            alerts,
            task_order,
        }
    }
}

impl DirectiveReceipt for DirectiveReceiptBridge {
    fn received(&self, target: AgentId, text: &str) {
        // The send handler already refused blank and over-long texts, so a
        // text that gives no task here has nothing to keep.
        let Ok(Some(task)) = TaskText::from_input(text, SystemClock.now(), TaskSource::Directive)
        else {
            return;
        };
        let _in_order = self
            .task_order
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match self.agents.update_task(target, Some(&task)) {
            Ok(()) => self.events.publish(&agent_task_event(target, Some(&task))),
            Err(error) => self
                .alerts
                .report_disk_failure(&format!("the task text failed: {error}")),
        }
    }
}

/// Stores the objective that the person edited in a waiting entry and
/// publishes `agent.changed`, so an open temps view shows the new objective
/// (0058/D8). A failed store write is the bridge's to report: the entry holds
/// the new text already, so the edit still answers Ok.
pub struct TempObjectiveBridge {
    agents: Arc<dyn AgentStore>,
    events: EventHub,
    alerts: StorageAlerts,
}

impl TempObjectiveBridge {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>, events: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            agents,
            events,
            alerts,
        }
    }

    fn store(&self, temp: AgentId, text: &str) -> Result<(), String> {
        let objective = Objective::new(text).map_err(|error| error.to_string())?;
        self.agents
            .update_temp_objective(temp, &objective)
            .map_err(|error| error.to_string())?;
        let stored = self
            .agents
            .find(temp)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "the temp is gone".to_owned())?;
        self.events.publish(&agent_changed_event(&stored));
        Ok(())
    }
}

impl TempObjectives for TempObjectiveBridge {
    fn replace(&self, temp: AgentId, text: &str) {
        if let Err(error) = self.store(temp, text) {
            self.alerts
                .report_disk_failure(&format!("the temp objective failed: {error}"));
        }
    }
}

/// Writes the directive attempts into the action record under the sender's
/// actor (a refusal in the sender's record and the target's, an accepted
/// directive in the target's), and owns a failed record write (the port's
/// contract). A refusal keeps the text as it was sent, escaped and capped,
/// so a hostile text can carry no control character into the record and
/// cannot flood it.
#[derive(Clone)]
pub struct DirectiveJournalBridge {
    journal: ActionJournal,
    alerts: StorageAlerts,
    /// The names of schedules, for the entries that name a schedule as actor.
    schedule_labels: Option<ScheduleLabels>,
}

impl DirectiveJournalBridge {
    #[must_use]
    pub fn new(journal: ActionJournal, alerts: StorageAlerts) -> Self {
        Self {
            journal,
            alerts,
            schedule_labels: None,
        }
    }

    /// Names the schedule in the entries that have it as actor (0025 D7).
    #[must_use]
    pub fn with_schedule_labels(mut self, labels: ScheduleLabels) -> Self {
        self.schedule_labels = Some(labels);
        self
    }

    /// Records a request the agent-call gateway refused: the caller is the
    /// actor and the named agent, because no other agent is involved
    /// (FR-009). The reason may carry client text, so it goes through the
    /// same escape and cap as a refused attempt.
    pub fn refused(&self, caller: AgentId, reason: &str) {
        self.record_entry(
            caller,
            caller,
            AgentAction::Refused,
            Some(&refused_attempt(reason, None)),
        );
    }

    /// Records a report the gateway refused before the use case saw it: in
    /// the caller's record and, when the report had a parent, in the
    /// parent's (0015/FR-009).
    pub fn refused_report(&self, caller: AgentId, parent: Option<AgentId>, reason: &str) {
        self.refused(caller, reason);
        if let Some(parent) = parent.filter(|parent| *parent != caller) {
            self.record_entry(
                caller,
                parent,
                AgentAction::Refused,
                Some(&refused_attempt(reason, None)),
            );
        }
    }

    fn record_entry(
        &self,
        actor: AgentId,
        target: AgentId,
        action: AgentAction,
        failure: Option<&str>,
    ) {
        self.record_detailed_entry(actor, target, action, failure, None);
    }

    /// The `directive` entry that the settle of a submitted run writes, for a
    /// restored scheduled entry whose run no longer exists (0063/D10).
    fn record_typed_by_schedule(&self, entry: &WaitingDirective) {
        let Sender::Schedule(schedule) = entry.sender else {
            return;
        };
        let label = self
            .schedule_labels
            .as_ref()
            .and_then(|labels| labels.get(schedule));
        self.record_as(
            Actor::Schedule(schedule),
            label,
            entry.target,
            AgentAction::Directive,
            None,
            None,
        );
    }

    fn record_detailed_entry(
        &self,
        actor: AgentId,
        target: AgentId,
        action: AgentAction,
        failure: Option<&str>,
        detail: Option<&str>,
    ) {
        self.record_as(Actor::Agent(actor), None, target, action, failure, detail);
    }

    pub(super) fn record_as(
        &self,
        actor: Actor,
        label: Option<Arc<str>>,
        target: AgentId,
        action: AgentAction,
        failure: Option<&str>,
        detail: Option<&str>,
    ) {
        // The use cases share one journal and one request runs on one
        // thread, so the scope guard, not a parameter, names the actor.
        let _actor = match label {
            Some(label) => ActorScope::enter_labeled(actor, label),
            None => ActorScope::enter(actor),
        };
        if let Err(error) = self
            .journal
            .record_detailed(target, action, failure, detail)
        {
            self.alerts
                .report_disk_failure(&format!("the action record failed: {error}"));
        }
    }
}

impl DirectiveJournal for DirectiveJournalBridge {
    fn record(&self, sender: AgentId, target: AgentId, text: &str, failure: Option<&str>) {
        let journaled = failure.map(|reason| refused_attempt(reason, Some(text)));
        self.record_entry(sender, target, AgentAction::Directive, journaled.as_deref());
        if journaled.is_some() && sender != target {
            // The owner decided that a refusal shows in the sender's record
            // too: the sender asked for it, and its details must
            // show what the office refused. An accepted directive stays
            // on the target's record only.
            self.record_entry(sender, sender, AgentAction::Directive, journaled.as_deref());
        }
    }

    fn record_objective(&self, creator: Actor, temp: AgentId) {
        self.record_as(creator, None, temp, AgentAction::Directive, None, None);
    }

    fn record_by_person(&self, entry: &WaitingDirective, change: PersonChange) {
        let (action, detail) = match change {
            PersonChange::Withdrawn => (AgentAction::EntryWithdrawn, withdrawn_detail(entry)),
            PersonChange::Edited { old, new } => {
                (AgentAction::EntryEdited, edited_detail(entry, &old, &new))
            }
        };
        for target in entry_record_targets(entry) {
            self.record_as(Actor::User, None, target, action, None, Some(&detail));
        }
    }

    fn record_kept(&self, entry: &WaitingDirective, change: KeptChange) {
        let Some(failure) = kept_failure(entry, &change) else {
            return self.record_typed_by_schedule(entry);
        };
        if let Sender::Schedule(schedule) = entry.sender {
            self.record_scheduled(schedule, entry.target, &entry.text, &failure);
            return;
        }
        let action = match &entry.origin {
            Origin::Report { .. } | Origin::EndNotice { .. } => AgentAction::Report,
            Origin::SessionRename(_) => AgentAction::SessionRename,
            _ => AgentAction::Directive,
        };
        let text = entry.origin.report_text().unwrap_or(&entry.text);
        let journaled = refused_attempt(&failure, Some(text));
        for target in entry_record_targets(entry) {
            self.record_as(Actor::Office, None, target, action, Some(&journaled), None);
        }
    }

    fn record_scheduled(&self, schedule: ScheduleId, target: AgentId, text: &str, failure: &str) {
        let journaled = refused_attempt(failure, Some(text));
        let label = self
            .schedule_labels
            .as_ref()
            .and_then(|labels| labels.get(schedule));
        self.record_as(
            Actor::Schedule(schedule),
            label,
            target,
            AgentAction::Directive,
            Some(&journaled),
            None,
        );
    }
}

/// The failure text of an office change of a kept entry, with the task of a
/// task directive in front (contracts section 3); `None` for a typed entry.
fn kept_failure(entry: &WaitingDirective, change: &KeptChange) -> Option<String> {
    let failure = change.failure_text()?;
    Some(match entry.origin.task() {
        Some(task) => format!("task {}: {failure}", task.task_id),
        None => failure,
    })
}

/// Whose action record shows a person's change to `entry` (contracts section
/// 5): the sender first, then the target. A report to a parent and a directive
/// show in both; an end notice, a temp objective of the person or the office,
/// and an entry of a schedule show in the target's record only.
pub(super) fn entry_record_targets(entry: &WaitingDirective) -> Vec<AgentId> {
    recording_sender(entry)
        .filter(|sender| *sender != entry.target)
        .into_iter()
        .chain([entry.target])
        .collect()
}

/// The agent whose record shows the entry besides the target, if any.
fn recording_sender(entry: &WaitingDirective) -> Option<AgentId> {
    match (&entry.origin, entry.sender) {
        (Origin::Objective { by }, _) => match by {
            Actor::Agent(creator) => Some(*creator),
            Actor::User | Actor::Office | Actor::Schedule(_) => None,
        },
        (
            Origin::Directive
            | Origin::TaskDirective(_)
            | Origin::Report { .. }
            | Origin::SessionRename(_),
            Sender::Agent(sender),
        ) => Some(sender),
        (
            Origin::Directive
            | Origin::TaskDirective(_)
            | Origin::Report { .. }
            | Origin::EndNotice { .. }
            | Origin::Scheduled { .. }
            | Origin::Answer(_)
            | Origin::References
            | Origin::MemoryReview
            | Origin::OfficeNotice { .. }
            | Origin::StartupReport { .. }
            | Origin::BriefingUpdate
            | Origin::SessionRename(_),
            _,
        ) => None,
    }
}

/// The detail of a withdrawal by the person (contracts section 5): the kind
/// of the entry and its text, with the task of a task directive in front and
/// the schedule of a scheduled entry after the kind.
pub(super) fn withdrawn_detail(entry: &WaitingDirective) -> String {
    let text = entry.origin.report_words().unwrap_or(&entry.text);
    withdrawn_detail_of(
        &entry_kind_label(&entry.origin),
        entry.origin.task().map(|task| task.task_id.as_str()),
        schedule_of(entry),
        text,
    )
}

/// The detail of an edit by the person (contracts section 5): as the detail
/// of a withdrawal, with the old and the new text. Only an entry that is not
/// a report or an end notice is edited, so its own text is the text.
pub(super) fn edited_detail(entry: &WaitingDirective, old: &str, new: &str) -> String {
    let (task, schedule) = detail_frame(
        entry.origin.task().map(|task| task.task_id.as_str()),
        schedule_of(entry),
    );
    let kind_label = entry_kind_label(&entry.origin);
    let detail =
        format!("{task}edited by the person: {kind_label}{schedule} from \"{old}\" to \"{new}\"");
    capped_at(&escape_control_characters(&detail), EDITED_DETAIL_MAX_CHARS)
}

/// The schedule that a scheduled entry belongs to, with its name.
fn schedule_of(entry: &WaitingDirective) -> Option<(&str, ScheduleId)> {
    match (&entry.origin, entry.sender) {
        (Origin::Scheduled { .. }, Sender::Schedule(schedule)) => {
            Some((entry.sender_name.as_str(), schedule))
        }
        _ => None,
    }
}

/// The words of a detail that depend on the task and the schedule of the
/// entry: `task <id>: ` in front, ` of schedule <name> (<short id>)` after the
/// kind label.
fn detail_frame(task_id: Option<&str>, schedule: Option<(&str, ScheduleId)>) -> (String, String) {
    let task = task_id.map_or_else(String::new, |task_id| format!("task {task_id}: "));
    let schedule = schedule.map_or_else(String::new, |(name, schedule)| {
        let short_id: String = schedule
            .as_uuid_text()
            .chars()
            .take(SCHEDULE_ID_SHORT_CHARS)
            .collect();
        format!(" of schedule {name} ({short_id})")
    });
    (task, schedule)
}

/// The one writer of the withdrawal detail, which the schedule bridge also
/// uses for the run result entry (0058/D11).
pub(super) fn withdrawn_detail_of(
    kind_label: &str,
    task_id: Option<&str>,
    schedule: Option<(&str, ScheduleId)>,
    text: &str,
) -> String {
    let (task, schedule) = detail_frame(task_id, schedule);
    let detail = format!("{task}withdrawn by the person: {kind_label}{schedule} \"{text}\"");
    capped_at(
        &escape_control_characters(&detail),
        WITHDRAWN_DETAIL_MAX_CHARS,
    )
}

/// The kind label of an entry in a person's record entry (contracts sections
/// 5 and 6). The match names every origin, so a kind that a later change adds
/// must name its label.
pub(super) fn entry_kind_label(origin: &Origin) -> String {
    match origin {
        Origin::Directive => "directive".to_owned(),
        Origin::TaskDirective(_) => "task directive".to_owned(),
        Origin::Report { kind, .. } => format!("report ({kind})"),
        Origin::Objective { .. } => TEMP_OBJECTIVE_LABEL.to_owned(),
        Origin::EndNotice { .. } => "end notice".to_owned(),
        Origin::OfficeNotice { .. } => "office notice".to_owned(),
        Origin::StartupReport { .. } => "startup report".to_owned(),
        Origin::Scheduled { objective, .. } => scheduled_kind_label(*objective).to_owned(),
        Origin::Answer(_) => ANSWER_LABEL.to_owned(),
        Origin::References => REFERENCES_LABEL.to_owned(),
        Origin::MemoryReview => "memory review".to_owned(),
        Origin::BriefingUpdate => "briefing update".to_owned(),
        Origin::SessionRename(_) => "name command".to_owned(),
    }
}

/// Keeps and records briefing updates (0068/D8).
pub struct BriefingTextsBridge {
    briefing: BriefingService,
    agents: Arc<dyn AgentStore>,
    clock: Arc<dyn Clock>,
    recorder: ActionJournal,
    alerts: StorageAlerts,
    gifts: BriefingGifts,
}

impl BriefingTextsBridge {
    #[must_use]
    pub fn new(
        briefing: BriefingService,
        agents: Arc<dyn AgentStore>,
        clock: Arc<dyn Clock>,
        recorder: ActionJournal,
        alerts: StorageAlerts,
        gifts: BriefingGifts,
    ) -> Self {
        Self {
            briefing,
            agents,
            clock,
            recorder,
            alerts,
            gifts,
        }
    }
}

impl BriefingTextsBridge {
    /// The row after a text was typed. A change note keeps the way and the
    /// time of the last whole text (0068/FR-005).
    fn typed_row(
        &self,
        agent_id: AgentId,
        briefing: BriefingText,
        start: Option<&StartBriefing>,
    ) -> GivenBriefing {
        let before = if briefing.is_note {
            self.briefing.given(agent_id).ok().flatten()
        } else {
            None
        };
        let current = Briefing {
            text: briefing.text,
            compared_text: briefing.compared_text,
            cut_parts: briefing
                .cut_parts
                .iter()
                .filter_map(|word| CutPart::parse(word))
                .collect(),
            parts: briefing
                .parts
                .into_iter()
                .filter_map(|(word, text)| {
                    PartName::parse(&word).map(|name| BriefingPart { name, text })
                })
                .collect(),
        };
        if let (Some(before), Some(typed)) = (before, briefing.typed) {
            let note = ChangeNote {
                text: typed,
                noted_at: self.clock.now(),
            };
            return before.noted(current, note);
        }
        let (source, reason) = match start {
            Some(start) => (BriefingSource::SessionStart, start.reason.clone()),
            None => (BriefingSource::BriefingUpdate, None),
        };
        GivenBriefing {
            agent_id,
            text: current.text,
            compared_text: Some(current.compared_text),
            given_at: self.clock.now(),
            way: BriefingWay::Typed,
            source,
            reason,
            cut_parts: current.cut_parts,
            parts: current.parts,
            note: None,
            has_typed_text: true,
        }
    }
}

fn session_holds(holds: StartHolds) -> SessionHolds {
    match holds {
        StartHolds::Nothing => SessionHolds::Nothing,
        StartHolds::Given => SessionHolds::Given,
        StartHolds::Other => SessionHolds::Other,
    }
}

fn briefing_text(briefing: Briefing, holding: Holding<'_>) -> BriefingText {
    let (typed, is_note) = match telling(&briefing, holding) {
        Telling::Whole(whole) => (Some(whole), false),
        Telling::Note(note) => (Some(note), true),
        Telling::Nothing => (None, false),
    };
    BriefingText {
        cut_parts: briefing
            .cut_parts
            .iter()
            .map(|part| part.as_str().to_owned())
            .collect(),
        parts: briefing
            .parts
            .iter()
            .map(|part| (part.name.as_str().to_owned(), part.text.clone()))
            .collect(),
        text: briefing.text,
        compared_text: briefing.compared_text,
        typed,
        is_note,
    }
}

impl BriefingTexts for BriefingTextsBridge {
    fn takes_updates(&self, agent_id: AgentId) -> bool {
        match self.agents.find(agent_id) {
            Ok(agent) => agent.as_ref().is_some_and(takes_briefing_updates),
            Err(error) => {
                self.alerts
                    .report_disk_failure(&format!("the agent store failed: {error}"));
                false
            }
        }
    }

    fn current(&self, agent_id: AgentId, holds: StartHolds) -> Option<BriefingText> {
        let holds = session_holds(holds);
        match self.briefing.current(agent_id) {
            Ok(briefing) => {
                // A store that cannot be read is reported by `is_given`.
                let given = self.briefing.given(agent_id).ok().flatten();
                Some(briefing_text(briefing, holds.holding(given.as_ref())))
            }
            Err(error) => {
                self.report_storage(&error);
                None
            }
        }
    }

    fn is_given(
        &self,
        agent_id: AgentId,
        briefing: &BriefingText,
    ) -> Result<bool, UnreadableBriefing> {
        match self.briefing.given(agent_id) {
            Ok(given) => Ok(given.is_some_and(|given| {
                given.needs_no_update_to(&briefing.text, &briefing.compared_text)
            })),
            Err(error) => {
                self.report_storage(&error);
                Err(UnreadableBriefing)
            }
        }
    }

    /// The paste of a typed start is that start's briefing, with the reason
    /// of its way; any other paste is a briefing update.
    fn record_given(
        &self,
        agent_id: AgentId,
        briefing: BriefingText,
        start: Option<&StartBriefing>,
    ) {
        // A run that took a paste took its start instructions too.
        self.gifts.settle(agent_id);
        let given = self.typed_row(agent_id, briefing, start);
        if let Err(error) = self.briefing.record_given(&given) {
            self.report_storage(&error);
        }
        let _office = ActorScope::enter(Actor::Office);
        let recorded = if start.is_some() {
            // The same detail as a start that passed its briefing.
            let way = BriefingWay::Typed.as_str();
            let detail = start
                .and_then(|start| start.reason.as_ref())
                .as_ref()
                .map_or_else(|| way.to_owned(), |reason| format!("{way}: {reason}"));
            self.recorder
                .record_detailed(agent_id, AgentAction::BriefingGiven, None, Some(&detail))
        } else {
            self.recorder
                .record(agent_id, AgentAction::BriefingUpdateGiven, None)
        };
        if let Err(error) = recorded {
            self.alerts
                .report_disk_failure(&format!("the action record failed: {error}"));
        }
    }

    fn record_failure(&self, agent_id: AgentId, reason: String) {
        self.briefing.record_failure(agent_id, reason);
    }
}

impl BriefingTextsBridge {
    /// A store that cannot be read or written is the disk's failure; an
    /// unknown agent is not, and the update simply leaves.
    fn report_storage(&self, error: &ApplicationError) {
        if matches!(error, ApplicationError::Storage { .. }) {
            self.alerts
                .report_disk_failure(&format!("the briefing store failed: {error}"));
        }
    }
}

/// The kind label of the entry of a schedule run: its directive, or the
/// objective of the temp that the run created.
pub(super) const fn scheduled_kind_label(objective: bool) -> &'static str {
    if objective {
        TEMP_OBJECTIVE_LABEL
    } else {
        "scheduled directive"
    }
}

/// Reports go into the same record as directives (0015/FR-009): an accepted
/// one under its receiver with its kind and visible text as the detail, a
/// refused one, with the text as sent, under the sender and the parent.
impl ReportJournal for DirectiveJournalBridge {
    fn accepted(&self, sender: AgentId, receiver: AgentId, record_text: &str) {
        let detail = capped_at_journal_bound(&escape_control_characters(record_text));
        self.record_detailed_entry(sender, receiver, AgentAction::Report, None, Some(&detail));
    }

    fn refused(&self, sender: AgentId, parent: Option<AgentId>, text: &str, reason: &str) {
        let journaled = refused_attempt(reason, Some(text));
        self.record_entry(sender, sender, AgentAction::Report, Some(&journaled));
        if let Some(parent) = parent.filter(|parent| *parent != sender) {
            self.record_entry(sender, parent, AgentAction::Report, Some(&journaled));
        }
    }
}

/// The journal form of a refused attempt (FR-011): the reason, then the text
/// as it was sent (an empty text stays an empty text after the colon, so a
/// refusal of an empty directive shows that the text was empty; a refusal of
/// the gateway itself carries no directive text and is called without one),
/// so the audit shows what was attempted. Both the reason and the text may
/// carry client words, so both are escaped, and the whole failure text is
/// capped as one, so a long reason cannot push the representation past the
/// bound either. Past the cap the text keeps its first characters, one
/// ellipsis, and the hash of the whole.
fn refused_attempt(reason: &str, text: Option<&str>) -> String {
    let escaped = match text {
        None => escape_control_characters(reason),
        Some(text) => format!("{reason}: {}", escape_control_characters(text)),
    };
    capped_at_journal_bound(&escaped)
}

/// The record keeps at most `JOURNAL_MAX_CHARS` of one failure text: past
/// the bound it keeps the first characters, one ellipsis, and the hash of
/// the whole.
fn capped_at_journal_bound(escaped: &str) -> String {
    capped_at(escaped, JOURNAL_MAX_CHARS)
}

/// The text itself when it has at most `max_chars` characters; otherwise its
/// first characters, one ellipsis, and the hash, in `max_chars` in all.
pub(super) fn capped_at(escaped: &str, max_chars: usize) -> String {
    if escaped.chars().count() <= max_chars {
        return escaped.to_owned();
    }
    let prefix_chars = max_chars - 1 - HASH_HEX_CHARS;
    let mut capped: String = escaped.chars().take(prefix_chars).collect();
    capped.push('…');
    capped.push_str(&text_hash(escaped));
    capped
}

/// The most characters of a reason in a detail or an event; a reason may
/// carry an outside error message, and the cut of a long one must never reach
/// the text after it (0055/D10).
pub(super) const REASON_MAX_CHARS: usize = 256;

/// A reason as the records and events of answers and references carry it.
pub(super) fn bounded_reason(reason: &str) -> String {
    capped_at(&escape_control_characters(reason), REASON_MAX_CHARS)
}

/// Control characters cannot travel the record as themselves, so each
/// becomes its `\u00xx` escape; `escape_debug` would also quote and shorten,
/// which the record must not show.
pub(super) fn escape_control_characters(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if character.is_control() {
            let _ = write!(escaped, "\\u{:04x}", character as u32);
        } else {
            escaped.push(character);
        }
    }
    escaped
}

/// The first hex digits of SHA-256 over the whole text: short, but no two
/// everyday texts share it.
fn text_hash(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(HASH_HEX_CHARS);
    for byte in digest.iter().take(HASH_HEX_CHARS / 2) {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[cfg(test)]
#[path = "directive_bridges.tests.rs"]
mod tests;

#[cfg(test)]
#[path = "directive_keys_wait.tests.rs"]
mod keys_wait_tests;

#[cfg(test)]
#[path = "directive_bridges_wake.tests.rs"]
mod wake_tests;
