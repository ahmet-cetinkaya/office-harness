// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{ActionRecorder, AgentStore};
use agent_application::common::models::{AgentAction, AgentActionEntry};
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{
    AgentCommand, DisplayName, MachineId, Objective, TaskSource, TaskText, TempMark,
};
use agent_infrastructure::persistence::{
    AgentRepository, LEDGER_TABLE, PRE_MIGRATION_CHECKS, SCRIPTS, SharedConnection,
};
use agent_presentation::mappings::agent_json;
use hierarchy_application::commands::send_directive::{AnswerEntry, AnswerItemState, QueuedTask};
use hierarchy_application::common::ports::{
    Delivery, DirectiveJournal, DirectiveTarget, DirectiveWriter, KeptChange, Readiness, WaitCause,
};
use hierarchy_domain::{EntryId, ReportKind, TASK_ID_MAX_CHARS};
use kernel::{AgentId, ScheduleId, Timestamp};
use schedule_domain::NAME_MAX_CHARS as SCHEDULE_NAME_MAX_CHARS;
use terminal_application::common::errors::TerminalRuntimeError;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::{
    Attachment, RunId, SpawnTerminalRequest, SubscriptionId,
};
use terminal_domain::value_objects::{OutputKey, ScreenView, TerminalSize};

use super::*;
use crate::bridges::SystemClock;
use crate::bridges::hook_sessions::{SessionStart, StatusChannel};

pub(super) fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn agent_with_status(agent_id: AgentId, name: &str, status: AgentStatus) -> Agent {
    let mut agent = Agent::new(
        agent_id,
        DisplayName::parse("name", name).expect("name"),
        AgentCommand::parse("fake-cli").expect("command"),
        Some(std::env::temp_dir()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(1_700_000_000_000),
    )
    .expect("agent");
    agent.status = status;
    agent
}

/// The one agent these tests look up, by its own id; another id is unknown.
pub(super) struct OneAgent(pub(super) Agent);

impl AgentStore for OneAgent {
    fn insert(&self, _agent: &Agent) -> Result<(), PortError> {
        Ok(())
    }

    fn find(&self, id: AgentId) -> Result<Option<Agent>, PortError> {
        Ok((id == self.0.id).then(|| self.0.clone()))
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        Ok(Vec::new())
    }

    fn update_status(&self, _id: AgentId, _status: AgentStatus) -> Result<(), PortError> {
        Ok(())
    }

    fn update_task(
        &self,
        _id: AgentId,
        _task: Option<&agent_domain::value_objects::TaskText>,
    ) -> Result<(), PortError> {
        Ok(())
    }

    fn update_temp_objective(
        &self,
        _id: AgentId,
        _objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        Ok(())
    }

    fn delete(&self, _id: AgentId) -> Result<(), PortError> {
        Ok(())
    }
}

/// The run every fake terminal here is in.
const RUN: RunId = RunId(1);

/// A runtime that keeps every write and paste, is running for one id, and
/// shows one screen; with `echo` a paste appears at the cursor row, as a CLI
/// input line shows typed text.
pub(super) struct RecordingRuntime {
    pub(super) written: Mutex<Vec<(AgentId, Vec<u8>)>>,
    pub(super) pasted: Mutex<Vec<String>>,
    screen: Mutex<ScreenView>,
    echo: bool,
    running_for: AgentId,
    quiet_for: Option<Duration>,
    /// The first look at the screen after a paste panics.
    breaks_after_paste: Mutex<bool>,
}

impl RecordingRuntime {
    pub(super) fn showing(running_for: AgentId, rows: &[&str], echo: bool) -> Self {
        Self {
            written: Mutex::new(Vec::new()),
            pasted: Mutex::new(Vec::new()),
            screen: Mutex::new(ScreenView {
                rows: rows.iter().map(|row| (*row).to_owned()).collect(),
                cursor_row: rows.len().saturating_sub(1),
                cursor_column: 0,
            }),
            echo,
            running_for,
            quiet_for: None,
            breaks_after_paste: Mutex::default(),
        }
    }

    /// The CLI draws `text` at its input line.
    pub(super) fn show(&self, text: &str) {
        let mut screen = locked(&self.screen);
        let cursor_row = screen.cursor_row;
        screen.rows[cursor_row].push_str(text);
    }

    /// Something else opens where the input line was.
    pub(super) fn cover_line(&self) {
        let mut screen = locked(&self.screen);
        let cursor_row = screen.cursor_row;
        screen.rows[cursor_row] = "Pick one".to_owned();
    }

    fn idle(running_for: AgentId) -> Self {
        Self::showing(running_for, &["ready", "> "], true)
    }
}

impl TerminalRuntime for RecordingRuntime {
    fn spawn(&self, _request: &SpawnTerminalRequest) -> Result<(), TerminalRuntimeError> {
        Ok(())
    }

    fn attach(
        &self,
        _agent_id: AgentId,
        _saved_output: Option<&OutputKey>,
        _size: TerminalSize,
        _subscriber: Arc<dyn terminal_application::common::interfaces::OutputSubscriber>,
    ) -> Result<Attachment, TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(self.running_for))
    }

    fn detach(&self, _agent_id: AgentId, _subscription: SubscriptionId) {}

    fn write_input(&self, agent_id: AgentId, bytes: &[u8]) -> Result<(), TerminalRuntimeError> {
        locked(&self.written).push((agent_id, bytes.to_vec()));
        Ok(())
    }

    fn paste(&self, _agent_id: AgentId, text: &str) -> Result<(), TerminalRuntimeError> {
        locked(&self.pasted).push(text.to_owned());
        if self.echo {
            self.show(text);
        }
        Ok(())
    }

    fn resize(
        &self,
        _agent_id: AgentId,
        _size: TerminalSize,
    ) -> Result<bool, TerminalRuntimeError> {
        Ok(false)
    }

    fn stop(&self, _agent_id: AgentId, _grace: Duration) -> Result<(), TerminalRuntimeError> {
        Ok(())
    }

    fn is_running(&self, agent_id: AgentId) -> bool {
        agent_id == self.running_for
    }

    fn current_run(&self, _agent_id: AgentId) -> Option<RunId> {
        Some(RUN)
    }

    fn screen(&self, agent_id: AgentId) -> Option<ScreenView> {
        assert!(
            locked(&self.pasted).is_empty()
                || !std::mem::take(&mut *locked(&self.breaks_after_paste)),
            "the look at the screen broke"
        );
        (agent_id == self.running_for).then(|| locked(&self.screen).clone())
    }

    fn quiet_for(&self, _agent_id: AgentId) -> Option<Duration> {
        self.quiet_for
    }
}

pub(super) fn target_bridge(store: Arc<dyn AgentStore>) -> DirectiveTargetBridge {
    let runtime = Arc::new(RecordingRuntime::idle(AgentId::generate()));
    DirectiveTargetBridge::new(store, runtime, PersonInput::default())
}

/// Keeps every entry the journal records.
#[derive(Default)]
struct RecordingRecorder(Mutex<Vec<AgentActionEntry>>);

impl RecordingRecorder {
    fn entries(&self) -> Vec<AgentActionEntry> {
        locked(&self.0).clone()
    }
}

impl ActionRecorder for RecordingRecorder {
    fn record(&self, entry: &AgentActionEntry) -> Result<(), PortError> {
        locked(&self.0).push(entry.clone());
        Ok(())
    }
}

fn journal_of(recorder: &Arc<RecordingRecorder>) -> DirectiveJournalBridge {
    DirectiveJournalBridge::new(
        ActionJournal::new(recorder.clone(), Arc::new(SystemClock)),
        StorageAlerts::new(test_log()),
    )
}

fn test_log() -> crate::bootstrap::ServerLog {
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config::at(folder.path().join("office"));
    crate::bootstrap::open_log(&config).expect("log")
}

#[test]
fn is_running_follows_the_stored_status() {
    let agent_id = AgentId::generate();
    let bridge = target_bridge(Arc::new(OneAgent(agent_with_status(
        agent_id,
        "Ana",
        AgentStatus::WaitingForInput,
    ))));

    assert_eq!(bridge.is_running(agent_id), Ok(true));
    assert_eq!(bridge.is_running(AgentId::generate()), Ok(false));
}

#[test]
fn a_stopped_or_exited_member_is_not_running() {
    let agent_id = AgentId::generate();
    let bridge = target_bridge(Arc::new(OneAgent(agent_with_status(
        agent_id,
        "Ana",
        AgentStatus::Stopped,
    ))));

    assert_eq!(bridge.is_running(agent_id), Ok(false));
}

