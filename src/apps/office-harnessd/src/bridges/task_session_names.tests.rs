// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{ActionRecorder, PresenceQuery};
use agent_application::common::models::{AgentActionEntry, TrackedSession};
use agent_infrastructure::persistence::{
    AgentRepository, LEDGER_TABLE, PRE_MIGRATION_CHECKS, SCRIPTS, SessionRepository,
    SharedConnection, TaskRepository,
};
use kernel::Timestamp;
use rusqlite::Connection;
use tempfile::TempDir;

use super::*;
use crate::bootstrap::run_migrations;
use crate::bridges::SystemClock;

const EXPECTED: &str = "web Fix the login T-1";

#[derive(Default)]
struct RecordingRecorder(Mutex<Vec<AgentActionEntry>>);

impl RecordingRecorder {
    fn entries(&self) -> Vec<AgentActionEntry> {
        self.0.lock().expect("entries").clone()
    }
}

impl ActionRecorder for RecordingRecorder {
    fn record(&self, entry: &AgentActionEntry) -> Result<(), PortError> {
        self.0.lock().expect("entries").push(entry.clone());
        Ok(())
    }
}

struct Setup {
    checks: TaskNameChecks,
    stores: TaskSessionStores,
    recorder: Arc<RecordingRecorder>,
    target: AgentId,
    check: NameCheck,
    _log_folder: TempDir,
}

impl Setup {
    /// One task session named at the start, waiting for its hook check.
    fn new() -> Self {
        let mut connection = Connection::open_in_memory().expect("database");
        run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, PRE_MIGRATION_CHECKS)
            .expect("agent tables");
        // No agent stands behind the task session row; the task row does,
        // because the row takes the task id in the stored case from it.
        connection
            .execute_batch("PRAGMA foreign_keys = OFF")
            .expect("pragma");
        let connection = SharedConnection::new(connection);
        let log_folder = TempDir::new().expect("folder");
        let config = crate::config::Config {
            data_folder: log_folder.path().join("office"),
        };
        let log = crate::bootstrap::open_log(&config).expect("log");
        let recorder = Arc::new(RecordingRecorder::default());
        let stores = TaskSessionStores {
            agents: Arc::new(AgentRepository::new(connection.clone())),
            sessions: Arc::new(SessionRepository::new(connection.clone())),
            tasks: Arc::new(TaskRepository::new(connection)),
            clock: Arc::new(SystemClock),
            journal: ActionJournal::new(recorder.clone(), Arc::new(SystemClock)),
            events: EventHub::new(),
            alerts: StorageAlerts::new(log),
        };
        let target = AgentId::generate();
        let at = Timestamp::from_unix_millis(1);
        let task_session = TaskSession {
            id: TaskSessionId::generate(),
            agent_id: target,
            task_id: "T-1".to_owned(),
            session_name: EXPECTED.to_owned(),
            name_in_cli: true,
            cli_session_id: Some("cli-1".to_owned()),
            can_reopen: true,
            started_at: at,
            last_used_at: at,
            last_text: None,
            submitted_at: Some(at),
        };
        stores
            .tasks
            .insert_numbered_task("Fix the login", at)
            .expect("task");
        stores
            .tasks
            .insert_task_session(&task_session)
            .expect("task session");
        let check = NameCheck {
            task_session_id: task_session.id,
            run_id: SessionId::generate(),
            sender: AgentId::generate(),
            task_id: task_session.task_id,
            expected: EXPECTED.to_owned(),
        };
        let checks = TaskNameChecks::new(stores.clone());
        checks.expect(target, check.clone());
        Self {
            checks,
            stores,
            recorder,
            target,
            check,
            _log_folder: log_folder,
        }
    }

    /// A prompt report of the run that holds the task session.
    fn report(&self, session_title: Option<&str>) {
        let session = self.check.run_id.to_string();
        self.checks
            .prompt_submitted(self.target, &session, session_title);
    }

    fn name_in_cli(&self) -> bool {
        self.stores
            .tasks
            .find_task_session(self.check.task_session_id)
            .expect("find")
            .expect("stored")
            .name_in_cli
    }
}

#[test]
fn the_expected_title_keeps_the_name_shown_and_records_nothing() {
    let setup = Setup::new();

    setup.report(Some(EXPECTED));

    assert!(setup.name_in_cli());
    assert_eq!(setup.recorder.entries(), Vec::<AgentActionEntry>::new());
}

