// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use kernel::{AgentId, StreamRedactor};
use portable_pty::{Child, MasterPty};
use terminal_application::common::errors::TerminalRuntimeError;
use terminal_application::common::interfaces::{OutputSubscriber, TerminalEventSink};
use terminal_application::common::models::{
    Attachment, DeliveryStatus, LiveOutput, RunId, ScreenQuestion, SubscriptionId,
};
use terminal_domain::events::TerminalEvent;
use terminal_domain::services::{
    QuestionChange, StandingQuestion, VisibleOutputRun, is_typing, question_lines,
};
use terminal_domain::value_objects::{ScreenView, TerminalSize};

use crate::services::batch_confirmation::answer_after_interrupt;
use crate::services::output_store::OutputStore;
use crate::services::process_tree;
use crate::services::program_status_gate::ProgramStatusGate;
use crate::services::pty_host::{SpawnedPty, pty_size};
use crate::services::screen_emulator::ScreenEmulator;

const READ_BUFFER_BYTES: usize = 8 * 1024;
/// On Windows the PTY may never report the end of its output after the child
/// exits, so the exit waits this long for the reader and then goes on.
const DRAIN_GRACE: Duration = Duration::from_millis(300);
/// How long a forced end may take before the stop counts as failed.
const FORCE_GRACE: Duration = Duration::from_secs(3);
const MIN_MONITOR_TICK: Duration = Duration::from_millis(10);
const MAX_MONITOR_TICK: Duration = Duration::from_millis(250);
/// How long the redaction may hold back the end of the output, which could be
/// the start of a secret value, while no more output comes. Then it goes to the
/// screen and the file, so a line that ends with such a byte is not stale.
const HELD_TAIL_RELEASE: Duration = Duration::from_millis(100);
/// The quiet monitor also reports a changed last line at most this often.
const LINE_REPORT_EVERY: Duration = Duration::from_millis(1000);
const CTRL_C: u8 = 0x03;
/// How long after the interrupt key a stop looks for the question that
/// `cmd.exe` asks of a batch file, and how often.
const QUESTION_WINDOW: Duration = Duration::from_secs(2);
const QUESTION_POLL: Duration = Duration::from_millis(50);
const ENTER: char = '\r';
const PASTE_START: &[u8] = b"\x1b[200~";
const PASTE_END: &[u8] = b"\x1b[201~";
/// Reported when the wait on the child itself fails.
const UNKNOWN_EXIT_CODE: u32 = u32::MAX;
/// The most bytes one write to the child takes. A PTY on macOS holds about
/// 1 KB of input, and one larger write there can arrive broken, its echo
/// with it, so a long text never shows whole at the input line.
const INPUT_CHUNK_BYTES: usize = 512;
/// The pause between two chunks, so the child and its echo keep up.
const INPUT_CHUNK_PAUSE: Duration = Duration::from_millis(5);

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn io_failure(error: impl std::fmt::Display) -> TerminalRuntimeError {
    TerminalRuntimeError::Io(error.to_string())
}

/// Writes `bytes` in order, at most `INPUT_CHUNK_BYTES` at a time, with
/// `pause` between two chunks, and flushes after each.
fn write_in_chunks(
    writer: &mut impl Write,
    bytes: &[u8],
    mut pause: impl FnMut(),
) -> std::io::Result<()> {
    for (index, chunk) in bytes.chunks(INPUT_CHUNK_BYTES).enumerate() {
        if index > 0 {
            pause();
        }
        writer.write_all(chunk)?;
        writer.flush()?;
    }
    Ok(())
}

struct Subscription {
    id: SubscriptionId,
    subscriber: Arc<dyn OutputSubscriber>,
}