#[test]
fn only_an_asleep_member_is_asleep_and_it_is_not_running() {
    let agent_id = AgentId::generate();
    let asleep = target_bridge(Arc::new(OneAgent(agent_with_status(
        agent_id,
        "Ana",
        AgentStatus::Asleep,
    ))));
    let stopped = target_bridge(Arc::new(OneAgent(agent_with_status(
        agent_id,
        "Ana",
        AgentStatus::Stopped,
    ))));

    assert!(asleep.is_asleep(agent_id));
    assert_eq!(asleep.is_running(agent_id), Ok(false));
    assert!(!stopped.is_asleep(agent_id));
    assert!(!asleep.is_asleep(AgentId::generate()));
}

#[test]
fn a_running_member_going_to_sleep_is_asleep_and_not_running() {
    use agent_application::common::interfaces::SleepGate;

    let agent_id = AgentId::generate();
    let gate = crate::bridges::IdleSleepGate::default();
    let bridge = target_bridge(Arc::new(OneAgent(agent_with_status(
        agent_id,
        "Ana",
        AgentStatus::WaitingForInput,
    ))))
    .with_sleeping(gate.sleeping());
    assert!(!bridge.is_asleep(agent_id));
    assert_eq!(bridge.is_running(agent_id), Ok(true));

    gate.begin(agent_id);
    assert!(bridge.is_asleep(agent_id));
    assert_eq!(bridge.is_running(agent_id), Ok(false));

    gate.end(agent_id);
    assert!(!bridge.is_asleep(agent_id));
}

/// A store that cannot read: the bridge surfaces its failure instead of
/// dressing it as a stopped member.
struct BrokenStore;

impl AgentStore for BrokenStore {
    fn insert(&self, _agent: &Agent) -> Result<(), PortError> {
        Ok(())
    }

    fn find(&self, _id: AgentId) -> Result<Option<Agent>, PortError> {
        Err(PortError::Storage {
            message: "the agent store cannot be read".to_owned(),
            is_disk_failure: false,
        })
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        Err(PortError::Storage {
            message: "the agent store cannot be read".to_owned(),
            is_disk_failure: false,
        })
    }

    fn update_status(&self, _id: AgentId, _status: AgentStatus) -> Result<(), PortError> {
        Ok(())
    }

    fn update_task(
        &self,
        _id: AgentId,
        _task: Option<&agent_domain::value_objects::TaskText>,
    ) -> Result<(), PortError> {
        Err(PortError::Storage {
            message: "the agent store cannot be written".to_owned(),
            is_disk_failure: true,
        })
    }

    fn update_temp_objective(
        &self,
        _id: AgentId,
        _objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        Err(PortError::Storage {
            message: "the agent store cannot be written".to_owned(),
            is_disk_failure: true,
        })
    }

    fn delete(&self, _id: AgentId) -> Result<(), PortError> {
        Ok(())
    }
}

#[test]
fn a_store_failure_in_is_running_is_the_error_not_a_no() {
    let bridge = target_bridge(Arc::new(BrokenStore));

    let running = bridge.is_running(AgentId::generate());
    assert_eq!(
        running.as_ref().err().map(String::as_str),
        Some("storage failure: the agent store cannot be read"),
        "{running:?}"
    );
}

#[test]
fn name_of_names_the_agent_and_none_for_an_unknown_store() {
    let agent_id = AgentId::generate();
    let bridge = target_bridge(Arc::new(OneAgent(agent_with_status(
        agent_id,
        "Ana",
        AgentStatus::Working,
    ))));

    assert_eq!(bridge.name_of(agent_id).as_deref(), Some("Ana"));
    assert_eq!(bridge.name_of(AgentId::generate()), None);
}

/// A target bridge over one stored agent and the given screen.
fn readiness_of(status: AgentStatus, runtime: RecordingRuntime, input: &PersonInput) -> Readiness {
    let agent_id = runtime.running_for;
    let store = Arc::new(OneAgent(agent_with_status(agent_id, "Ana", status)));
    DirectiveTargetBridge::new(store, Arc::new(runtime), input.clone())
        .readiness(agent_id)
        .expect("readable store")
}

#[test]
fn an_idle_member_with_a_clear_screen_is_ready() {
    let runtime = RecordingRuntime::idle(AgentId::generate());
    let readiness = readiness_of(
        AgentStatus::WaitingForInput,
        runtime,
        &PersonInput::default(),
    );
    assert_eq!(readiness, Readiness::Ready);
}

#[test]
fn a_working_or_starting_member_is_busy() {
    for status in [AgentStatus::Working, AgentStatus::Starting] {
        let runtime = RecordingRuntime::idle(AgentId::generate());
        assert_eq!(
            readiness_of(status, runtime, &PersonInput::default()),
            Readiness::Busy
        );
    }
}

#[test]
fn a_member_that_stopped_or_is_unknown_is_gone() {
    let runtime = RecordingRuntime::idle(AgentId::generate());
    assert_eq!(
        readiness_of(AgentStatus::Exited, runtime, &PersonInput::default()),
        Readiness::Gone
    );
    let bridge = target_bridge(Arc::new(OneAgent(agent_with_status(
        AgentId::generate(),
        "Ana",
        AgentStatus::WaitingForInput,
    ))));
    assert_eq!(bridge.readiness(AgentId::generate()), Ok(Readiness::Gone));
}

#[test]
fn an_open_question_on_the_screen_keeps_the_member_busy() {
    let runtime = RecordingRuntime::showing(
        AgentId::generate(),
        &["Run this command?", "❯ 1. Yes", "  2. No"],
        false,
    );
    let readiness = readiness_of(
        AgentStatus::WaitingForInput,
        runtime,
        &PersonInput::default(),
    );
    assert_eq!(readiness, Readiness::Busy);
}

#[test]
fn a_person_who_typed_keeps_the_member_busy() {
    let runtime = RecordingRuntime::idle(AgentId::generate());
    let input = PersonInput::default();
    input.stamp(runtime.running_for, b"y\r");
    assert_eq!(
        readiness_of(AgentStatus::WaitingForInput, runtime, &input),
        Readiness::Busy
    );
}

#[test]
fn office_text_that_waits_for_the_person_keeps_the_member_busy() {
    let runtime = RecordingRuntime::idle(AgentId::generate());
    let input = PersonInput::default();
    input.office_text_left(runtime.running_for, RUN);
    assert_eq!(
        readiness_of(AgentStatus::WaitingForInput, runtime, &input),
        Readiness::Busy
    );
}

/// The readiness for a task directive, as `readiness_of` is for a plain one.
fn task_readiness_of(
    status: AgentStatus,
    runtime: RecordingRuntime,
    input: &PersonInput,
) -> Readiness {
    let agent_id = runtime.running_for;
    let store = Arc::new(OneAgent(agent_with_status(agent_id, "Ana", status)));
    DirectiveTargetBridge::new(store, Arc::new(runtime), input.clone())
        .readiness_for_task(agent_id)
        .expect("readable store")
}

#[test]
fn a_waiting_startup_prompt_holds_a_plain_directive_but_not_a_task() {
    let agent_id = AgentId::generate();
    let input = PersonInput::default();
    input.office_text_left(agent_id, RUN);
    let plain = readiness_of(
        AgentStatus::WaitingForInput,
        RecordingRuntime::idle(agent_id),
        &input,
    );
    let task = task_readiness_of(
        AgentStatus::WaitingForInput,
        RecordingRuntime::idle(agent_id),
        &input,
    );
    assert_eq!((plain, task), (Readiness::Busy, Readiness::Ready));
}

/// A click or a window switch sends a focus report, which is no key of the
/// person, so a task still joins its own startup prompt after it.
#[test]
fn a_focus_report_before_or_after_the_startup_prompt_keeps_a_task_able_to_join_it() {
    const FOCUS_REPORT: &[u8] = b"\x1b[I";
    for is_report_first in [true, false] {
        let agent_id = AgentId::generate();
        let input = input_with_no_pause();
        if is_report_first {
            input.stamp(agent_id, FOCUS_REPORT);
        }
        input.office_text_left(agent_id, RUN);
        if !is_report_first {
            input.stamp(agent_id, FOCUS_REPORT);
        }
        let plain = readiness_of(
            AgentStatus::WaitingForInput,
            RecordingRuntime::idle(agent_id),
            &input,
        );
        let task = task_readiness_of(
            AgentStatus::WaitingForInput,
            RecordingRuntime::idle(agent_id),
            &input,
        );
        assert_eq!(
            (plain, task),
            (Readiness::Busy, Readiness::Ready),
            "report first: {is_report_first}"
        );
    }
}

