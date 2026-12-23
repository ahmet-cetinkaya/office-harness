// SPDX-License-Identifier: AGPL-3.0-or-later

//! The stored session names (0102 D1) on a real database.

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use agent_application::common::models::{SessionNameChange, SessionNameWrite, StoredSessionName};
use agent_domain::entities::{Agent, Session, TaskSession};
use agent_domain::value_objects::{
    AgentCommand, DisplayName, OfficeAdditions, SessionId, TaskSessionId,
};
use agent_infrastructure::persistence::{
    AgentRepository, BriefingTextRepository, MachineRepository, SCRIPTS, SessionNameRepository,
    SessionRepository, SharedConnection, TaskRepository,
};
use kernel::{AgentId, Timestamp};
use rusqlite::Connection;

const AT: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

struct Office {
    agent: Agent,
    sessions: SessionRepository,
    tasks: TaskRepository,
    names: SessionNameRepository,
    texts: BriefingTextRepository,
}

fn new_office() -> Office {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    let connection = SharedConnection::new(connection);
    let machine = MachineRepository::new(connection.clone())
        .ensure_local("office-host")
        .expect("machine");
    let agent = Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", "Ana").expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(std::env::temp_dir()),
        None,
        machine.id,
        AT,
    )
    .expect("agent");
    AgentRepository::new(connection.clone())
        .insert(&agent)
        .expect("insert agent");
    Office {
        agent,
        sessions: SessionRepository::new(connection.clone()),
        tasks: TaskRepository::new(connection.clone()),
        names: SessionNameRepository::new(connection.clone()),
        texts: BriefingTextRepository::new(connection),
    }
}

impl Office {
    fn run(&self, continued_from: Option<SessionId>) -> SessionId {
        let run = Session::begin(
            SessionId::generate(),
            self.agent.id,
            None,
            continued_from,
            OfficeAdditions::default(),
            AT,
        );
        self.sessions.insert(&run).expect("insert run");
        run.id
    }

    fn name_of(&self, run: SessionId) -> StoredSessionName {
        self.names.name_of(run).expect("read").expect("run")
    }

    fn rename(&self, run: SessionId, name: &str) {
        let written = self
            .names
            .rename(run, &SessionNameChange::ByPerson(name.to_owned()))
            .expect("renamed");
        assert!(matches!(written, SessionNameWrite::Written { .. }));
    }

    fn task_session(&self, run: SessionId) -> TaskSession {
        self.tasks
            .insert_or_find_task("T-1", "fix login", AT)
            .expect("task");
        let task_session = TaskSession {
            id: TaskSessionId::generate(),
            agent_id: self.agent.id,
            task_id: "T-1".to_owned(),
            session_name: "fix login T-1".to_owned(),
            name_in_cli: true,
            cli_session_id: None,
            can_reopen: true,
            started_at: AT,
            last_used_at: AT,
            last_text: None,
            submitted_at: None,
        };
        self.tasks
            .insert_task_session(&task_session)
            .expect("task session");
        self.sessions
            .set_task_session_id(run, task_session.id)
            .expect("holds");
        task_session
    }
}

#[test]
fn a_rename_names_every_run_of_the_continued_session_and_no_other() {
    let office = new_office();
    let first = office.run(None);
    let second = office.run(Some(first));
    let branch = office.run(Some(first));
    let other = office.run(None);

    office.rename(second, "Fix login");

    for run in [first, second, branch] {
        assert_eq!(office.name_of(run).name.as_deref(), Some("Fix login"));
    }
    assert_eq!(office.name_of(other), StoredSessionName::default());
    let names = office.names.names_of_agent(office.agent.id).expect("names");
    assert_eq!(names.len(), 4);
    assert_eq!(names[&second], office.name_of(second));
}

#[test]
fn a_continue_takes_the_name_with_it() {
    let office = new_office();
    let first = office.run(None);
    office.rename(first, "Fix login");
    assert!(office.names.mark_in_cli(first, "Fix login").expect("mark"));

    let next = office.run(Some(first));

    let name = office.name_of(next);
    assert_eq!(name, office.name_of(first));
    assert!(name.is_in_cli && name.is_named_by_person);
}

#[test]
fn a_new_name_is_not_in_the_cli_and_an_old_one_marks_nothing() {
    let office = new_office();
    let run = office.run(None);
    office.rename(run, "Old");
    assert!(office.names.mark_in_cli(run, "Old").expect("mark"));

    office.rename(run, "New");
    assert!(!office.name_of(run).is_in_cli);
    assert!(!office.names.mark_in_cli(run, "Old").expect("mark"));
    assert!(!office.name_of(run).is_in_cli);
}

#[test]
fn a_task_session_is_renamed_in_its_own_row_and_an_agent_cannot_undo_the_person() {
    let office = new_office();
    let run = office.run(None);
    let task_session = office.task_session(run);
    office.rename(run, "Mine");

    let refused = office
        .names
        .rename(run, &SessionNameChange::ByAgent("Theirs".to_owned()))
        .expect("answered");

    assert_eq!(refused, SessionNameWrite::NamedByPerson);
    let stored = office
        .tasks
        .find_task_session(task_session.id)
        .expect("read")
        .expect("task session");
    assert_eq!(stored.session_name, "Mine");
    assert!(!stored.name_in_cli);
    assert_eq!(stored.task_id, "T-1");
}

#[test]
fn a_change_of_another_field_keeps_the_giver_and_a_formed_name_drops_it() {
    let office = new_office();
    let run = office.run(None);
    let task_session = office.task_session(run);
    office.rename(run, "Mine");

    let used = |row: &mut TaskSession| row.last_text = Some("text".to_owned());
    office
        .tasks
        .change_task_session(task_session.id, &mut { used })
        .expect("changed");
    assert!(office.name_of(run).is_named_by_person);

    let formed = |row: &mut TaskSession| row.session_name = "fix login T-1".to_owned();
    office
        .tasks
        .change_task_session(task_session.id, &mut { formed })
        .expect("changed");
    assert!(!office.name_of(run).is_named_by_person);
}

/// 0102/FR-008: the CLI keeps the old text, so the new one is not in it.
#[test]
fn a_replaced_value_changes_the_names_of_plain_and_of_task_sessions() {
    let office = new_office();
    let plain = office.run(None);
    let task = office.run(None);
    let _ = office.task_session(task);
    let untouched = office.run(None);
    office.rename(untouched, "Fix login");
    for run in [plain, task] {
        office.rename(run, "Use hunter2");
        assert!(office.names.mark_in_cli(run, "Use hunter2").expect("mark"));
    }

    let changed = office
        .texts
        .replace_all(&|text| text.replace("hunter2", "[secret TOKEN]"))
        .expect("replaced");

    assert_eq!(changed.session_names, [office.agent.id]);
    assert_eq!(changed.count(), 1);
    for run in [plain, task] {
        let stored = office.name_of(run);
        assert_eq!(stored.name.as_deref(), Some("Use [secret TOKEN]"));
        assert!(!stored.is_in_cli && stored.is_named_by_person);
    }
    assert_eq!(office.name_of(untouched).name.as_deref(), Some("Fix login"));
}