/// Everything that output, attach, and resize change together. One lock keeps
/// a snapshot and the live subscription atomic: output cannot land between
/// them.
struct SessionCore {
    /// Replaces secret values in the output before the screen and the file see
    /// it (0026/FR-012). Subscribers get the raw bytes: the live stream is the
    /// person's own screen.
    redaction: Box<dyn StreamRedactor>,
    emulator: ScreenEmulator,
    store: Option<OutputStore>,
    subscribers: Vec<Subscription>,
    size: TerminalSize,
    output_seen: bool,
    /// When the child last wrote any bytes; the held tail of the redaction
    /// waits on it.
    last_read: Instant,
    /// When the child last changed the screen. Only such output ends the
    /// quiet period (0050/FR-001).
    last_output: Instant,
    /// When a cell of the screen last changed, also by a stray redraw that
    /// does not end the quiet period.
    last_cell_change: Instant,
    /// When the screen was last searched for a question.
    question_looked_at: Option<Instant>,
    question: StandingQuestion,
    quiet_reported: bool,
    /// The visible output after a quiet period that has not yet made a run
    /// (0050/FR-002).
    resume_run: VisibleOutputRun,
    /// Set when the person typed since the quiet period: the next visible
    /// output is the answer, so it shows work at once (0050/FR-002).
    typed_since_quiet: bool,
    /// The last line this session reported, so a redraw that leaves the text
    /// unchanged reports nothing.
    reported_line: Option<String>,
    /// Reads the status reports of the child, for a run that asked for it.
    program_status: Option<ProgramStatusGate>,
    /// The events decided under this lock and not published yet, oldest first.
    unpublished: Vec<TerminalEvent>,
}

impl SessionCore {
    /// Whether visible output seen `at` ends the quiet: always while no quiet
    /// period was reported, and after one only as part of a run of separate
    /// changes or right after the person typed, so one stray redraw cannot
    /// change the status (0050/FR-002).
    fn ends_quiet(&mut self, at: Instant) -> bool {
        !self.quiet_reported || self.typed_since_quiet || self.resume_run.completes_with(at)
    }

    /// Looks for a question when the screen changed since the last look, or
    /// when time alone can decide.
    fn look_for_question(&mut self, now: Instant) -> Option<QuestionChange> {
        let has_new_screen = self
            .question_looked_at
            .is_none_or(|looked| self.last_cell_change >= looked);
        if !has_new_screen && !self.question.waits_for_time() {
            return None;
        }
        self.question_looked_at = Some(now);
        let lines = question_lines(&self.emulator.screen_view());
        self.question.observe(lines, self.last_cell_change, now)
    }

    fn broadcast(&mut self, output: &LiveOutput) {
        self.subscribers
            .retain(|entry| entry.subscriber.deliver(output.clone()) == DeliveryStatus::Accepted);
    }

    /// Writes to the output file. Returns whether the oldest output was
    /// dropped, and an event when the file can no longer be written.
    fn record(&mut self, bytes: &[u8]) -> (bool, Option<TerminalEvent>) {
        let Some(store) = self.store.as_mut() else {
            return (false, None);
        };
        if let Ok(outcome) = store.append(bytes) {
            return (outcome.dropped_oldest, None);
        }
        self.store = None;
        (false, Some(TerminalEvent::OutputStorageFailed))
    }

    /// The output of a run that is over shows later in a terminal of another
    /// width, so the file gets its lines in the place of its drawing. They
    /// pass the redaction once more: a value can be saved during the run, or
    /// be drawn in parts that are one text only here (0026/A3). After a
    /// failed write the file still holds the drawing, which shows as well as
    /// it can.
    fn keep_finished_lines(&mut self) {
        if let Some(store) = self.store.as_mut() {
            let mut lines = self.redaction.push(&self.emulator.finished_lines());
            lines.extend(self.redaction.finish());
            let _ = store.replace(&lines);
        }
    }
}

#[derive(Default)]
struct Lifecycle {
    /// Set the moment the wait on the child returns, before the output drain.
    child_exited: bool,
    reader_finished: bool,
    exit_code: Option<u32>,
}

/// What a session needs from outside to start.
pub struct SessionParts {
    pub agent_id: AgentId,
    pub pty: SpawnedPty,
    pub emulator: ScreenEmulator,
    pub redaction: Box<dyn StreamRedactor>,
    pub store: OutputStore,
    pub size: TerminalSize,
    pub quiet_period: Duration,
    pub scan_program_status: bool,
    pub sink: Arc<dyn TerminalEventSink>,
    pub run: RunId,
}

/// One running child in a PTY with its screen, its output file, and its
/// attached clients. Three threads serve it: one reads output, one waits for
/// the exit, and one watches for the quiet period.
pub struct TerminalSession {
    agent_id: AgentId,
    run: RunId,
    process_id: Option<u32>,
    runs_through_batch_interpreter: bool,
    /// The child relays an end request to its program (0080 D7).
    asks_child_alone_to_end: AtomicBool,
    core: Mutex<SessionCore>,
    writer: Mutex<Box<dyn Write + Send>>,
    master: Mutex<Option<Box<dyn MasterPty + Send>>>,
    lifecycle: Mutex<Lifecycle>,
    lifecycle_changed: Condvar,
    /// Held while a status event is published. It turns true with the
    /// `Exited` event, so no event of this run follows that one.
    exit_published: Mutex<bool>,
    sink: Arc<dyn TerminalEventSink>,
    next_subscription: AtomicU64,
}