#[test]
fn after_a_persons_input_a_task_waits_out_the_typing_pause() {
    let agent_id = AgentId::generate();
    let input = PersonInput::default();
    input.office_text_left(agent_id, RUN);
    input.stamp(agent_id, b"y\r");
    let task = task_readiness_of(
        AgentStatus::WaitingForInput,
        RecordingRuntime::idle(agent_id),
        &input,
    );
    assert_eq!(task, Readiness::Busy);
}

#[test]
fn a_task_still_needs_the_member_to_wait_for_input() {
    let agent_id = AgentId::generate();
    let input = PersonInput::default();
    input.office_text_left(agent_id, RUN);
    let task = task_readiness_of(
        AgentStatus::Working,
        RecordingRuntime::idle(agent_id),
        &input,
    );
    assert_eq!(task, Readiness::Busy);
}

#[test]
fn a_store_failure_in_readiness_is_the_error() {
    let bridge = target_bridge(Arc::new(BrokenStore));
    assert!(bridge.readiness(AgentId::generate()).is_err());
}

#[test]
fn the_writer_pastes_the_text_and_presses_enter_once_it_shows() {
    let agent_id = AgentId::generate();
    let runtime = Arc::new(RecordingRuntime::idle(agent_id));
    let writer = DirectiveWriterBridge::new(runtime.clone(), PersonInput::default());

    assert_eq!(writer.deliver(agent_id, "ship it"), Ok(Delivery::Submitted));

    assert_eq!(*locked(&runtime.pasted), ["ship it"]);
    assert_eq!(*locked(&runtime.written), [(agent_id, b"\r".to_vec())]);
}

/// `gemini` takes an Enter within 40 ms after a paste for a line break.
#[test]
fn the_enter_is_no_part_of_the_paste() {
    const PASTE_WINDOW: Duration = Duration::from_millis(40);
    let agent_id = AgentId::generate();
    let runtime = Arc::new(RecordingRuntime::idle(agent_id));
    let writer = DirectiveWriterBridge::new(runtime.clone(), PersonInput::default());

    let started = Instant::now();
    assert_eq!(writer.deliver(agent_id, "ship it"), Ok(Delivery::Submitted));

    assert!(started.elapsed() > PASTE_WINDOW);
}

#[test]
fn a_text_that_does_not_show_gets_no_enter_and_holds_the_next_directives() {
    let agent_id = AgentId::generate();
    let runtime = Arc::new(RecordingRuntime::showing(
        agent_id,
        &["Pick one", "  Apples", "  Pears"],
        false,
    ));
    let input = PersonInput::default();
    let writer = DirectiveWriterBridge {
        runtime: runtime.clone(),
        person_input: input.clone(),
        input_line_wait: Duration::from_millis(60),
        enter_pause: Duration::ZERO,
    };

    assert_eq!(
        writer.deliver(agent_id, "ship it"),
        Ok(Delivery::Unsubmitted)
    );

    assert_eq!(*locked(&runtime.pasted), ["ship it"]);
    assert!(locked(&runtime.written).is_empty());
    assert!(input.holds_directives(agent_id, Some(RUN)));
}

/// The text stands at the line, so the next one would join it.
#[test]
fn a_typing_that_panics_behind_its_paste_holds_the_next_text() {
    let agent_id = AgentId::generate();
    let runtime = Arc::new(RecordingRuntime::idle(agent_id));
    *locked(&runtime.breaks_after_paste) = true;
    let input = PersonInput::default();
    let writer = DirectiveWriterBridge::new(runtime.clone(), input.clone());

    let line = writer.hold_line(agent_id, false).expect("a free line");
    assert_eq!(
        writer.deliver(agent_id, "ship it"),
        Ok(Delivery::Unsubmitted)
    );
    drop(line);

    assert_eq!(*locked(&runtime.pasted), ["ship it"]);
    assert!(locked(&runtime.written).is_empty());
    assert!(input.holds_directives(agent_id, Some(RUN)));
    assert!(writer.hold_line(agent_id, false).is_none());
}

#[test]
fn a_control_character_in_a_refused_text_is_escaped_in_the_journal() {
    let sender = AgentId::generate();
    let target = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.record(sender, target, "bell \u{7} inside", Some("refused"));

    // A refusal is written for the target and for the sender;
    // both entries carry the escaped text.
    let entries = recorder.entries();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[1].failure, entries[0].failure);
    assert_eq!(entries[0].actor, kernel::Actor::Agent(sender));
    assert_eq!(entries[0].agent_id, target);
    assert_eq!(entries[0].action, AgentAction::Directive);
    assert_eq!(
        entries[0].failure.as_deref(),
        Some("refused: bell \\u0007 inside")
    );
}

#[test]
fn a_refusal_is_recorded_for_the_target_and_for_the_sender() {
    let sender = AgentId::generate();
    let target = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.record(sender, target, "text", Some("refused"));

    let entries = recorder.entries();
    let recorded_for: Vec<AgentId> = entries.iter().map(|entry| entry.agent_id).collect();
    assert_eq!(recorded_for, vec![target, sender]);
    for entry in &entries {
        assert_eq!(entry.actor, kernel::Actor::Agent(sender));
        assert_eq!(entry.action, AgentAction::Directive);
        assert_eq!(entry.failure.as_deref(), Some("refused: text"));
    }
}

#[test]
fn a_refusal_where_sender_and_target_are_one_agent_is_recorded_once() {
    let agent = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.record(agent, agent, "text", Some("refused"));

    assert_eq!(recorder.entries().len(), 1);
}

#[test]
fn an_accepted_directive_is_recorded_for_the_target_only() {
    let sender = AgentId::generate();
    let target = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.record(sender, target, "text", None);

    let entries = recorder.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].agent_id, target);
}

#[test]
fn a_nine_thousand_character_text_is_capped_at_the_bound_with_a_hash() {
    let sender = AgentId::generate();
    let target = AgentId::generate();
    let text = "a".repeat(9000);
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.record(sender, target, &text, Some("too long"));

    let entries = recorder.entries();
    let stored = entries[0]
        .failure
        .as_deref()
        .expect("the refusal is journaled with its text");
    // The whole failure text, reason included, is one capped unit.
    assert_eq!(stored.chars().count(), JOURNAL_MAX_CHARS);
    assert!(stored.contains('…'));
    // The hash is over the whole escaped failure text, reason included.
    let full = format!("too long: {text}");
    assert!(stored.ends_with(&text_hash(&full)), "{stored}");
    // The prefix is the escaped whole text's head, reason first.
    assert!(stored.starts_with(&format!(
        "too long: {}",
        "a".repeat(JOURNAL_MAX_CHARS - 1 - HASH_HEX_CHARS - 10)
    )));
}

#[test]
fn a_text_within_the_bound_is_journaled_whole() {
    let sender = AgentId::generate();
    let target = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.record(sender, target, "plain text", None);

    let entry = &recorder.entries()[0];
    assert_eq!(entry.failure, None);
    assert_eq!(entry.action, AgentAction::Directive);
}

#[test]
fn a_gateway_refusal_journals_the_caller_as_actor_and_agent() {
    let caller = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.refused(caller, "an agent may only act within its subtree");

    let entry = &recorder.entries()[0];
    assert_eq!(entry.actor, kernel::Actor::Agent(caller));
    assert_eq!(entry.agent_id, caller);
    assert_eq!(entry.action, AgentAction::Refused);
    assert_eq!(
        entry.failure.as_deref(),
        Some("an agent may only act within its subtree")
    );
}

#[test]
fn a_control_character_in_a_gateway_refusal_is_escaped_in_the_journal() {
    let caller = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    journal.refused(caller, "bad field \u{7} here");

    let entry = &recorder.entries()[0];
    assert_eq!(entry.action, AgentAction::Refused);
    assert_eq!(
        entry.failure.as_deref(),
        Some("bad field \\u0007 here"),
        "the reason travels the same escape as a refused attempt"
    );
}

#[test]
fn a_gateway_refusal_over_the_bound_is_capped_with_a_hash() {
    let caller = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);
    let reason = format!(
        "directive.send does not take the field {}",
        "k".repeat(9000)
    );

    journal.refused(caller, &reason);

    let stored = recorder.entries()[0]
        .failure
        .clone()
        .expect("the refusal is journaled");
    // The whole reason, however hostile, is one capped unit at the record's
    // own bound, the same as a refused attempt.
    assert_eq!(stored.chars().count(), JOURNAL_MAX_CHARS);
    assert!(stored.contains('…'));
    assert!(stored.ends_with(&text_hash(&escape_control_characters(&reason))));
}

