// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, Sender, channel};

use kernel::{NoRedaction, TextRedactor};
use portable_pty::{ChildKiller, ExitStatus, native_pty_system};
use tempfile::TempDir;
use terminal_domain::value_objects::{OutputKey, OutputLimits};

use super::*;

/// A long paste: more than four times what one write may take.
const LONG_INPUT_BYTES: usize = 4 * 1024 + 300;

/// Keeps each write apart, so a test sees how the input was split.
#[derive(Default)]
struct RecordedWrites {
    writes: Vec<Vec<u8>>,
}

impl Write for RecordedWrites {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes.push(bytes.to_vec());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn long_input() -> Vec<u8> {
    (0..LONG_INPUT_BYTES)
        .map(|index| u8::try_from(index % 251).expect("byte"))
        .collect()
}

#[test]
fn a_long_input_is_written_in_small_chunks_that_join_to_the_input() {
    let input = long_input();
    let mut recorded = RecordedWrites::default();
    let mut pauses = 0;

    write_in_chunks(&mut recorded, &input, || pauses += 1).expect("written");

    assert!(
        recorded.writes.len() > 1,
        "{} writes",
        recorded.writes.len()
    );
    assert!(
        recorded
            .writes
            .iter()
            .all(|write| write.len() <= INPUT_CHUNK_BYTES)
    );
    assert_eq!(recorded.writes.concat(), input);
    assert_eq!(pauses, recorded.writes.len() - 1);
}

#[test]
fn a_short_input_is_one_write_with_no_pause() {
    let mut recorded = RecordedWrites::default();
    let mut pauses = 0;

    write_in_chunks(&mut recorded, b"\r", || pauses += 1).expect("written");

    assert_eq!(recorded.writes, [b"\r".to_vec()]);
    assert_eq!(pauses, 0);
}

const QUIET_PERIOD: Duration = Duration::from_millis(50);
const WAIT_LIMIT: Duration = Duration::from_secs(10);
/// How long a test watches for an event that must not come.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(200);
/// Text, and a question for the cursor position, which the terminal answers.
const TEXT_WITH_A_QUERY: &[u8] = b"answer\x1b[6n";
const QUESTION_WITH_A_QUERY: &[u8] = b"\r\nRun the command? (y/n)\x1b[6n";

/// The child's output, one chunk per send, until the sender is gone.
struct SentOutput(Receiver<&'static [u8]>);

impl Read for SentOutput {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let Ok(chunk) = self.0.recv() else {
            return Ok(0);
        };
        buffer[..chunk.len()].copy_from_slice(chunk);
        Ok(chunk.len())
    }
}

/// The input of a child that takes nothing until the sender is gone.
struct HeldInput(Receiver<()>);

impl Write for HeldInput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _ = self.0.recv();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A child that runs until the sender is gone.
#[derive(Debug)]
struct HeldChild(Mutex<Receiver<()>>);

impl ChildKiller for HeldChild {
    fn kill(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn clone_killer(&self) -> Box<dyn ChildKiller + Send + Sync> {
        unreachable!("the session ends a child by its process id")
    }
}

impl Child for HeldChild {
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        Ok(None)
    }

    fn wait(&mut self) -> io::Result<ExitStatus> {
        let _ = locked(&self.0).recv();
        Ok(ExitStatus::with_exit_code(0))
    }

    fn process_id(&self) -> Option<u32> {
        None
    }

    #[cfg(windows)]
    fn as_raw_handle(&self) -> Option<std::os::windows::io::RawHandle> {
        None
    }
}

#[derive(Default)]
struct RecordedEvents(Mutex<Vec<TerminalEvent>>);

impl RecordedEvents {
    fn all(&self) -> Vec<TerminalEvent> {
        locked(&self.0).clone()
    }

    fn wait_for(&self, count: usize) {
        wait_until(&format!("{count} events"), || self.all().len() >= count);
    }
}

fn wait_until(what: &str, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(
            started.elapsed() < WAIT_LIMIT,
            "timed out waiting for {what}"
        );
        thread::sleep(MIN_MONITOR_TICK);
    }
}