#[test]
fn a_report_of_another_run_leaves_the_check_waiting_for_its_own_run() {
    let setup = Setup::new();
    let other_run = SessionId::generate().to_string();

    setup
        .checks
        .prompt_submitted(setup.target, &other_run, None);
    setup.report(Some(EXPECTED));

    assert!(setup.name_in_cli());
    assert_eq!(setup.recorder.entries(), Vec::<AgentActionEntry>::new());
}

#[test]
fn a_forgotten_check_settles_nothing() {
    let setup = Setup::new();

    setup
        .checks
        .forget(setup.target, setup.check.task_session_id);
    setup.report(None);

    assert!(setup.name_in_cli());
    assert_eq!(setup.recorder.entries(), Vec::<AgentActionEntry>::new());
}

#[test]
fn another_title_keeps_the_name_in_the_office_without_writing_the_title() {
    let setup = Setup::new();

    setup.report(Some("summary of the prompt"));

    assert!(!setup.name_in_cli());
    let entries = setup.recorder.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].agent_id, setup.target);
    assert_eq!(entries[0].action, AgentAction::TaskNameInOffice);
    assert_eq!(entries[0].actor, Actor::Agent(setup.check.sender));
    assert_eq!(entries[0].failure.as_deref(), Some(OTHER_TITLE));
    let detail = entries[0].detail.as_deref().unwrap_or_default();
    assert!(detail.contains("T-1"));
    assert!(!detail.contains("summary of the prompt"));
}

#[test]
fn no_title_keeps_the_name_in_the_office() {
    let setup = Setup::new();

    setup.report(None);

    assert!(!setup.name_in_cli());
    let entries = setup.recorder.entries();
    assert_eq!(entries[0].failure.as_deref(), Some(NO_TITLE));
}

#[test]
fn only_the_first_prompt_after_the_submit_is_checked() {
    let setup = Setup::new();
    setup.report(Some(EXPECTED));

    setup.report(None);

    assert!(setup.name_in_cli());
    assert_eq!(setup.recorder.entries(), Vec::<AgentActionEntry>::new());
}

#[test]
fn a_title_command_that_worked_records_the_name_for_the_target() {
    let setup = Setup::new();

    setup.stores.settle_name(setup.target, &setup.check, None);

    assert!(setup.name_in_cli());
    let entries = setup.recorder.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, AgentAction::TaskSessionNamed);
    assert_eq!(entries[0].failure, None);
}

/// Deviation 1 of the spec: the tracking found no `codex` id after the
/// submit, so the task session cannot be reopened and both records say why,
/// with the task id first (FR-010).
#[test]
fn an_id_not_found_after_the_submit_lists_the_task_session_as_cannot_be_reopened() {
    let setup = Setup::new();
    let id_after_submit = super::super::task_session_opener::IdAfterSubmit {
        stores: setup.stores.clone(),
        sender: setup.check.sender,
        target: setup.target,
        task_session_id: setup.check.task_session_id,
    };

    id_after_submit.settle(TrackedSession::Unmatched("no new rollout".to_owned()));

    let stored = setup
        .stores
        .tasks
        .find_task_session(setup.check.task_session_id)
        .expect("find")
        .expect("stored");
    assert!(!stored.can_reopen);
    let opened: Vec<_> = setup
        .recorder
        .entries()
        .into_iter()
        .filter(|entry| entry.action == AgentAction::TaskSessionOpened)
        .collect();
    let agents: Vec<AgentId> = opened.iter().map(|entry| entry.agent_id).collect();
    assert_eq!(agents, [setup.check.sender, setup.target]);
    for entry in &opened {
        assert_eq!(entry.failure.as_deref(), Some("no new rollout"));
        let detail = entry.detail.as_deref().unwrap_or_default();
        assert!(detail.starts_with("task T-1: session"), "{detail}");
        assert!(detail.contains("cannot be reopened"), "{detail}");
    }
}

const SHORT_TIME_LIMIT: Duration = Duration::from_millis(20);
const WAIT_FOR_EXPIRY: Duration = Duration::from_secs(10);

impl Setup {
    /// The same check, under a short time limit that runs from the submit.
    fn with_short_time_limit(mut self) -> Self {
        self.checks = TaskNameChecks::with_time_limit(self.stores.clone(), SHORT_TIME_LIMIT);
        self.checks.expect(self.target, self.check.clone());
        self
    }