#[test]
fn a_journal_write_failure_is_an_alert_and_not_a_panic() {
    struct FailingRecorder;
    impl ActionRecorder for FailingRecorder {
        fn record(&self, _entry: &AgentActionEntry) -> Result<(), PortError> {
            Err(PortError::Storage {
                message: "disk full".to_owned(),
                is_disk_failure: true,
            })
        }
    }

    let sender = AgentId::generate();
    let target = AgentId::generate();
    let journal = DirectiveJournalBridge::new(
        ActionJournal::new(Arc::new(FailingRecorder), Arc::new(SystemClock)),
        StorageAlerts::new(test_log()),
    );

    // The bridge owns the failure: the record write failing must not turn a
    // refusal into a panic of the request thread.
    journal.record(sender, target, "text", Some("refused"));
}

#[test]
fn a_refusal_of_an_empty_text_keeps_the_colon_in_the_journal() {
    let sender = AgentId::generate();
    let target = AgentId::generate();
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    // The use case refused an empty directive: the record shows the reason
    // and the empty text it refused, so the audit sees what was sent (r2
    // LOW: the colon went missing and read as a reason without a text).
    journal.record(sender, target, "", Some("text must not be empty"));

    let entry = &recorder.entries()[0];
    assert_eq!(
        entry.failure.as_deref(),
        Some("text must not be empty: "),
        "{entry:?}"
    );
}

/// A store that keeps only the task text it is given.
#[derive(Default)]
struct TaskKeeper(Mutex<Option<TaskText>>);

impl AgentStore for TaskKeeper {
    fn insert(&self, _agent: &Agent) -> Result<(), PortError> {
        Ok(())
    }

    fn find(&self, _id: AgentId) -> Result<Option<Agent>, PortError> {
        Ok(None)
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        Ok(Vec::new())
    }

    fn update_status(&self, _id: AgentId, _status: AgentStatus) -> Result<(), PortError> {
        Ok(())
    }

    fn update_task(&self, _id: AgentId, task: Option<&TaskText>) -> Result<(), PortError> {
        *locked(&self.0) = task.cloned();
        Ok(())
    }

    fn update_temp_objective(
        &self,
        _id: AgentId,
        _objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        Ok(())
    }

    fn delete(&self, _id: AgentId) -> Result<(), PortError> {
        Ok(())
    }
}

#[test]
fn a_received_directive_becomes_the_task_text_and_is_published() {
    let target = AgentId::generate();
    let store = Arc::new(TaskKeeper::default());
    let events = EventHub::new();
    let mut subscriber = events.subscribe();
    let bridge = DirectiveReceiptBridge::new(
        store.clone(),
        events,
        StorageAlerts::new(test_log()),
        TaskOrder::default(),
    );

    bridge.received(target, "Fix the login test");

    let task = locked(&store.0).clone().expect("task kept");
    assert_eq!(task.text(), "Fix the login test");
    assert_eq!(task.source(), TaskSource::Directive);
    let frame: serde_json::Value =
        serde_json::from_str(&subscriber.try_recv().expect("event")).expect("json");
    assert_eq!(frame["type"], "agent.task");
    assert_eq!(frame["agent_id"], target.to_string());
    assert_eq!(frame["task"]["text"], "Fix the login test");
    assert_eq!(frame["task"]["source"], "directive");
}

#[test]
fn a_failed_task_store_is_an_alert_and_publishes_nothing() {
    let events = EventHub::new();
    let mut subscriber = events.subscribe();
    let alerts = StorageAlerts::new(test_log());
    let mut alert_feed = alerts.subscribe();
    let bridge =
        DirectiveReceiptBridge::new(Arc::new(BrokenStore), events, alerts, TaskOrder::default());

    bridge.received(AgentId::generate(), "Fix the login test");

    assert!(subscriber.try_recv().is_err());
    let alert = alert_feed.try_recv().expect("alert");
    assert!(alert.message.contains("the agent store cannot be written"));
}

/// A member of an exact session whose reports say `kinds`.
fn readiness_after_reports(kinds: &[crate::server::HookEventKind]) -> Readiness {
    use crate::bridges::HookSessions;
    use crate::server::HookReport;
    use terminal_application::common::models::RunId;

    let runtime = RecordingRuntime::idle(AgentId::generate());
    let agent_id = runtime.running_for;
    let hooks = HookSessions::default();
    hooks.session_started(agent_id, Some(RunId(1)), None);
    for kind in kinds {
        let _ = hooks.apply_report(
            &HookReport {
                agent_id,
                session: "s".to_owned(),
                kind: *kind,
                from_helper: false,
                session_title: None,
            },
            RunId(1),
        );
    }
    let store = Arc::new(OneAgent(agent_with_status(
        agent_id,
        "Ana",
        AgentStatus::WaitingForInput,
    )));
    DirectiveTargetBridge::new(store, Arc::new(runtime), PersonInput::default())
        .with_hook_sessions(hooks)
        .readiness(agent_id)
        .expect("readable store")
}

#[test]
fn a_permission_ask_or_a_compaction_keeps_a_directive_in_its_queue() {
    use crate::server::HookEventKind::{
        CompactionEnded, CompactionStarted, PermissionAsked, TurnStarted, TurnStopped,
    };
    assert_eq!(
        readiness_after_reports(&[TurnStarted, PermissionAsked]),
        Readiness::Busy
    );
    assert_eq!(
        readiness_after_reports(&[CompactionStarted]),
        Readiness::Busy
    );
    assert_eq!(
        readiness_after_reports(&[TurnStarted, TurnStopped]),
        Readiness::Ready
    );
    assert_eq!(
        readiness_after_reports(&[CompactionStarted, CompactionEnded]),
        Readiness::Ready
    );
}

/// The reports of an exact session of `agent_id`.
fn hooks_after(agent_id: AgentId, kinds: &[crate::server::HookEventKind]) -> HookSessions {
    use crate::server::HookReport;

    let hooks = HookSessions::default();
    hooks.session_started(agent_id, Some(RUN), None);
    for kind in kinds {
        let _ = hooks.apply_report(
            &HookReport {
                agent_id,
                session: "s".to_owned(),
                kind: *kind,
                from_helper: false,
                session_title: None,
            },
            RUN,
        );
    }
    hooks
}

/// What holds the stored agent `agent_id`, with the screen of `runtime`.
fn wait_cause_of(
    status: AgentStatus,
    agent_id: AgentId,
    runtime: RecordingRuntime,
    input: &PersonInput,
    hooks: HookSessions,
    for_task: bool,
) -> WaitCause {
    let store = Arc::new(OneAgent(agent_with_status(agent_id, "Ana", status)));
    DirectiveTargetBridge::new(store, Arc::new(runtime), input.clone())
        .with_hook_sessions(hooks)
        .wait_cause(agent_id, for_task)
        .expect("readable store")
}

/// The cause of an agent that waits for input on a clear screen, with the
/// person input and the reports given.
fn idle_wait_cause(input: &PersonInput, kinds: &[crate::server::HookEventKind]) -> WaitCause {
    let agent_id = AgentId::generate();
    wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        RecordingRuntime::idle(agent_id),
        input,
        hooks_after(agent_id, kinds),
        false,
    )
}

fn question_runtime(agent_id: AgentId) -> RecordingRuntime {
    RecordingRuntime::showing(
        agent_id,
        &["Run this command?", "❯ 1. Yes", "  2. No"],
        false,
    )
}

/// An input whose typing pause is over at once, so only an unsent draft holds.
fn input_with_no_pause() -> PersonInput {
    let input = PersonInput::default();
    input.set_typing_pause(Duration::ZERO);
    input
}

#[test]
fn a_starting_agent_is_not_running_but_its_queue_is_not_drained() {
    let agent_id = AgentId::generate();
    let cause = wait_cause_of(
        AgentStatus::Starting,
        agent_id,
        RecordingRuntime::idle(agent_id),
        &PersonInput::default(),
        HookSessions::default(),
        false,
    );
    assert_eq!(
        cause,
        WaitCause::NotRunning {
            status_word: "starting".to_owned(),
            drains: false
        }
    );
    assert_eq!(cause.code(), "not_running");
    assert_eq!(cause.readiness(), Readiness::Busy);
}