impl TerminalSession {
    #[must_use]
    pub fn run(&self) -> RunId {
        self.run
    }

    #[must_use]
    pub fn start(parts: SessionParts) -> Arc<Self> {
        let SessionParts {
            agent_id,
            pty,
            emulator,
            redaction,
            store,
            size,
            quiet_period,
            scan_program_status,
            sink,
            run,
        } = parts;
        let session = Arc::new(Self {
            agent_id,
            run,
            process_id: pty.child.process_id(),
            runs_through_batch_interpreter: pty.runs_through_batch_interpreter,
            asks_child_alone_to_end: AtomicBool::new(false),
            core: Mutex::new(SessionCore {
                redaction,
                emulator,
                store: Some(store),
                subscribers: Vec::new(),
                size,
                output_seen: false,
                last_read: Instant::now(),
                last_output: Instant::now(),
                last_cell_change: Instant::now(),
                question_looked_at: None,
                question: StandingQuestion::new(quiet_period),
                quiet_reported: false,
                resume_run: VisibleOutputRun::default(),
                typed_since_quiet: false,
                reported_line: None,
                program_status: scan_program_status.then(ProgramStatusGate::new),
                unpublished: Vec::new(),
            }),
            writer: Mutex::new(pty.writer),
            master: Mutex::new(Some(pty.master)),
            lifecycle: Mutex::new(Lifecycle::default()),
            lifecycle_changed: Condvar::new(),
            exit_published: Mutex::new(false),
            sink,
            next_subscription: AtomicU64::new(1),
        });
        let reading = Arc::clone(&session);
        thread::spawn(move || reading.run_reader(pty.reader));
        let waiting = Arc::clone(&session);
        thread::spawn(move || waiting.run_waiter(pty.child));
        let watching = Arc::clone(&session);
        thread::spawn(move || watching.run_quiet_monitor(quiet_period));
        session
    }

    fn child_has_exited(&self) -> bool {
        locked(&self.lifecycle).child_exited
    }

    pub fn process_id(&self) -> Option<u32> {
        self.process_id
    }

    pub fn has_exited(&self) -> bool {
        locked(&self.lifecycle).exit_code.is_some()
    }

    /// Whether a question stands on the screen now (0093 Terms).
    pub fn question_stands(&self) -> bool {
        locked(&self.core).question.stands()
    }

    /// The question on the screen now. It reads the screen itself, since the
    /// monitor may not have seen the last output yet.
    pub fn screen_question(&self) -> ScreenQuestion {
        let mut core = locked(&self.core);
        let now = Instant::now();
        let shows = !question_lines(&core.emulator.screen_view()).is_empty();
        core.question.count_at(shows, now);
        ScreenQuestion {
            run: self.run,
            number: core.question.number(),
            shows,
            is_over: core.question.is_over(now),
        }
    }

    /// The time since the child last changed the screen, or since the start
    /// when it changed nothing yet.
    pub fn quiet_for(&self) -> Duration {
        locked(&self.core).last_output.elapsed()
    }

    /// # Errors
    /// `NotRunning` when the child is gone, or `Io` when the resize fails.
    pub fn attach(
        &self,
        size: TerminalSize,
        subscriber: Arc<dyn OutputSubscriber>,
    ) -> Result<Attachment, TerminalRuntimeError> {
        let mut core = locked(&self.core);
        self.resize_locked(&mut core, size)?;
        let snapshot = core.emulator.snapshot();
        let id = SubscriptionId(self.next_subscription.fetch_add(1, Ordering::Relaxed));
        core.subscribers.push(Subscription { id, subscriber });
        Ok(Attachment {
            snapshot,
            subscription: Some(id),
        })
    }

    pub fn detach(&self, subscription: SubscriptionId) {
        locked(&self.core)
            .subscribers
            .retain(|entry| entry.id != subscription);
    }

    /// # Errors
    /// `NotRunning` when the child is gone, or `Io` when the write fails.
    pub fn write_input(&self, bytes: &[u8]) -> Result<(), TerminalRuntimeError> {
        if is_typing(bytes) {
            locked(&self.core).typed_since_quiet = true;
        }
        self.write_to_child(bytes)
    }