    fn wait_for_entries(&self) -> Vec<AgentActionEntry> {
        let started = Instant::now();
        while started.elapsed() < WAIT_FOR_EXPIRY {
            let entries = self.recorder.entries();
            if !entries.is_empty() {
                return entries;
            }
            std::thread::sleep(SHORT_TIME_LIMIT);
        }
        Vec::new()
    }
}

#[test]
fn the_name_check_waits_ten_seconds_by_default() {
    assert_eq!(DEFAULT_TIME_LIMIT, Duration::from_secs(10));
}

#[test]
fn a_name_that_the_cli_does_not_show_in_time_stays_in_the_office() {
    let setup = Setup::new().with_short_time_limit();

    setup
        .checks
        .start_time_limit(setup.target, setup.check.task_session_id);

    let entries = setup.wait_for_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, AgentAction::TaskNameInOffice);
    assert_eq!(entries[0].failure.as_deref(), Some(NOT_SHOWN_IN_TIME));
    assert!(!setup.name_in_cli());
}

#[test]
fn a_report_before_the_time_limit_leaves_nothing_for_it_to_settle() {
    let setup = Setup::new().with_short_time_limit();
    setup.report(Some(EXPECTED));

    setup
        .checks
        .expire(setup.target, setup.check.task_session_id);

    assert!(setup.name_in_cli());
    assert_eq!(setup.recorder.entries(), Vec::<AgentActionEntry>::new());
}

#[test]
fn the_time_limit_of_another_task_session_leaves_the_check_waiting() {
    let setup = Setup::new();

    setup.checks.expire(setup.target, TaskSessionId::generate());

    assert!(setup.name_in_cli());
    assert_eq!(setup.recorder.entries(), Vec::<AgentActionEntry>::new());
}

#[test]
fn an_id_found_after_the_submit_is_kept_on_the_task_session() {
    let setup = Setup::new();
    let id_after_submit = super::super::task_session_opener::IdAfterSubmit {
        stores: setup.stores.clone(),
        sender: setup.check.sender,
        target: setup.target,
        task_session_id: setup.check.task_session_id,
    };

    id_after_submit.settle(TrackedSession::Found("cli-2".to_owned()));

    let stored = setup
        .stores
        .tasks
        .find_task_session(setup.check.task_session_id)
        .expect("find")
        .expect("stored");
    assert_eq!(stored.cli_session_id.as_deref(), Some("cli-2"));
}

/// Answers the checks of a stored session from a list, the last one for
/// every check after it.
struct ScriptedPresence {
    answers: Mutex<Vec<Presence>>,
}

impl SessionPresence for ScriptedPresence {
    fn check(&self, _query: &PresenceQuery<'_>) -> Presence {
        let mut answers = self.answers.lock().expect("answers");
        if answers.len() > 1 {
            answers.remove(0)
        } else {
            answers[0].clone()
        }
    }
}

fn stored_session_step(setup: &Setup) -> TitleStep {
    TitleStep {
        check: setup.check.clone(),
        place: TitlePlace {
            program: "pi".to_owned(),
            fixed_arguments: Vec::new(),
            flags: Vec::new(),
            working_folder: PathBuf::from("/work"),
            environment: Vec::new(),
        },
        cli_session_id: "cli-1".to_owned(),
        checks_stored_session: true,
    }
}

/// D10: a session that the first check cannot find, and a later check
/// does, counts as named in the CLI.
#[test]
fn a_stored_session_found_by_a_later_check_counts_the_name_as_shown() {
    let setup = Setup::new();
    let presence = ScriptedPresence {
        answers: Mutex::new(vec![
            Presence::Missing("not yet".to_owned()),
            Presence::Present,
        ]),
    };

    setup.stores.settle_name_by_stored_session(
        setup.target,
        &stored_session_step(&setup),
        &presence,
    );

    assert!(setup.name_in_cli());
    let entries = setup.recorder.entries();
    let actions: Vec<AgentAction> = entries.iter().map(|entry| entry.action).collect();
    assert!(
        !actions.contains(&AgentAction::TaskNameInOffice),
        "{actions:?}"
    );
    assert!(
        entries.iter().any(|entry| entry
            .detail
            .as_deref()
            .unwrap_or_default()
            .contains("named in the CLI")),
        "{entries:?}"
    );
}