#[test]
fn a_stopped_or_missing_agent_is_not_running_and_drains_the_queue() {
    for status in [AgentStatus::Stopped, AgentStatus::Exited] {
        let agent_id = AgentId::generate();
        let cause = wait_cause_of(
            status,
            agent_id,
            RecordingRuntime::idle(agent_id),
            &PersonInput::default(),
            HookSessions::default(),
            false,
        );
        assert_eq!(
            cause,
            WaitCause::NotRunning {
                status_word: status.as_str().to_owned(),
                drains: true
            }
        );
        assert_eq!(cause.readiness(), Readiness::Gone);
    }
    let missing = target_bridge(Arc::new(OneAgent(agent_with_status(
        AgentId::generate(),
        "Ana",
        AgentStatus::WaitingForInput,
    ))))
    .wait_cause(AgentId::generate(), false);
    assert_eq!(
        missing,
        Ok(WaitCause::NotRunning {
            status_word: "stopped".to_owned(),
            drains: true
        })
    );
}

#[test]
fn a_working_agent_works_on_a_turn() {
    let agent_id = AgentId::generate();
    let cause = wait_cause_of(
        AgentStatus::Working,
        agent_id,
        RecordingRuntime::idle(agent_id),
        &PersonInput::default(),
        HookSessions::default(),
        false,
    );
    assert_eq!(
        (cause.code(), cause.readiness()),
        ("working_on_turn", Readiness::Busy)
    );
}

#[test]
fn a_person_who_typed_within_the_pause_is_the_cause() {
    let input = PersonInput::default();
    input.stamp(AgentId::generate(), b"y\r");
    let agent_id = AgentId::generate();
    input.stamp(agent_id, b"y\r");
    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        RecordingRuntime::idle(agent_id),
        &input,
        HookSessions::default(),
        false,
    );
    assert_eq!(cause, WaitCause::PersonTyped);
    assert_eq!(cause.code(), "person_typed");
}

#[test]
fn an_unsent_draft_after_the_pause_is_the_cause() {
    let agent_id = AgentId::generate();
    let input = input_with_no_pause();
    input.stamp(agent_id, b"hel");
    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        RecordingRuntime::idle(agent_id),
        &input,
        HookSessions::default(),
        false,
    );
    assert_eq!(cause, WaitCause::UnsentPersonText);
    assert_eq!(cause.code(), "unsent_person_text");
}

#[test]
fn office_text_that_waits_is_the_cause_and_a_task_ignores_a_startup_prompt() {
    let agent_id = AgentId::generate();
    let input = input_with_no_pause();
    input.office_text_left(agent_id, RUN);
    let ask = |for_task| {
        wait_cause_of(
            AgentStatus::WaitingForInput,
            agent_id,
            RecordingRuntime::idle(agent_id),
            &input,
            HookSessions::default(),
            for_task,
        )
    };
    assert_eq!(ask(false), WaitCause::PendingOfficeText);
    assert_eq!(ask(false).code(), "pending_office_text");
    assert_eq!(ask(true), WaitCause::Ready);
}

#[test]
fn a_question_on_the_screen_is_the_cause() {
    let agent_id = AgentId::generate();
    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        question_runtime(agent_id),
        &PersonInput::default(),
        HookSessions::default(),
        false,
    );
    assert_eq!(cause, WaitCause::QuestionOnScreen);
    assert_eq!(cause.code(), "question_on_screen");
}

/// What holds an idle agent that runs `command` and shows `rows`, whose
/// program wrote nothing for `quiet_for`.
fn start_screen_cause(command: &str, rows: &[&str], quiet_for: Duration) -> WaitCause {
    let agent_id = AgentId::generate();
    let mut agent = agent_with_status(agent_id, "Ana", AgentStatus::WaitingForInput);
    agent.command = AgentCommand::parse(command).expect("command");
    let mut runtime = RecordingRuntime::showing(agent_id, rows, false);
    runtime.quiet_for = Some(quiet_for);
    DirectiveTargetBridge::new(
        Arc::new(OneAgent(agent)),
        Arc::new(runtime),
        PersonInput::default(),
    )
    .wait_cause(agent_id, false)
    .expect("readable store")
}

#[test]
fn an_opencode_agent_gets_no_text_until_its_start_screen_names_a_settled_model() {
    let long_quiet = Duration::from_secs(60);
    let loading = ["┃  Ask anything… \"Fix a TODO\"", "┃", "┃", "╹▀▀▀"];
    let named = [
        "┃  Ask anything… \"Fix a TODO\"",
        "┃",
        "┃  Build · Some Model Some Provider",
        "╹▀▀▀",
    ];
    let starting = WaitCause::NotRunning {
        status_word: "starting".to_owned(),
        drains: false,
    };

    assert_eq!(
        start_screen_cause("opencode --model p/m", &loading, long_quiet),
        starting
    );
    assert_eq!(
        start_screen_cause("opencode", &named, Duration::from_secs(1)),
        starting
    );
    assert_eq!(
        start_screen_cause("opencode", &named, long_quiet),
        WaitCause::Ready
    );
    assert_eq!(
        start_screen_cause("fake-cli", &loading, long_quiet),
        WaitCause::Ready
    );
}

/// Hook sessions with one program status run of the agent, whose question
/// hold a lag opened.
fn hooks_after_a_lag(agent_id: AgentId) -> HookSessions {
    let hooks = HookSessions::default();
    hooks.session_started_on(
        agent_id,
        Some(RUN),
        SessionStart {
            channel: StatusChannel::ProgramStatus,
            reason: None,
            note: None,
        },
    );
    hooks.open_question_holds_of_program_status_runs(std::time::Instant::now());
    hooks
}

#[test]
fn a_hold_that_a_lag_opened_ends_on_a_screen_with_no_question() {
    let agent_id = AgentId::generate();
    let hooks = hooks_after_a_lag(agent_id);

    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        RecordingRuntime::idle(agent_id),
        &PersonInput::default(),
        hooks.clone(),
        false,
    );

    assert_eq!(cause, WaitCause::Ready);
    assert!(!hooks.question_hold_open(agent_id));
}

#[test]
fn a_hold_that_a_lag_opened_stays_while_a_question_shows() {
    let agent_id = AgentId::generate();
    let hooks = hooks_after_a_lag(agent_id);

    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        question_runtime(agent_id),
        &PersonInput::default(),
        hooks.clone(),
        false,
    );

    assert_eq!(cause, WaitCause::QuestionOnScreen);
    assert!(hooks.question_hold_open(agent_id));
}

#[test]
fn a_screen_that_cannot_be_read_is_a_question_on_the_screen() {
    let agent_id = AgentId::generate();
    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        RecordingRuntime::idle(AgentId::generate()),
        &PersonInput::default(),
        HookSessions::default(),
        false,
    );
    assert_eq!(cause, WaitCause::QuestionOnScreen);
}

#[test]
fn an_open_permission_ask_is_the_cause() {
    use crate::server::HookEventKind::{PermissionAsked, TurnStarted};
    let cause = idle_wait_cause(&PersonInput::default(), &[TurnStarted, PermissionAsked]);
    assert_eq!(cause, WaitCause::PermissionAskOpen);
    assert_eq!(cause.code(), "permission_ask_open");
}

#[test]
fn a_running_compaction_is_the_cause() {
    use crate::server::HookEventKind::CompactionStarted;
    let cause = idle_wait_cause(&PersonInput::default(), &[CompactionStarted]);
    assert_eq!(cause, WaitCause::CompactionRuns);
    assert_eq!(cause.code(), "compaction_runs");
}

#[test]
fn an_agent_with_no_condition_is_ready() {
    let cause = idle_wait_cause(&PersonInput::default(), &[]);
    assert_eq!(
        (cause.code(), cause.readiness()),
        ("ready", Readiness::Ready)
    );
}

#[test]
fn of_two_failing_conditions_the_earlier_cause_shows() {
    use crate::server::HookEventKind::{CompactionStarted, PermissionAsked, TurnStarted};
    let agent_id = AgentId::generate();

    let working_and_typed = PersonInput::default();
    working_and_typed.stamp(agent_id, b"y\r");
    let cause = wait_cause_of(
        AgentStatus::Working,
        agent_id,
        RecordingRuntime::idle(agent_id),
        &working_and_typed,
        HookSessions::default(),
        false,
    );
    assert_eq!(cause, WaitCause::WorkingOnTurn);

    let typed_and_question = PersonInput::default();
    typed_and_question.stamp(agent_id, b"y\r");
    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        question_runtime(agent_id),
        &typed_and_question,
        HookSessions::default(),
        false,
    );
    assert_eq!(cause, WaitCause::PersonTyped);

    let unsent_and_office_text = input_with_no_pause();
    unsent_and_office_text.stamp(agent_id, b"hel");
    unsent_and_office_text.office_text_left(agent_id, RUN);
    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        RecordingRuntime::idle(agent_id),
        &unsent_and_office_text,
        HookSessions::default(),
        false,
    );
    assert_eq!(cause, WaitCause::UnsentPersonText);

    let cause = wait_cause_of(
        AgentStatus::WaitingForInput,
        agent_id,
        question_runtime(agent_id),
        &PersonInput::default(),
        hooks_after(agent_id, &[TurnStarted, PermissionAsked]),
        false,
    );
    assert_eq!(cause, WaitCause::QuestionOnScreen);

    let cause = idle_wait_cause(
        &PersonInput::default(),
        &[CompactionStarted, PermissionAsked],
    );
    assert_eq!(cause, WaitCause::PermissionAskOpen);
}

