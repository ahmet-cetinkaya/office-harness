// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use agent_domain::enums::StatusEvent;
use kernel::AgentId;
use terminal_application::common::models::RunId;
use terminal_domain::events::{ProgramState, TerminalEvent};

use super::wait_tracker::WaitTracker;
use crate::server::{HookEventKind, HookReport};

/// The frame detail of a change to `waiting for input` that ends a turn
/// (0024/FR-012), and of one that ends with an error.
pub const DETAIL_TURN_STOPPED: &str = "turn_stopped";
pub const DETAIL_TURN_FAILED: &str = "turn_failed";
/// The frame detail of a change to `waiting for input` that asks for
/// permission (0024/FR-013).
pub const DETAIL_PERMISSION_ASKED: &str = "permission_asked";

/// Called after a session's hook state changes, with the new state, or
/// `None` when the session ended. It runs outside the record's lock.
type ChangeListener = Arc<dyn Fn(AgentId, Option<HookState>) + Send + Sync>;

/// Called when a person submits a line to an exact session that has no open
/// turn and counts helper asks, with the run and the instant of the submit.
type SubmitListener = Arc<dyn Fn(AgentId, RunId, Instant) + Send + Sync>;

/// How long after a submit a report must arrive for the session to stay
/// exact (0057 D10).
pub const SUBMIT_GRACE: Duration = Duration::from_secs(1);

/// The reason of a session that a submit started work in without a report
/// (0057 D10).
pub const WORK_WITHOUT_REPORT_REASON: &str = "work without a report";

/// Where the status of one session comes from (0024 Terms).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusSource {
    /// No report yet, or no office settings file: the quiet period decides.
    Estimated,
    /// The reports of the CLI decide.
    Exact,
    /// A turn seems stalled: the quiet period decides until the next report.
    Late,
}

/// What a session's reports say that keeps the office from typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypingBlock {
    PermissionAsk,
    Compaction,
}

/// What the office knows of one session from its reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookState {
    pub source: StatusSource,
    /// Why the session is `estimated`, for the agent's details.
    pub reason: Option<String>,
    pub turn_open: bool,
    pub ask_open: bool,
    pub compacting: bool,
    /// Why the office cannot continue the session, or did not continue it as
    /// expected (0053 D12). A note is not a status reason: it says nothing of
    /// how exact the status is.
    pub note: Option<String>,
}

impl HookState {
    /// An exact session with no turn, ask, or compaction open, whose next
    /// submit starts a turn that a report must confirm (0057 D10).
    fn waits_for_a_turn(&self) -> bool {
        self.source == StatusSource::Exact && !self.turn_open && !self.ask_open && !self.compacting
    }

    fn estimated(reason: Option<String>, note: Option<String>) -> Self {
        Self {
            source: StatusSource::Estimated,
            reason,
            note,
            turn_open: false,
            ask_open: false,
            compacting: false,
        }
    }

    /// The agent works while a turn is open or a compaction runs, unless it
    /// waits for the answer to a permission ask (0024/FR-011).
    fn works(&self) -> bool {
        (self.turn_open || self.compacting) && !self.ask_open
    }
}

/// Whether a terminal event reaches the status machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalVerdict {
    Pass,
    Drop,
}

/// What a report asks of the status machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportOutcome {
    pub status_event: StatusEvent,
    pub detail: Option<&'static str>,
    /// The report opened a permission ask.
    pub ask_opened: bool,
    /// The turn stopped or failed, and an open ask ended with it.
    pub ask_ended_with_turn: bool,
}

/// What the question on the screen did to the ask of a session whose status
/// is not exact (0093).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenAskChange {
    Opened,
    Ended,
}

/// Where the reports of one run come from (0053 D7). A report of the other
/// channel changes nothing, so a status report that a tool prints into the
/// terminal of a `claude` or a general session is never read as a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusChannel {
    /// The run reports nothing: its status is estimated.
    None,
    /// The hooks of the CLI post the reports (0024, 0057).
    Hooks { helper_asks: HelperAsks },
    /// The CLI writes the reports into its terminal output (0053 D7).
    ProgramStatus,
}