impl TerminalEventSink for RecordedEvents {
    fn publish(&self, _agent_id: AgentId, _run: RunId, event: TerminalEvent) {
        locked(&self.0).push(event);
    }
}

fn output_store_in(folder: &TempDir, agent_id: AgentId) -> OutputStore {
    let key = OutputKey::parse(&agent_id.to_string()).expect("key");
    let limits = OutputLimits::new(100, 10_000).expect("limits");
    OutputStore::create(folder.path(), &key, limits).expect("store")
}

/// A session whose reader stands still once it answers a query of the child,
/// because the child takes no input until `input_hold` is gone.
struct HeldReader {
    session: Arc<TerminalSession>,
    events: Arc<RecordedEvents>,
    output: Sender<&'static [u8]>,
    input_hold: Option<Sender<()>>,
    _child_hold: Sender<()>,
    _folder: TempDir,
}

impl HeldReader {
    /// A child that printed a line, was quiet, and was then typed to.
    fn after_typing() -> Self {
        let folder = TempDir::new().expect("temp folder");
        let agent_id = AgentId::generate();
        let size = TerminalSize::new(80, 24).expect("size");
        let (output, sent_output) = channel();
        let (input_hold, held_input) = channel();
        let (child_hold, held_child) = channel();
        let events = Arc::new(RecordedEvents::default());
        let session = TerminalSession::start(SessionParts {
            agent_id,
            pty: SpawnedPty {
                master: native_pty_system()
                    .openpty(pty_size(size))
                    .expect("pty")
                    .master,
                child: Box::new(HeldChild(Mutex::new(held_child))),
                reader: Box::new(SentOutput(sent_output)),
                writer: Box::new(HeldInput(held_input)),
                runs_through_batch_interpreter: false,
            },
            emulator: ScreenEmulator::new(size, 100),
            redaction: NoRedaction.stream(),
            store: output_store_in(&folder, agent_id),
            size,
            quiet_period: QUIET_PERIOD,
            scan_program_status: false,
            sink: Arc::clone(&events) as Arc<dyn TerminalEventSink>,
            run: RunId(1),
        });
        output.send(b"ready").expect("sent");
        events.wait_for(2);
        locked(&session.core).typed_since_quiet = true;
        Self {
            session,
            events,
            output,
            input_hold: Some(input_hold),
            _child_hold: child_hold,
            _folder: folder,
        }
    }

    /// The events after `output`, at least `count`. The output holds the
    /// reader until the next quiet period was decided and reported.
    fn events_after(mut self, output: &'static [u8], count: usize) -> Vec<TerminalEvent> {
        let known = self.events.all().len();
        self.output.send(output).expect("sent");
        self.events.wait_for(known + 1);
        wait_until("the quiet period", || {
            locked(&self.session.core).quiet_reported
        });
        thread::sleep(NOTHING_MORE_WAIT);
        self.input_hold = None;
        self.events.wait_for(known + count);
        thread::sleep(NOTHING_MORE_WAIT);
        self.events.all().split_off(known)
    }
}

// The thread that reads the output can stand still between its look at the
// screen and its report. What the other thread decides meanwhile must not be
// reported before that output, or the agent shows `working` with nothing left
// to end it.
#[test]
fn a_quiet_period_is_reported_after_the_output_before_it_while_the_reader_is_held() {
    let events = HeldReader::after_typing().events_after(TEXT_WITH_A_QUERY, 2);

    assert_eq!(
        events,
        [TerminalEvent::OutputResumed, TerminalEvent::QuietPeriod]
    );
}

#[test]
fn a_question_is_reported_after_the_output_that_shows_it_while_the_reader_is_held() {
    let events = HeldReader::after_typing().events_after(QUESTION_WITH_A_QUERY, 3);

    assert_eq!(
        events,
        [
            TerminalEvent::OutputResumed,
            TerminalEvent::QuestionShown,
            TerminalEvent::QuietPeriod,
        ]
    );
}