const SENDER: u128 = 11;
const TARGET: u128 = 12;
const SCHEDULE: u128 = 0x0123_4567_89ab_cdef_0123_4567_89ab_cdef;

fn entry_of(origin: Origin, sender: Sender, text: &str) -> WaitingDirective {
    let at = Timestamp::from_unix_millis(1_700_000_000_000);
    WaitingDirective {
        entry_id: EntryId::generate(),
        version: 1,
        sender,
        sender_name: "Nightly".to_owned(),
        target: AgentId::from_u128(TARGET),
        text: text.to_owned(),
        counted: Duration::ZERO,
        count_from: Some(at),
        kept_since: None,
        accepted_wall: at,
        origin,
        from_temp: false,
        typing_begun: false,
    }
}

fn from_agent() -> Sender {
    Sender::Agent(AgentId::from_u128(SENDER))
}

fn task_directive(task_id: &str) -> Origin {
    Origin::TaskDirective(QueuedTask {
        task_id: task_id.to_owned(),
        name: "fix login".to_owned(),
        delivery_id: "delivery-1".to_owned(),
    })
}

fn scheduled(objective: bool) -> WaitingDirective {
    entry_of(
        Origin::Scheduled {
            run_id: 5,
            objective,
        },
        Sender::Schedule(ScheduleId::from_u128(SCHEDULE)),
        "nightly check",
    )
}

fn answer_entry() -> WaitingDirective {
    entry_of(
        Origin::Answer(AnswerEntry {
            quoted: None,
            session: "session-1".to_owned(),
            item_state: AnswerItemState {
                report_id: None,
                event_id: "event-1".to_owned(),
            },
        }),
        Sender::Person,
        "use option B",
    )
}

#[test]
fn the_writer_types_an_answer_as_its_heading_and_text_in_one_paste() {
    let agent_id = AgentId::from_u128(TARGET);
    let runtime = Arc::new(RecordingRuntime::idle(agent_id));
    let writer = DirectiveWriterBridge::new(runtime.clone(), PersonInput::default());

    assert_eq!(
        writer.deliver_answer(&answer_entry()),
        Ok(Delivery::Submitted)
    );

    assert_eq!(
        *locked(&runtime.pasted),
        ["[answer from the person] use option B"]
    );
    assert_eq!(*locked(&runtime.written), [(agent_id, b"\r".to_vec())]);
}

#[test]
fn an_edited_answer_is_recorded_with_the_kind_label_answer() {
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);
    let entry = answer_entry();

    journal.record_by_person(
        &entry,
        PersonChange::Edited {
            old: "use option A".to_owned(),
            new: "use option B".to_owned(),
        },
    );

    let records = recorder.entries();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].action, AgentAction::EntryEdited);
    assert_eq!(records[0].actor, Actor::User);
    assert_eq!(
        records[0].detail.as_deref(),
        Some("edited by the person: answer from \"use option A\" to \"use option B\"")
    );
}

#[test]
fn the_record_targets_follow_the_table_of_each_entry_kind() {
    let sender = AgentId::from_u128(SENDER);
    let target = AgentId::from_u128(TARGET);
    let report = Origin::Report {
        text: "done: built".to_owned(),
        kind: ReportKind::Done,
    };
    let end_notice = Origin::EndNotice {
        text: "[temp ended]".to_owned(),
    };
    let rows = [
        (
            entry_of(Origin::Directive, from_agent(), "t"),
            vec![sender, target],
        ),
        (
            entry_of(task_directive("T-1"), from_agent(), "t"),
            vec![sender, target],
        ),
        (entry_of(report, from_agent(), "t"), vec![sender, target]),
        (entry_of(end_notice, from_agent(), "t"), vec![target]),
        (
            entry_of(
                Origin::Objective {
                    by: Actor::Agent(sender),
                },
                Sender::Agent(target),
                "t",
            ),
            vec![sender, target],
        ),
        (
            entry_of(
                Origin::Objective { by: Actor::User },
                Sender::Agent(target),
                "t",
            ),
            vec![target],
        ),
        (
            entry_of(
                Origin::Objective { by: Actor::Office },
                Sender::Agent(target),
                "t",
            ),
            vec![target],
        ),
        (scheduled(false), vec![target]),
        (scheduled(true), vec![target]),
        (answer_entry(), vec![target]),
    ];
    for (entry, targets) in rows {
        assert_eq!(entry_record_targets(&entry), targets, "{:?}", entry.origin);
    }
}

#[test]
fn a_sender_that_is_the_target_is_recorded_once() {
    let target = AgentId::from_u128(TARGET);
    let entry = entry_of(Origin::Directive, Sender::Agent(target), "t");

    assert_eq!(entry_record_targets(&entry), [target]);
}

#[test]
fn a_withdrawal_is_written_for_each_target_under_the_person() {
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);
    let entry = entry_of(Origin::Directive, from_agent(), "please deploy");

    journal.record_by_person(&entry, PersonChange::Withdrawn);

    let entries = recorder.entries();
    let written: Vec<_> = entries
        .iter()
        .map(|entry| {
            (
                entry.agent_id,
                entry.actor,
                entry.action,
                entry.failure.clone(),
            )
        })
        .collect();
    assert_eq!(
        written,
        [
            (
                AgentId::from_u128(SENDER),
                Actor::User,
                AgentAction::EntryWithdrawn,
                None
            ),
            (
                AgentId::from_u128(TARGET),
                Actor::User,
                AgentAction::EntryWithdrawn,
                None
            ),
        ]
    );
    for entry in entries {
        assert_eq!(
            entry.detail.as_deref(),
            Some("withdrawn by the person: directive \"please deploy\"")
        );
    }
}

#[test]
fn the_detail_names_the_kind_the_task_and_the_schedule() {
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);
    let report = Origin::Report {
        text: "question: which one".to_owned(),
        kind: ReportKind::Question,
    };
    let entries = [
        entry_of(task_directive("T-9"), from_agent(), "fix it"),
        entry_of(
            report,
            from_agent(),
            "[report from Ana: question] which one",
        ),
        entry_of(
            Origin::EndNotice {
                text: "[temp ended: Ana]".to_owned(),
            },
            from_agent(),
            "[temp ended: Ana]",
        ),
        entry_of(
            Origin::Objective { by: Actor::User },
            from_agent(),
            "build it",
        ),
        scheduled(false),
        scheduled(true),
    ];

    for entry in &entries {
        journal.record_by_person(entry, PersonChange::Withdrawn);
    }

    let details: Vec<_> = recorder
        .entries()
        .into_iter()
        .filter(|entry| entry.agent_id == AgentId::from_u128(TARGET))
        .map(|entry| entry.detail.expect("detail"))
        .collect();
    assert_eq!(
        details,
        [
            "task T-9: withdrawn by the person: task directive \"fix it\"",
            "withdrawn by the person: report (question) \"which one\"",
            "withdrawn by the person: end notice \"[temp ended: Ana]\"",
            "withdrawn by the person: temp objective \"build it\"",
            "withdrawn by the person: scheduled directive of schedule Nightly (01234567) \"nightly check\"",
            "withdrawn by the person: temp objective of schedule Nightly (01234567) \"nightly check\"",
        ]
    );
}

#[test]
fn a_withdrawn_text_of_8192_characters_stays_whole_beside_the_longest_words() {
    let long_text = "x".repeat(DIRECTIVE_MAX_CHARS);
    let long_schedule = Origin::Scheduled {
        run_id: 5,
        objective: false,
    };
    let mut entries = [
        entry_of(
            task_directive(&"T".repeat(TASK_ID_MAX_CHARS)),
            from_agent(),
            &long_text,
        ),
        entry_of(
            long_schedule,
            Sender::Schedule(ScheduleId::from_u128(SCHEDULE)),
            &long_text,
        ),
    ];
    entries[1].sender_name = "n".repeat(SCHEDULE_NAME_MAX_CHARS);

    for entry in &entries {
        let detail = withdrawn_detail(entry);
        assert!(detail.contains(&long_text), "the text is cut");
        assert!(!detail.contains('…'));
        let frame = detail.chars().count() - DIRECTIVE_MAX_CHARS;
        assert!(frame <= PERSON_CHANGE_FRAME_MAX_CHARS, "{frame}");
    }
}