/// Whether the permission ask of a helper sub-agent of the CLI counts as the
/// agent's own ask (0057 D9). Every other report of a helper is ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperAsks {
    Ignored,
    Counted,
}

/// What a session starts with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStart {
    pub channel: StatusChannel,
    /// Why the session is estimated until its first report.
    pub reason: Option<String>,
    pub note: Option<String>,
}

/// Whether a Pi question may be open in a program status run (0053 D9). The
/// office types nothing into the run while it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionHold {
    Closed,
    /// Opened at `opened_at` by `cause`.
    Open {
        opened_at: Instant,
        cause: HoldCause,
    },
}

/// What opened a question hold (0053 D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoldCause {
    /// A `blocked` report: only a person closes the hold.
    BlockedReport,
    /// A report that may have been lost to a lag or to the rate limit: a
    /// screen that shows no Pi question also closes the hold.
    LostReport,
}

impl QuestionHold {
    fn is_open(self) -> bool {
        matches!(self, Self::Open { .. })
    }

    /// The hold after a `blocked` report read at `at`: it opens, and a new one
    /// moves `opened_at`.
    fn after_blocked_report(at: Instant) -> Self {
        Self::Open {
            opened_at: at,
            cause: HoldCause::BlockedReport,
        }
    }

    /// The hold after a report that may have been lost at `at`. A hold that
    /// a `blocked` report opened keeps that cause.
    fn after_lost_report(self, at: Instant) -> Self {
        let cause = match self {
            Self::Open {
                cause: HoldCause::BlockedReport,
                ..
            } => HoldCause::BlockedReport,
            _ => HoldCause::LostReport,
        };
        Self::Open {
            opened_at: at,
            cause,
        }
    }

    fn opened_by_lost_report(self) -> bool {
        matches!(
            self,
            Self::Open {
                cause: HoldCause::LostReport,
                ..
            }
        )
    }

    /// The hold after any other report read at `at`. It closes only when a person
    /// input came after `opened_at` and before the report. The instants decide,
    /// never the order in which the host applies the events: a false `idle`
    /// that was read before a key and applied after it closes nothing.
    fn after_report_that_is_not_blocked(
        self,
        at: Instant,
        last_person_input: Option<Instant>,
    ) -> Self {
        match (self, last_person_input) {
            (Self::Open { opened_at, .. }, Some(input)) if input > opened_at && at > input => {
                Self::Closed
            }
            _ => self,
        }
    }
}

struct SessionRecord {
    run: Option<RunId>,
    channel: StatusChannel,
    state: HookState,
    /// The question hold of a program status run (0053 D9).
    hold: QuestionHold,
    /// When a person last typed or pasted into the run's terminal.
    last_person_input: Option<Instant>,
    /// How many program status events of the run were applied, so that the
    /// startup prompt can tell whether it has seen more than the status
    /// machine has taken in.
    program_events_applied: u64,
    /// The receiver of the terminal events lagged, so the count is unknown.
    program_events_lost: bool,
    /// The office session whose hooks post the run's reports. A report that
    /// names another session is from an earlier run and changes nothing.
    hook_session: Option<String>,
    /// When the last accepted report of the run was applied.
    last_report_at: Option<Instant>,
    /// The open ask was opened by a helper sub-agent, so a tool or compaction
    /// report of the main conversation does not close it.
    ask_opened_by_helper: bool,
    /// The number of the open question of a permission ask (0094 Terms). The
    /// first key ends the shown ask, but only a report ends its question.
    asked_question: Option<u64>,
    /// How many permission asks the run reported.
    asks: u64,
    /// A question stands on the screen of the run (0093 Terms). It is kept for
    /// an exact session too, whose screen counts once it is exact no more.
    question_stands: bool,
}

/// The hook state of each running session (0024 D6). Clones share one
/// record. A session of a CLI without hooks has a record that stays
/// `estimated`, so the rules of 0022 apply to it unchanged.
#[derive(Clone)]
pub struct HookSessions {
    sessions: Arc<Mutex<HashMap<AgentId, SessionRecord>>>,
    waits: WaitTracker,
    listener: Arc<OnceLock<ChangeListener>>,
    submit_listener: Arc<OnceLock<SubmitListener>>,
    /// Whether a program status run that is quiet for a whole quiet period
    /// before its first report gives up its channel (0053 D8). On for
    /// Windows, where the terminal layer may not pass the reports.
    silent_channel_gives_up: Arc<AtomicBool>,
}

