// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::ActionRecorder;
use agent_application::common::models::AgentActionEntry;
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
            row_changes: Arc::default(),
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