#[test]
fn a_withdrawn_text_keeps_its_characters_but_no_control_character_reaches_the_record() {
    let entry = entry_of(Origin::Directive, from_agent(), "a\u{7}b");

    assert_eq!(
        withdrawn_detail(&entry),
        "withdrawn by the person: directive \"a\\u0007b\""
    );
}

fn edit_of(old: &str, new: &str) -> PersonChange {
    PersonChange::Edited {
        old: old.to_owned(),
        new: new.to_owned(),
    }
}

#[test]
fn an_edit_is_written_for_each_target_under_the_person_with_both_texts() {
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);
    let entry = entry_of(Origin::Directive, from_agent(), "please deploy now");

    journal.record_by_person(&entry, edit_of("please deploy", "please deploy now"));

    let entries = recorder.entries();
    let written: Vec<_> = entries
        .iter()
        .map(|entry| {
            (
                entry.agent_id,
                entry.actor,
                entry.action,
                entry.failure.clone(),
            )
        })
        .collect();
    assert_eq!(
        written,
        [
            (
                AgentId::from_u128(SENDER),
                Actor::User,
                AgentAction::EntryEdited,
                None
            ),
            (
                AgentId::from_u128(TARGET),
                Actor::User,
                AgentAction::EntryEdited,
                None
            ),
        ]
    );
    for entry in entries {
        assert_eq!(
            entry.detail.as_deref(),
            Some("edited by the person: directive from \"please deploy\" to \"please deploy now\"")
        );
    }
}

#[test]
fn an_edit_of_a_scheduled_entry_is_written_to_the_target_with_the_schedule_named() {
    let recorder = Arc::new(RecordingRecorder::default());
    let journal = journal_of(&recorder);

    for objective in [false, true] {
        journal.record_by_person(&scheduled(objective), edit_of("old", "new"));
    }

    let written: Vec<_> = recorder
        .entries()
        .into_iter()
        .map(|entry| (entry.agent_id, entry.actor, entry.detail.expect("detail")))
        .collect();
    let target = AgentId::from_u128(TARGET);
    assert_eq!(
        written,
        [
            (
                target,
                Actor::User,
                "edited by the person: scheduled directive of schedule Nightly (01234567) from \"old\" to \"new\"".to_owned()
            ),
            (
                target,
                Actor::User,
                "edited by the person: temp objective of schedule Nightly (01234567) from \"old\" to \"new\"".to_owned()
            ),
        ]
    );
}

#[test]
fn the_edit_detail_names_the_task_and_the_temp_objective() {
    let task = entry_of(task_directive("T-9"), from_agent(), "fix it now");
    let objective = entry_of(
        Origin::Objective { by: Actor::User },
        from_agent(),
        "build it now",
    );

    assert_eq!(
        edited_detail(&task, "fix it", "fix it now"),
        "task T-9: edited by the person: task directive from \"fix it\" to \"fix it now\""
    );
    assert_eq!(
        edited_detail(&objective, "build it", "build it now"),
        "edited by the person: temp objective from \"build it\" to \"build it now\""
    );
}

#[test]
fn two_edited_texts_of_8192_characters_stay_whole_beside_the_longest_words() {
    let old = "o".repeat(DIRECTIVE_MAX_CHARS);
    let new = "n".repeat(DIRECTIVE_MAX_CHARS);
    let mut scheduled_entry = scheduled(false);
    scheduled_entry.sender_name = "n".repeat(SCHEDULE_NAME_MAX_CHARS);
    let entries = [
        entry_of(
            task_directive(&"T".repeat(TASK_ID_MAX_CHARS)),
            from_agent(),
            &new,
        ),
        scheduled_entry,
    ];

    for entry in &entries {
        let detail = edited_detail(entry, &old, &new);
        assert!(
            detail.contains(&old) && detail.contains(&new),
            "a text is cut"
        );
        assert!(!detail.contains('…'));
        let frame = detail.chars().count() - 2 * DIRECTIVE_MAX_CHARS;
        assert!(frame <= PERSON_CHANGE_FRAME_MAX_CHARS, "{frame}");
    }
}

#[test]
fn an_edit_keeps_its_characters_but_no_control_character_reaches_the_record() {
    let entry = entry_of(Origin::Directive, from_agent(), "a");

    assert_eq!(
        edited_detail(&entry, "a\u{7}b", "c"),
        "edited by the person: directive from \"a\\u0007b\" to \"c\""
    );
}

/// An office store in memory with one temp in it, and the bridge over it.
struct TempOffice {
    agents: Arc<AgentRepository>,
    bridge: TempObjectiveBridge,
    events: EventHub,
    alerts: StorageAlerts,
    temp: AgentId,
    plain: AgentId,
}

impl TempOffice {
    fn new() -> Self {
        let mut connection = rusqlite::Connection::open_in_memory().expect("database");
        crate::bootstrap::run_migrations(
            &mut connection,
            LEDGER_TABLE,
            SCRIPTS,
            PRE_MIGRATION_CHECKS,
        )
        .expect("agent tables");
        connection
            .execute_batch("PRAGMA foreign_keys = OFF")
            .expect("pragma");
        let agents = Arc::new(AgentRepository::new(SharedConnection::new(connection)));
        let mut temp = agent_with_status(AgentId::generate(), "Temp", AgentStatus::Stopped);
        temp.temp = Some(TempMark {
            objective: Objective::new("build it").expect("objective"),
            creator: Actor::User,
            creator_label: None,
            creator_maker: None,
        });
        let plain = agent_with_status(AgentId::generate(), "Plain", AgentStatus::Stopped);
        for agent in [&temp, &plain] {
            AgentStore::insert(agents.as_ref(), agent).expect("agent");
        }
        let events = EventHub::new();
        let alerts = StorageAlerts::new(test_log());
        Self {
            bridge: TempObjectiveBridge::new(agents.clone(), events.clone(), alerts.clone()),
            agents,
            events,
            alerts,
            temp: temp.id,
            plain: plain.id,
        }
    }

    /// The objective that the temps view shows for `id`, as `temp.list` maps
    /// the stored agent.
    fn objective_in_temps_view(&self, id: AgentId) -> Option<String> {
        let agents = AgentStore::list(self.agents.as_ref()).expect("agents");
        let agent = agents.iter().find(|agent| agent.id == id)?;
        agent_json(agent)["temp"]["objective"]
            .as_str()
            .map(str::to_owned)
    }
}

#[test]
fn a_replaced_objective_shows_in_the_temps_view_and_publishes_agent_changed() {
    let office = TempOffice::new();
    let mut subscriber = office.events.subscribe();

    office.bridge.replace(office.temp, "build it better");

    assert_eq!(
        office.objective_in_temps_view(office.temp).as_deref(),
        Some("build it better")
    );
    let frame: serde_json::Value =
        serde_json::from_str(&subscriber.try_recv().expect("event")).expect("json");
    assert_eq!(frame["type"], "agent.changed");
    assert_eq!(frame["agent"]["id"], office.temp.to_string());
    assert_eq!(frame["agent"]["temp"]["objective"], "build it better");
}

#[test]
fn a_replaced_objective_of_an_agent_that_is_no_temp_is_an_alert_and_publishes_nothing() {
    let office = TempOffice::new();
    let mut subscriber = office.events.subscribe();
    let mut alert_feed = office.alerts.subscribe();

    office.bridge.replace(office.plain, "build it better");

    assert!(subscriber.try_recv().is_err());
    assert!(
        alert_feed
            .try_recv()
            .expect("alert")
            .message
            .contains("the temp objective failed")
    );
    assert_eq!(office.objective_in_temps_view(office.plain), None);
}

fn guarded_bridge(
    status: AgentStatus,
    agent_id: AgentId,
    guard: &ResumeGuard,
) -> DirectiveTargetBridge {
    let store = Arc::new(OneAgent(agent_with_status(agent_id, "Ana", status)));
    let runtime = Arc::new(RecordingRuntime::idle(agent_id));
    DirectiveTargetBridge::new(store, runtime, PersonInput::default())
        .with_resume_guard(guard.clone())
}