impl Default for HookSessions {
    fn default() -> Self {
        Self::new(WaitTracker::default())
    }
}

/// The reason that a program status run shows when no report arrived in
/// time (0053 D7, R6).
pub const NO_REPORT_REASON: &str = "no status report from pi arrived, so the status is estimated (on Windows the terminal layer may not pass them)";

impl HookSessions {
    /// Tells `waits` which sessions are exact, so that every change of an
    /// exact session reads as prompted (0024/FR-011).
    #[must_use]
    pub fn new(waits: WaitTracker) -> Self {
        Self {
            sessions: Arc::default(),
            waits,
            listener: Arc::default(),
            submit_listener: Arc::default(),
            silent_channel_gives_up: Arc::new(AtomicBool::new(cfg!(windows))),
        }
    }

    /// Turns the rule of 0053 D8 on or off. Tests turn it on for every OS.
    pub fn set_silent_channel_gives_up(&self, on: bool) {
        self.silent_channel_gives_up.store(on, Ordering::Relaxed);
    }

    /// Calls `listener` after each change of a session's state, so that the
    /// clients hear of it (0024 D9). The first listener stays.
    pub fn on_change(&self, listener: impl Fn(AgentId, Option<HookState>) + Send + Sync + 'static) {
        let _ = self.listener.set(Arc::new(listener));
    }

    /// Calls `listener` for each submit that may start work with no report
    /// (0057 D10). The first listener stays.
    pub fn on_submit(&self, listener: impl Fn(AgentId, RunId, Instant) + Send + Sync + 'static) {
        let _ = self.submit_listener.set(Arc::new(listener));
    }