    /// Writes without counting as typing: the answers to the child's own
    /// terminal queries.
    fn write_to_child(&self, bytes: &[u8]) -> Result<(), TerminalRuntimeError> {
        if self.has_exited() {
            return Err(TerminalRuntimeError::NotRunning(self.agent_id));
        }
        let mut writer = locked(&self.writer);
        write_in_chunks(&mut *writer, bytes, || thread::sleep(INPUT_CHUNK_PAUSE))
            .map_err(io_failure)
    }

    /// # Errors
    /// Same as `write_input`.
    pub fn paste(&self, text: &str) -> Result<(), TerminalRuntimeError> {
        if !locked(&self.core).emulator.bracketed_paste() {
            return self.write_input(text.as_bytes());
        }
        let mut bytes = PASTE_START.to_vec();
        bytes.extend_from_slice(text.as_bytes());
        bytes.extend_from_slice(PASTE_END);
        self.write_input(&bytes)
    }

    /// Pastes only while the child has bracketed paste on. True when it did.
    ///
    /// # Errors
    /// Same as `write_input`.
    pub fn paste_if_bracketed(&self, text: &str) -> Result<bool, TerminalRuntimeError> {
        // The mode is read once, and the wrapped bytes follow from that read:
        // the text is never written raw.
        if !locked(&self.core).emulator.bracketed_paste() {
            return Ok(false);
        }
        let mut bytes = PASTE_START.to_vec();
        bytes.extend_from_slice(text.as_bytes());
        bytes.extend_from_slice(PASTE_END);
        self.write_input(&bytes).map(|()| true)
    }

    /// Returns whether the size changed; the last resize wins.
    ///
    /// # Errors
    /// `NotRunning` when the child is gone, or `Io` when the resize fails.
    #[must_use]
    pub fn screen(&self) -> ScreenView {
        locked(&self.core).emulator.screen_view()
    }

    pub fn resize(&self, size: TerminalSize) -> Result<bool, TerminalRuntimeError> {
        let mut core = locked(&self.core);
        self.resize_locked(&mut core, size)
    }

    /// Sends later end requests to the child alone (0080 D7).
    pub fn ask_child_alone_to_end(&self) {
        self.asks_child_alone_to_end.store(true, Ordering::Relaxed);
    }

    /// Asks the child's tree to end, waits `grace`, and then forces it.
    ///
    /// # Errors
    /// `NotRunning` when the child is gone, or `StopFailed` when it is still
    /// alive after the forced end.
    pub fn stop(&self, grace: Duration) -> Result<(), TerminalRuntimeError> {
        let not_running = TerminalRuntimeError::NotRunning(self.agent_id);
        let Some(root) = self.process_id else {
            return Err(not_running);
        };
        if self.has_exited() {
            return Err(not_running);
        }
        let descendants = process_tree::descendants(root);
        if self.asks_child_alone_to_end.load(Ordering::Relaxed) {
            process_tree::request_end_of_child(root);
        } else {
            process_tree::request_end(root);
        }
        if cfg!(windows) {
            // The interrupt key is the only end request that reaches a
            // console child. A write that fails means the child is gone.
            let line_before_interrupt = locked(&self.core).emulator.cursor_line();
            let _ = self.write_input(&[CTRL_C]);
            if self.runs_through_batch_interpreter {
                self.answer_batch_question(&line_before_interrupt, QUESTION_WINDOW.min(grace));
            }
        }
        self.wait_for_exit(grace);
        // Forced even after a clean exit: a grandchild may have outlived its
        // parent, and the group ends only when every member is gone.
        // On Windows the end goes by process id, and a freed id may belong to
        // an unrelated process by now, so it runs only while the root lives.
        // Unix ends the group, which no other process can take over.
        if !cfg!(windows) || !self.child_has_exited() {
            process_tree::force_end(root, &descendants);
        }
        if self.wait_for_exit(FORCE_GRACE) {
            Ok(())
        } else {
            Err(TerminalRuntimeError::StopFailed)
        }
    }

    /// A batch file that is not resolved to its program answers the interrupt
    /// key with "Terminate batch job (Y/N)?" and waits. This types the
    /// "yes" letter once, only when the screen shows such a question at the
    /// cursor and that line changed after the key, so no key is ever typed
    /// blindly or into the program's own question.
    fn answer_batch_question(&self, line_before_interrupt: &str, window: Duration) {
        let deadline = Instant::now() + window;
        while Instant::now() < deadline {
            if self.wait_for_exit(QUESTION_POLL) {
                return;
            }
            let line = locked(&self.core).emulator.cursor_line();
            if let Some(letter) = answer_after_interrupt(line_before_interrupt, &line) {
                // A failed write means the child is gone; the waiter reports it.
                let _ = self.write_input(format!("{letter}{ENTER}").as_bytes());
                return;
            }
        }
    }