#[test]
fn an_interrupted_agent_keeps_its_entries_and_its_cause_never_drains() {
    let agent_id = AgentId::generate();
    let bridge = guarded_bridge(AgentStatus::Interrupted, agent_id, &ResumeGuard::default());

    assert_eq!(bridge.keeps_entries(agent_id), Ok(true));
    assert_eq!(bridge.runs(agent_id), Ok(false));
    let cause = bridge.wait_cause(agent_id, false).expect("readable");
    assert_eq!(
        cause,
        WaitCause::NotRunning {
            status_word: "interrupted".to_owned(),
            drains: false
        }
    );
    assert_eq!(cause.code(), "not_running");
    assert_eq!(bridge.readiness(agent_id), Ok(Readiness::Busy));
    assert_eq!(bridge.readiness_for_task(agent_id), Ok(Readiness::Busy));
}

#[test]
fn a_guarded_running_agent_lists_resume_check_and_does_not_run() {
    let agent_id = AgentId::generate();
    let guard = ResumeGuard::default();
    let token = guard.add(agent_id);
    for status in [AgentStatus::WaitingForInput, AgentStatus::Working] {
        let bridge = guarded_bridge(status, agent_id, &guard);

        assert_eq!(bridge.keeps_entries(agent_id), Ok(true));
        assert_eq!(bridge.runs(agent_id), Ok(false));
        let cause = bridge.wait_cause(agent_id, false).expect("readable");
        assert_eq!(cause, WaitCause::ResumeCheck);
        assert_eq!(cause.code(), "resume_check");
        assert_eq!(bridge.readiness(agent_id), Ok(Readiness::Busy));
    }

    drop(token);
    let bridge = guarded_bridge(AgentStatus::WaitingForInput, agent_id, &guard);
    assert_eq!(bridge.keeps_entries(agent_id), Ok(false));
    assert_eq!(bridge.runs(agent_id), Ok(true));
    assert_eq!(bridge.wait_cause(agent_id, false), Ok(WaitCause::Ready));
}

#[test]
fn a_guarded_agent_that_exited_inside_the_check_period_does_not_drain() {
    let agent_id = AgentId::generate();
    let guard = ResumeGuard::default();
    let _token = guard.add(agent_id);

    for status in [
        AgentStatus::Exited,
        AgentStatus::Failed,
        AgentStatus::Starting,
    ] {
        let bridge = guarded_bridge(status, agent_id, &guard);
        assert_eq!(
            bridge.readiness(agent_id),
            Ok(Readiness::Busy),
            "{status:?}"
        );
        assert_eq!(bridge.runs(agent_id), Ok(false));
    }
}

#[test]
fn a_missing_agent_keeps_nothing_runs_not_and_is_deleted() {
    let known = AgentId::generate();
    let guard = ResumeGuard::default();
    let missing = AgentId::generate();
    let _token = guard.add(missing);
    let bridge = guarded_bridge(AgentStatus::WaitingForInput, known, &guard);

    assert_eq!(bridge.keeps_entries(missing), Ok(false));
    assert_eq!(bridge.runs(missing), Ok(false));
    assert!(bridge.is_deleted(missing));
    assert!(!bridge.is_deleted(known));
    assert_eq!(bridge.readiness(missing), Ok(Readiness::Gone));
}

#[test]
fn a_stopped_or_working_agent_without_a_guard_keeps_nothing() {
    let agent_id = AgentId::generate();
    for status in [
        AgentStatus::Stopped,
        AgentStatus::Working,
        AgentStatus::WaitingForInput,
    ] {
        let bridge = guarded_bridge(status, agent_id, &ResumeGuard::default());
        assert_eq!(bridge.keeps_entries(agent_id), Ok(false), "{status:?}");
    }
    let bridge = guarded_bridge(AgentStatus::Working, agent_id, &ResumeGuard::default());
    assert_eq!(bridge.runs(agent_id), Ok(true));
}

/// One record entry as the table below names it: agent, actor, action.
type RecordedAt = (AgentId, Actor, AgentAction);

/// The kinds of entry with the agents and the actor that each shows in, as
/// contracts section 3 and 0058 contracts section 5 name them.
fn kept_record_rows() -> Vec<(WaitingDirective, Vec<RecordedAt>)> {
    let sender = AgentId::from_u128(SENDER);
    let target = AgentId::from_u128(TARGET);
    let schedule = Actor::Schedule(ScheduleId::from_u128(SCHEDULE));
    let office = |agents: &[AgentId], action: AgentAction| {
        agents
            .iter()
            .map(|agent| (*agent, Actor::Office, action))
            .collect::<Vec<_>>()
    };
    let report = Origin::Report {
        text: "done: built".to_owned(),
        kind: ReportKind::Done,
    };
    let end_notice = Origin::EndNotice {
        text: "[temp ended]".to_owned(),
    };
    vec![
        (
            entry_of(Origin::Directive, from_agent(), "t"),
            office(&[sender, target], AgentAction::Directive),
        ),
        (
            entry_of(task_directive("T-1"), from_agent(), "t"),
            office(&[sender, target], AgentAction::Directive),
        ),
        (
            entry_of(
                Origin::Objective {
                    by: Actor::Agent(sender),
                },
                Sender::Agent(target),
                "t",
            ),
            office(&[sender, target], AgentAction::Directive),
        ),
        (
            entry_of(
                Origin::Objective { by: Actor::User },
                Sender::Agent(target),
                "t",
            ),
            office(&[target], AgentAction::Directive),
        ),
        (
            entry_of(report, from_agent(), "t"),
            office(&[sender, target], AgentAction::Report),
        ),
        (
            entry_of(end_notice, from_agent(), "t"),
            office(&[target], AgentAction::Report),
        ),
        (
            scheduled(false),
            vec![(target, schedule, AgentAction::Directive)],
        ),
        (
            scheduled(true),
            vec![(target, schedule, AgentAction::Directive)],
        ),
    ]
}

#[test]
fn a_kept_withdrawal_is_written_per_kind_at_the_targets_of_the_kind() {
    for (entry, expected) in kept_record_rows() {
        let recorder = Arc::new(RecordingRecorder::default());
        let journal = journal_of(&recorder);

        journal.record_kept(
            &entry,
            KeptChange::Withdrawn("the target did not run again within 24 hours".to_owned()),
        );

        let written: Vec<_> = recorder
            .entries()
            .iter()
            .map(|written| (written.agent_id, written.actor, written.action))
            .collect();
        assert_eq!(written, expected, "{:?}", entry.origin);
        for written in recorder.entries() {
            let failure = written.failure.expect("a failure text");
            assert!(
                failure.trim_start_matches("task T-1: ").starts_with(
                    "withdrawn before typing: the target did not run again within 24 hours"
                ),
                "{failure}"
            );
        }
    }
}

#[test]
fn the_failure_texts_of_a_kept_change_are_the_words_of_the_contract() {
    let directive = entry_of(Origin::Directive, from_agent(), "please deploy");
    let task = entry_of(task_directive("T-1"), from_agent(), "please deploy");
    let cases = [
        (
            &directive,
            KeptChange::CutOff,
            "cut off: the background server ended during typing: please deploy",
        ),
        (
            &directive,
            KeptChange::Withdrawn("the target was deleted".to_owned()),
            "withdrawn before typing: the target was deleted: please deploy",
        ),
        (
            &task,
            KeptChange::Withdrawn("the target was deleted".to_owned()),
            "task T-1: withdrawn before typing: the target was deleted: please deploy",
        ),
    ];
    for (entry, change, expected) in cases {
        let recorder = Arc::new(RecordingRecorder::default());

        journal_of(&recorder).record_kept(entry, change);

        let first = recorder.entries().into_iter().next().expect("written");
        assert_eq!(first.failure.as_deref(), Some(expected));
    }
}

#[test]
fn a_typed_scheduled_entry_with_no_run_writes_the_submitted_entry_with_the_schedule_as_actor() {
    let recorder = Arc::new(RecordingRecorder::default());
    let schedule = ScheduleId::from_u128(77);
    let entry = entry_of(
        Origin::Scheduled {
            run_id: 5,
            objective: false,
        },
        Sender::Schedule(schedule),
        "nightly",
    );

    journal_of(&recorder).record_kept(&entry, KeptChange::Typed);

    let written = recorder.entries();
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].actor, Actor::Schedule(schedule));
    assert_eq!(written[0].action, AgentAction::Directive);
    assert_eq!(written[0].failure, None);
}

#[test]
fn a_typed_entry_of_any_other_sender_writes_nothing() {
    let recorder = Arc::new(RecordingRecorder::default());
    let entry = entry_of(Origin::Directive, from_agent(), "please deploy");

    journal_of(&recorder).record_kept(&entry, KeptChange::Typed);

    assert_eq!(recorder.entries().len(), 0);
}