    fn notify(&self, agent_id: AgentId, state: Option<HookState>) {
        if let Some(listener) = self.listener.get() {
            listener(agent_id, state);
        }
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<AgentId, SessionRecord>> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A session starts in `run`. It is `estimated` until its first report;
    /// `reason` says why it may stay so.
    pub fn session_started(&self, agent_id: AgentId, run: Option<RunId>, reason: Option<String>) {
        self.session_started_on(
            agent_id,
            run,
            SessionStart {
                channel: StatusChannel::None,
                reason,
                note: None,
            },
        );
    }

    /// As `session_started`, with the channel of the run and a note.
    pub fn session_started_on(&self, agent_id: AgentId, run: Option<RunId>, start: SessionStart) {
        let state = HookState::estimated(start.reason, start.note);
        self.locked().insert(
            agent_id,
            SessionRecord {
                run,
                channel: start.channel,
                state: state.clone(),
                hold: QuestionHold::Closed,
                last_person_input: None,
                program_events_applied: 0,
                program_events_lost: false,
                hook_session: None,
                last_report_at: None,
                ask_opened_by_helper: false,
                asked_question: None,
                asks: 0,
                question_stands: false,
            },
        );
        self.notify(agent_id, Some(state));
    }

    /// True while the hooks of the agent's CLI post the reports of its run, so
    /// the office can answer them (0102/FR-007).
    #[must_use]
    pub fn posts_reports(&self, agent_id: AgentId) -> bool {
        self.locked()
            .get(&agent_id)
            .is_some_and(|record| matches!(record.channel, StatusChannel::Hooks { .. }))
    }

    /// The run of the agent posts its reports under `session`: a report of
    /// another session, such as a late one of the run before, is dropped.
    pub fn bind_hook_session(&self, agent_id: AgentId, session: &str) {
        if let Some(record) = self.locked().get_mut(&agent_id) {
            record.hook_session = Some(session.to_owned());
        }
    }

    /// The agent's session ends for any reason.
    pub fn session_ended(&self, agent_id: AgentId) {
        let removed = self.locked().remove(&agent_id);
        if removed.is_some() {
            self.notify(agent_id, None);
        }
    }

    /// The state of the agent's session, when it has one.
    #[must_use]
    pub fn state(&self, agent_id: AgentId) -> Option<HookState> {
        self.locked()
            .get(&agent_id)
            .map(|record| record.state.clone())
    }

    /// Sets the note of the agent's session, for the details (0053 D12). The
    /// note of a start is set by `session_started_on`; this is for a note
    /// that a later step finds, such as one about a continue.
    pub fn set_note(&self, agent_id: AgentId, note: Option<String>) {
        let changed = {
            let mut sessions = self.locked();
            let Some(record) = sessions.get_mut(&agent_id) else {
                return;
            };
            if record.state.note == note {
                return;
            }
            record.state.note = note;
            record.state.clone()
        };
        self.notify(agent_id, Some(changed));
    }

    /// Adds `text` to the note of the agent's session, after any note that it
    /// has (0053 D12), so the note of a continue stays.
    pub fn append_note(&self, agent_id: AgentId, text: &str) {
        let Some(current) = self.state(agent_id) else {
            return;
        };
        let note = match current.note {
            Some(existing) => format!("{existing}; {text}"),
            None => text.to_owned(),
        };
        self.set_note(agent_id, Some(note));
    }

    /// True while the agent's session has a permission ask open: one that an
    /// exact session reported, or a screen ask (0093).
    #[must_use]
    pub fn ask_open(&self, agent_id: AgentId) -> bool {
        self.state(agent_id).is_some_and(|state| state.ask_open)
    }

    /// The run of the agent and the number of its open question, while a
    /// permission ask was the last report of the run (0094 Terms). Unlike
    /// `ask_open`, it stays when a person types and when the session turns
    /// late.
    #[must_use]
    pub fn asked_question(&self, agent_id: AgentId) -> Option<(RunId, u64)> {
        let sessions = self.locked();
        let record = sessions.get(&agent_id)?;
        record.run.zip(record.asked_question)
    }

    /// True while the reports of the CLI decide the agent's status.
    #[must_use]
    pub fn is_exact(&self, agent_id: AgentId) -> bool {
        self.state(agent_id)
            .is_some_and(|state| state.source == StatusSource::Exact)
    }

    /// Keeps whether a question stands on the screen of `run`.
    pub fn set_question_stands(&self, agent_id: AgentId, run: RunId, stands: bool) {
        if let Some(record) = self.locked().get_mut(&agent_id)
            && record.run == Some(run)
        {
            record.question_stands = stands;
        }
    }

    /// Opens or ends the ask of a session that is not exact, so that it is
    /// open while a question stands. `None` when nothing changed. The reports
    /// alone decide the ask of an exact session (0093/PB-1).
    #[must_use]
    pub fn follow_question(&self, agent_id: AgentId) -> Option<ScreenAskChange> {
        let state = {
            let mut sessions = self.locked();
            let record = sessions.get_mut(&agent_id)?;
            if record.state.source == StatusSource::Exact
                || record.state.ask_open == record.question_stands
            {
                return None;
            }
            record.state.ask_open = record.question_stands;
            record.state.clone()
        };
        let change = if state.ask_open {
            ScreenAskChange::Opened
        } else {
            ScreenAskChange::Ended
        };
        self.notify(agent_id, Some(state));
        Some(change)
    }

    /// True while a question on the screen decides the status.
    #[must_use]
    pub fn screen_ask_open(&self, agent_id: AgentId) -> bool {
        self.state(agent_id)
            .is_some_and(|state| state.ask_open && state.source != StatusSource::Exact)
    }

    /// The sessions with the run of each.
    #[must_use]
    pub fn runs(&self) -> Vec<(AgentId, RunId)> {
        self.locked()
            .iter()
            .filter_map(|(agent_id, record)| Some((*agent_id, record.run?)))
            .collect()
    }

    /// True while the office must not type into the agent's terminal because
    /// of what a report said: a permission ask is open, a compaction runs
    /// (0024/FR-016), or the question hold of a program status run is open
    /// (0053 D9).
    #[must_use]
    pub fn blocks_typing(&self, agent_id: AgentId) -> bool {
        self.typing_block(agent_id).is_some() || self.question_hold_open(agent_id)
    }

    /// Which of the reports blocks typing, a permission ask before a
    /// compaction when both hold (0058/FR-002). The question hold of a program
    /// status run is not one of them: it holds as a question on the screen.
    #[must_use]
    pub fn typing_block(&self, agent_id: AgentId) -> Option<TypingBlock> {
        let records = self.locked();
        let record = records.get(&agent_id)?;
        if record.state.ask_open {
            Some(TypingBlock::PermissionAsk)
        } else if record.state.compacting {
            Some(TypingBlock::Compaction)
        } else {
            None
        }
    }

    /// True while the agent's question hold is open. `ask_open` ends with any
    /// key; the hold does not (0053 D9).
    #[must_use]
    pub fn question_hold_open(&self, agent_id: AgentId) -> bool {
        self.locked()
            .get(&agent_id)
            .is_some_and(|record| record.hold.is_open())
    }

    /// Closes the agent's question hold when only a report that may have
    /// been lost opened it and `screen_is_clear` finds no Pi question on the
    /// screen: nothing then says that a question waits, and an idle run
    /// that only a lead drives would wait for a person for ever. A hold that
    /// a `blocked` report opened still waits for a person (0053 D9).
    pub fn release_hold_of_lost_report(
        &self,
        agent_id: AgentId,
        screen_is_clear: impl FnOnce() -> bool,
    ) {
        let Some(hold) = self
            .locked()
            .get(&agent_id)
            .map(|record| record.hold)
            .filter(|hold| hold.opened_by_lost_report())
        else {
            return;
        };
        // The screen is read without the lock, so the hold is closed only
        // when no newer event changed it meanwhile.
        if !screen_is_clear() {
            return;
        }
        if let Some(record) = self.locked().get_mut(&agent_id)
            && record.hold == hold
        {
            record.hold = QuestionHold::Closed;
        }
    }

    /// A person typed or pasted into the agent's terminal at `at`. A terminal's
    /// own replies are not that, and the caller leaves them out.
    pub fn person_typed(&self, agent_id: AgentId, at: Instant) {
        if let Some(record) = self.locked().get_mut(&agent_id) {
            record.last_person_input = Some(at);
        }
    }

    /// The quiet period that the quiet-period rules of an estimated session
    /// use.
    #[must_use]
    pub fn quiet_period(&self) -> Duration {
        self.waits.quiet_period()
    }

    /// A person submitted a line at `at`. When the session is exact, counts
    /// helper asks, and has no open turn, the submit listener is told, for the
    /// deadline of `apply_submit_deadline`.
    pub fn person_submitted(&self, agent_id: AgentId, at: Instant) {
        let Some(listener) = self.submit_listener.get() else {
            return;
        };
        let run = self.locked().get(&agent_id).and_then(|record| {
            let counts_helpers = matches!(
                record.channel,
                StatusChannel::Hooks {
                    helper_asks: HelperAsks::Counted
                }
            );
            let waits_for_report = record.state.waits_for_a_turn();
            (counts_helpers && waits_for_report)
                .then_some(record.run)
                .flatten()
        });
        if let Some(run) = run {
            listener(agent_id, run, at);
        }
    }

    /// The grace after the submit at `submitted_at` ended. When the run still
    /// is `run` and no report was applied since, the session turns estimated
    /// with its reason until the next report (0057 D10). The new state when
    /// it did.
    #[must_use]
    pub fn apply_submit_deadline(
        &self,
        agent_id: AgentId,
        run: RunId,
        submitted_at: Instant,
    ) -> Option<HookState> {
        let state = {
            let mut sessions = self.locked();
            let record = sessions.get_mut(&agent_id)?;
            let reported_since = record.last_report_at.is_some_and(|at| at > submitted_at);
            if record.run != Some(run) || !record.state.waits_for_a_turn() || reported_since {
                return None;
            }
            record.state.source = StatusSource::Estimated;
            record.state.reason = Some(WORK_WITHOUT_REPORT_REASON.to_owned());
            self.waits.set_exact(agent_id, false);
            record.state.clone()
        };
        self.notify(agent_id, Some(state.clone()));
        Some(state)
    }

    /// The terminal events of every agent may have lost a `blocked` report,
    /// so the office must not type into any program status run until a report
    /// that is not blocked follows a person input. The source, the status, the
    /// reason, and the notifications stay as they are: nothing says that a
    /// report was lost for a given run.
    pub fn open_question_holds_of_program_status_runs(&self, at: Instant) {
        for record in self.locked().values_mut() {
            if record.channel == StatusChannel::ProgramStatus {
                record.hold = record.hold.after_lost_report(at);
                record.program_events_lost = true;
            }
        }
    }

    /// Whether a terminal event of the agent reaches the status machine. In
    /// an exact session output and the quiet period do not decide, except
    /// for a turn that is open and silent for a whole quiet period: its
    /// report was lost or the person interrupted it, so the session turns
    /// late and the quiet period decides again (0024/FR-014).
    #[must_use]
    pub fn judge_terminal_event(&self, agent_id: AgentId, event: TerminalEvent) -> TerminalVerdict {
        let (verdict, turned_late) = self.judge_locked(agent_id, event);
        if let Some(state) = turned_late {
            self.notify(agent_id, Some(state));
        }
        verdict
    }

    /// The verdict, and the new state when the event turned the session late.
    fn judge_locked(
        &self,
        agent_id: AgentId,
        event: TerminalEvent,
    ) -> (TerminalVerdict, Option<HookState>) {
        let mut sessions = self.locked();
        let Some(record) = sessions.get_mut(&agent_id) else {
            return (TerminalVerdict::Pass, None);
        };
        if record.state.source != StatusSource::Exact {
            let ask_decides = record.state.ask_open
                && matches!(
                    event,
                    TerminalEvent::OutputResumed | TerminalEvent::QuietPeriod
                );
            let verdict = if ask_decides {
                TerminalVerdict::Drop
            } else {
                TerminalVerdict::Pass
            };
            return (verdict, self.give_up_silent_channel(record, event));
        }
        match event {
            TerminalEvent::OutputResumed => (TerminalVerdict::Drop, None),
            TerminalEvent::QuietPeriod => {
                if !record.state.works() {
                    return (TerminalVerdict::Drop, None);
                }
                record.state.source = StatusSource::Late;
                record.state.reason = Some(STALLED_TURN_REASON.to_owned());
                // The report that would have closed the work was lost, so the work
                // is presumed over: a later report starts from a clean state.
                record.state.turn_open = false;
                record.state.compacting = false;
                self.waits.set_exact(agent_id, false);
                (TerminalVerdict::Pass, Some(record.state.clone()))
            }
            _ => (TerminalVerdict::Pass, None),
        }
    }

    /// A program status run that is quiet for a whole quiet period with no
    /// report yet stays estimated, with its reason, and ignores later
    /// reports (0053 D8). The new state when the rule applied.
    fn give_up_silent_channel(
        &self,
        record: &mut SessionRecord,
        event: TerminalEvent,
    ) -> Option<HookState> {
        let silent = event == TerminalEvent::QuietPeriod
            && record.channel == StatusChannel::ProgramStatus
            && record.state.source == StatusSource::Estimated
            && self.silent_channel_gives_up.load(Ordering::Relaxed);
        if !silent {
            return None;
        }
        record.channel = StatusChannel::None;
        record.hold = QuestionHold::Closed;
        record.state.reason = Some(NO_REPORT_REASON.to_owned());
        Some(record.state.clone())
    }

    /// Applies a report of the session that runs in `run`, and says what the
    /// status machine does with it. A report of a helper sub-agent changes
    /// nothing unless it is a permission ask of a run that counts them; a
    /// report of a session that is not running or of an earlier run changes
    /// nothing.
    #[must_use]
    pub fn apply_report(&self, report: &HookReport, run: RunId) -> Option<ReportOutcome> {
        if !self.is_session_of_run(report) {
            return None;
        }
        self.apply_kind(
            report.agent_id,
            report.kind,
            run,
            Report::OfHooks {
                from_helper: report.from_helper,
            },
        )
    }

    /// False for a report that names another session than the one that the
    /// run's hooks post under: a run that ended while its report waited.
    fn is_session_of_run(&self, report: &HookReport) -> bool {
        self.locked()
            .get(&report.agent_id)
            .and_then(|record| record.hook_session.as_deref())
            .is_none_or(|session| session == report.session)
    }

    /// Applies a status report that the CLI wrote into its terminal output.
    /// A report of a run whose channel is not the program status one changes
    /// nothing (0053 D7, PB-1). The first report makes the session exact.
    #[must_use]
    pub fn apply_program_status(
        &self,
        agent_id: AgentId,
        run: RunId,
        state: ProgramState,
        at: Instant,
    ) -> Option<ReportOutcome> {
        self.apply_kind(
            agent_id,
            kind_of_program_state(state),
            run,
            Report::OfProgramStatus(at),
        )
    }

    /// The agent's run may have lost a `blocked` report: the rate limit of
    /// the terminal dropped one (`TerminalEvent::ProgramStatusDropped`, whose
    /// instant is `at`). The question hold opens (0053 D9). Nothing else
    /// changes: the status, the source, the reason, and the notifications
    /// stay, because nothing says that the dropped report was `blocked`.
    pub fn open_question_hold(&self, agent_id: AgentId, run: RunId, at: Instant) {
        let mut sessions = self.locked();
        if let Some(record) = sessions.get_mut(&agent_id)
            && record.run == Some(run)
            && record.channel == StatusChannel::ProgramStatus
        {
            record.hold = record.hold.after_lost_report(at);
            record.program_events_applied += 1;
        }
    }

    /// True while the run has program status events that the status machine
    /// has not taken in yet, of `seen` that a reader of the terminal events
    /// has seen. The question hold is only right once they are in: a `blocked`
    /// report that came just before a false `idle` must have opened it.
    #[must_use]
    pub fn program_events_pending(&self, agent_id: AgentId, seen: u64) -> bool {
        self.locked().get(&agent_id).is_some_and(|record| {
            record.channel == StatusChannel::ProgramStatus
                && !record.program_events_lost
                && record.program_events_applied < seen
        })
    }

    fn apply_kind(
        &self,
        agent_id: AgentId,
        kind: HookEventKind,
        run: RunId,
        report: Report,
    ) -> Option<ReportOutcome> {
        let (outcome, before, after) = self.apply_locked(agent_id, kind, run, report)?;
        if before != after {
            self.notify(agent_id, Some(after));
        }
        Some(outcome)
    }

    /// The outcome of the report, and the state before and after it.
    fn apply_locked(
        &self,
        agent_id: AgentId,
        kind: HookEventKind,
        run: RunId,
        report: Report,
    ) -> Option<(ReportOutcome, HookState, HookState)> {
        let mut sessions = self.locked();
        let record = sessions.get_mut(&agent_id)?;
        if record.run != Some(run) || !record.channel.accepts(report, kind) {
            return None;
        }
        let before = record.state.clone();
        record.last_report_at = Some(Instant::now());
        if let Report::OfProgramStatus(at) = report {
            record.program_events_applied += 1;
            record.hold = if kind == HookEventKind::PermissionAsked {
                QuestionHold::after_blocked_report(at)
            } else {
                record
                    .hold
                    .after_report_that_is_not_blocked(at, record.last_person_input)
            };
        }
        if record.state.source != StatusSource::Exact {
            record.state.source = StatusSource::Exact;
            record.state.reason = None;
            self.waits.set_exact(agent_id, true);
        }
        let state = &mut record.state;
        let by_helper = matches!(report, Report::OfHooks { from_helper: true });
        let helper_ask_stays = record.ask_opened_by_helper && !ends_turn(kind);
        // Every report but a permission ask ends an open ask: the CLI went
        // on. A helper's ask is the exception: the main conversation goes on
        // while the helper waits, and only a turn end or a new ask closes it.
        state.ask_open = kind == HookEventKind::PermissionAsked || helper_ask_stays;
        record.ask_opened_by_helper = if kind == HookEventKind::PermissionAsked {
            by_helper
        } else {
            helper_ask_stays
        };
        record.asked_question = (kind == HookEventKind::PermissionAsked).then(|| {
            record.asks += 1;
            record.asks
        });
        match kind {
            HookEventKind::TurnStarted => state.turn_open = true,
            HookEventKind::TurnStopped | HookEventKind::TurnFailed => state.turn_open = false,
            HookEventKind::CompactionStarted => state.compacting = true,
            HookEventKind::CompactionEnded => state.compacting = false,
            HookEventKind::PermissionAsked => {}
        }
        let outcome = ReportOutcome {
            status_event: if state.works() {
                StatusEvent::Output
            } else {
                StatusEvent::QuietPeriodElapsed
            },
            detail: waiting_detail(kind, state.works()),
            ask_opened: state.ask_open,
            ask_ended_with_turn: before.ask_open && ends_turn(kind),
        };
        let after = state.clone();
        Some((outcome, before, after))
    }

    /// A person's input reached the terminal: it ends an open permission
    /// ask, and the status event to apply follows (0024/FR-013).
    #[must_use]
    pub fn input_ends_ask(&self, agent_id: AgentId) -> Option<StatusEvent> {
        let (event, state) = {
            let mut sessions = self.locked();
            let record = sessions.get_mut(&agent_id)?;
            let state = &mut record.state;
            if state.source != StatusSource::Exact || !state.ask_open {
                return None;
            }
            state.ask_open = false;
            record.ask_opened_by_helper = false;
            let event = if state.works() {
                StatusEvent::Output
            } else {
                StatusEvent::QuietPeriodElapsed
            };
            (event, state.clone())
        };
        self.notify(agent_id, Some(state));
        Some(event)
    }
}

/// Where a report came from, and for a program status report, when the
/// terminal read it.
#[derive(Debug, Clone, Copy)]
enum Report {
    OfHooks { from_helper: bool },
    OfProgramStatus(Instant),
}

impl StatusChannel {
    /// Whether a report of `kind` reaches a run of this channel. A run of no
    /// known channel keeps taking hook reports, as every run did before
    /// 0053; a terminal report needs its own channel. A helper's report
    /// reaches only a run that counts its asks, and only as an ask.
    const fn accepts(self, report: Report, kind: HookEventKind) -> bool {
        match report {
            Report::OfProgramStatus(_) => matches!(self, Self::ProgramStatus),
            Report::OfHooks { from_helper: false } => !matches!(self, Self::ProgramStatus),
            Report::OfHooks { from_helper: true } => matches!(
                (self, kind),
                (
                    Self::Hooks {
                        helper_asks: HelperAsks::Counted
                    },
                    HookEventKind::PermissionAsked
                )
            ),
        }
    }
}

/// Whether a report of the main conversation ends its turn. It then ends the
/// ask of a helper too, which a tool or compaction report does not.
const fn ends_turn(kind: HookEventKind) -> bool {
    matches!(kind, HookEventKind::TurnStopped | HookEventKind::TurnFailed)
}

const fn kind_of_program_state(state: ProgramState) -> HookEventKind {
    match state {
        ProgramState::Working => HookEventKind::TurnStarted,
        ProgramState::Done | ProgramState::Idle => HookEventKind::TurnStopped,
        ProgramState::Error => HookEventKind::TurnFailed,
        ProgramState::Blocked => HookEventKind::PermissionAsked,
    }
}

/// The reason that the details show for a late session.
const STALLED_TURN_REASON: &str = "no report for a stalled turn";

/// The word that a change to `waiting for input` carries, for the report
/// that caused it.
fn waiting_detail(kind: HookEventKind, works: bool) -> Option<&'static str> {
    if works {
        return None;
    }
    match kind {
        HookEventKind::PermissionAsked => Some(DETAIL_PERMISSION_ASKED),
        HookEventKind::TurnFailed => Some(DETAIL_TURN_FAILED),
        HookEventKind::TurnStopped | HookEventKind::CompactionEnded => Some(DETAIL_TURN_STOPPED),
        HookEventKind::TurnStarted | HookEventKind::CompactionStarted => None,
    }
}

#[cfg(test)]
#[path = "hook_sessions.tests.rs"]
mod tests;