    fn resize_locked(
        &self,
        core: &mut SessionCore,
        size: TerminalSize,
    ) -> Result<bool, TerminalRuntimeError> {
        if core.size == size {
            return Ok(false);
        }
        let master = locked(&self.master);
        let master = master
            .as_ref()
            .ok_or(TerminalRuntimeError::NotRunning(self.agent_id))?;
        master.resize(pty_size(size)).map_err(io_failure)?;
        core.emulator.resize(size);
        core.size = size;
        Ok(true)
    }

    fn run_reader(&self, mut reader: Box<dyn Read + Send>) {
        let mut buffer = [0_u8; READ_BUFFER_BYTES];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => self.handle_output(&buffer[..count]),
            }
        }
        self.release_held_output();
        locked(&self.lifecycle).reader_finished = true;
        self.lifecycle_changed.notify_all();
    }

    /// What the redaction held back (the start of a value that never
    /// finished) goes to the screen and the file. It runs at the end of the
    /// output and when the output has paused (0026/A3: a value that is split
    /// across a longer pause is not replaced).
    fn release_held_output(&self) {
        let replies = {
            let mut core = locked(&self.core);
            let rest = core.redaction.finish();
            if rest.is_empty() {
                return;
            }
            let replies = core.emulator.process(&rest);
            let _ = core.record(&rest);
            replies
        };
        if !replies.is_empty() {
            let _ = self.write_to_child(&replies);
        }
    }

    fn handle_output(&self, bytes: &[u8]) {
        let replies = {
            let mut core = locked(&self.core);
            let mut events = Vec::new();
            let now = Instant::now();
            // Scanned first, queued after `FirstOutput`: a report that is the
            // very first output must still follow the first output.
            let status_events = core
                .program_status
                .as_mut()
                .map_or_default(|gate| gate.read(bytes, now));
            // A report draws nothing, yet it is the child at work: it restarts
            // the quiet time, so an open turn is never judged silent from a
            // time before its own report, and it arms the next quiet period,
            // so a run that hangs after a report without drawing is still
            // seen as quiet. It draws nothing, so it resumes no output.
            if !status_events.is_empty() {
                core.last_output = now;
                core.quiet_reported = false;
            }
            let stored = core.redaction.push(bytes);
            let replies = core.emulator.process(&stored);
            let (dropped_oldest, storage_event) = core.record(&stored);
            events.extend(storage_event);
            core.broadcast(&LiveOutput::Bytes(bytes.to_vec()));
            if dropped_oldest {
                core.broadcast(&LiveOutput::OlderOutputDropped);
            }
            if !core.output_seen {
                core.output_seen = true;
                events.push(TerminalEvent::FirstOutput);
            }
            events.extend(status_events);
            for _ in 0..core.emulator.take_bells() {
                events.push(TerminalEvent::Bell);
            }
            core.last_read = now;
            let cell_changed = core.emulator.take_cell_change();
            if cell_changed {
                core.last_cell_change = now;
            }
            if cell_changed && core.ends_quiet(now) {
                if core.quiet_reported {
                    events.push(TerminalEvent::OutputResumed);
                }
                core.last_output = now;
                core.quiet_reported = false;
                core.typed_since_quiet = false;
            }
            core.unpublished.extend(events);
            replies
        };
        if !replies.is_empty() {
            // A failed answer means the child is gone; the waiter reports it.
            let _ = self.write_to_child(&replies);
        }
        self.publish_decided_events();
    }

    /// Publishes what the reader and the quiet monitor decided, in the order
    /// of their decisions, whichever of the two comes here first. A quiet
    /// period that overtook the output before it would leave the agent
    /// `working` until its next output.
    ///
    /// The reader may still deliver output after the exit was reported (the
    /// drain is bounded). That output stays in the screen and the file, but
    /// it is no longer a status change of a run that has ended.
    fn publish_decided_events(&self) {
        let exit_published = locked(&self.exit_published);
        if !*exit_published {
            self.publish_in_order();
        }
    }

    /// The caller holds `exit_published`, so nothing overtakes these events.
    fn publish_in_order(&self) {
        let events = std::mem::take(&mut locked(&self.core).unpublished);
        for event in events {
            self.sink.publish(self.agent_id, self.run, event);
        }
    }

    fn publish_exit(&self, exit_code: u32) {
        let mut exit_published = locked(&self.exit_published);
        self.publish_in_order();
        self.sink
            .publish(self.agent_id, self.run, TerminalEvent::Exited { exit_code });
        *exit_published = true;
    }

    fn run_waiter(&self, mut child: Box<dyn Child + Send + Sync>) {
        let exit_code = child
            .wait()
            .map_or(UNKNOWN_EXIT_CODE, |status| status.exit_code());
        locked(&self.lifecycle).child_exited = true;
        self.wait_for_reader(DRAIN_GRACE);
        // Dropping the master closes the PTY, which ends a reader that a
        // lingering grandchild would otherwise keep waiting.
        *locked(&self.master) = None;
        {
            let mut core = locked(&self.core);
            core.subscribers.clear();
            core.keep_finished_lines();
        }
        locked(&self.lifecycle).exit_code = Some(exit_code);
        self.lifecycle_changed.notify_all();
        self.publish_exit(exit_code);
    }

    fn run_quiet_monitor(&self, quiet_period: Duration) {
        let tick = (quiet_period / 4)
            .clamp(MIN_MONITOR_TICK, MAX_MONITOR_TICK)
            .min(HELD_TAIL_RELEASE);
        // One interval in the past, so the first change reports on the first
        // tick instead of a full window after the start.
        let mut line_report_due = Instant::now()
            .checked_sub(LINE_REPORT_EVERY)
            .unwrap_or_else(Instant::now);
        while !self.has_exited() {
            thread::sleep(tick);
            if locked(&self.core).last_read.elapsed() >= HELD_TAIL_RELEASE {
                self.release_held_output();
            }
            // One instant for both looks, and the question first: a still dialog
            // is one event for the agent and not two (0093/FR-001).
            let now = Instant::now();
            self.look_for_question(now);
            self.end_burst_when_quiet(quiet_period, now);
            self.publish_decided_events();
            if line_report_due.elapsed() >= LINE_REPORT_EVERY {
                self.report_line_if_changed();
                line_report_due = Instant::now();
            }
        }
    }

    /// Decides whether a question came to the screen or left it.
    fn look_for_question(&self, now: Instant) {
        let mut core = locked(&self.core);
        if let Some(change) = core.look_for_question(now) {
            core.unpublished.push(match change {
                QuestionChange::Shown => TerminalEvent::QuestionShown,
                QuestionChange::Gone => TerminalEvent::QuestionGone,
            });
        }
    }

    /// Publishes the last line when the screen shows a new one. The throttle
    /// instant lives in the monitor loop; this is only the one question: has
    /// the text changed since the last report?
    fn report_line_if_changed(&self) {
        let line = {
            let mut core = locked(&self.core);
            let line = core.emulator.last_line();
            if line == core.reported_line {
                return;
            }
            core.reported_line.clone_from(&line);
            line
        };
        if let Some(line) = line {
            self.sink.publish_line(self.agent_id, self.run, line);
        }
    }

    /// Decides one quiet period per burst of output, when it has been silent
    /// for that long.
    fn end_burst_when_quiet(&self, quiet_period: Duration, now: Instant) {
        let mut core = locked(&self.core);
        let is_due = core.output_seen
            && !core.quiet_reported
            && now.saturating_duration_since(core.last_output) >= quiet_period
            && !self.has_exited();
        if is_due {
            core.quiet_reported = true;
            // Typing during the work that just went quiet asks for nothing
            // new; only typing after this point arms the next answer.
            core.typed_since_quiet = false;
            core.unpublished.push(TerminalEvent::QuietPeriod);
        }
    }

    fn wait_for_exit(&self, timeout: Duration) -> bool {
        self.wait_until(timeout, |lifecycle| lifecycle.exit_code.is_some())
    }

    fn wait_for_reader(&self, timeout: Duration) {
        self.wait_until(timeout, |lifecycle| lifecycle.reader_finished);
    }

    fn wait_until(&self, timeout: Duration, is_done: impl Fn(&Lifecycle) -> bool) -> bool {
        let guard = locked(&self.lifecycle);
        let (guard, _) = self
            .lifecycle_changed
            .wait_timeout_while(guard, timeout, |lifecycle| !is_done(lifecycle))
            .unwrap_or_else(PoisonError::into_inner);
        is_done(&guard)
    }
}

#[cfg(test)]
#[path = "terminal_session.tests.rs"]
mod tests;
