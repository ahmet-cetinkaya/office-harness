// SPDX-License-Identifier: AGPL-3.0-or-later

//! The task store of 0052 (D4): tasks, task sessions, task deliveries, and the
//! link from a run to its task session.

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::path::Path;

use agent_domain::entities::{
    Agent, DeliveryEnd, Machine, Session, Task, TaskDelivery, TaskSession,
};
use agent_domain::value_objects::{
    AgentCommand, DisplayName, OfficeAdditions, SessionId, TaskDeliveryId, TaskSessionId,
};
use agent_infrastructure::persistence::{
    AgentRepository, MachineRepository, PersistenceError, SCRIPTS, SessionRepository,
    SharedConnection, TaskRepository,
};
use kernel::{AgentId, Timestamp};
use rusqlite::Connection;
use tempfile::TempDir;

const FIRST_SENT: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);
/// The scripts before 0014, which this change adds.
const SCRIPTS_BEFORE_TASKS: usize = 13;
/// The scripts up to and with 0014, before the archive script of 0044.
const SCRIPTS_BEFORE_ARCHIVE: usize = 14;

struct Office {
    machine: Machine,
    agents: AgentRepository,
    sessions: SessionRepository,
    tasks: TaskRepository,
}

fn open_office(database: &Path) -> Office {
    let connection = Connection::open(database).expect("open database");
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .expect("pragma");
    let applied: i64 = connection
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'agent_task_sessions'",
            [],
            |row| row.get(0),
        )
        .expect("count");
    if applied == 0 {
        let has_agents: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'agent_agents'",
                [],
                |row| row.get(0),
            )
            .expect("count");
        let first = if has_agents == 0 {
            0
        } else {
            SCRIPTS_BEFORE_TASKS
        };
        for script in &SCRIPTS[first..] {
            connection.execute_batch(script).expect("migrate");
        }
    }
    let connection = SharedConnection::new(connection);
    Office {
        machine: MachineRepository::new(connection.clone())
            .ensure_local("office-host")
            .expect("machine"),
        agents: AgentRepository::new(connection.clone()),
        sessions: SessionRepository::new(connection.clone()),
        tasks: TaskRepository::new(connection),
    }
}

fn new_office() -> (TempDir, Office) {
    let folder = TempDir::new().expect("folder");
    let office = open_office(&folder.path().join("office.db"));
    (folder, office)
}

fn stored_agent(office: &Office, name: &str) -> Agent {
    let agent = Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", name).expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(std::env::temp_dir()),
        None,
        office.machine.id,
        FIRST_SENT,
    )
    .expect("agent");
    office.agents.insert(&agent).expect("insert agent");
    agent
}

fn task_session_of(agent: &Agent, task_id: &str, millis: i64) -> TaskSession {
    TaskSession {
        id: TaskSessionId::generate(),
        agent_id: agent.id,
        task_id: task_id.to_owned(),
        session_name: format!("web fix login {task_id}"),
        name_in_cli: true,
        cli_session_id: Some(format!("cli-{millis}")),
        can_reopen: true,
        started_at: Timestamp::from_unix_millis(millis),
        last_used_at: Timestamp::from_unix_millis(millis),
        last_text: None,
        submitted_at: None,
    }
}

fn delivery_of(task_id: &str, sender: &Agent, target: &Agent) -> TaskDelivery {
    TaskDelivery {
        id: TaskDeliveryId::generate(),
        task_id: task_id.to_owned(),
        sender_id: sender.id,
        target_id: target.id,
        task_session_id: None,
        accepted_at: FIRST_SENT,
        ended_at: None,
        end_reason: None,
    }
}

fn numbered(office: &Office, name: &str) -> String {
    office
        .tasks
        .insert_numbered_task(name, FIRST_SENT)
        .expect("numbered task")
        .task_id
}

#[test]
fn the_first_office_given_id_is_t_1_and_the_next_follows_it() {
    let (_folder, office) = new_office();

    assert_eq!(numbered(&office, "fix login"), "T-1");
    assert_eq!(numbered(&office, "add search"), "T-2");
}

#[test]
fn the_next_id_follows_the_largest_number_of_that_form_in_any_case() {
    let (_folder, office) = new_office();
    for task_id in ["T-1", "t-9", "issue-318", "T-x", "T-"] {
        office
            .tasks
            .insert_or_find_task(task_id, "given", FIRST_SENT)
            .expect("task");
    }

    assert_eq!(numbered(&office, "next"), "T-10");
}

#[test]
fn an_id_in_another_case_finds_the_task_as_first_sent() {
    let (_folder, office) = new_office();
    office
        .tasks
        .insert_or_find_task("T-1", "fix login", FIRST_SENT)
        .expect("first");

    let again = office
        .tasks
        .insert_or_find_task("t-1", "another name", Timestamp::from_unix_millis(5))
        .expect("again");

    assert_eq!(
        again,
        Task {
            task_id: "T-1".to_owned(),
            name: "fix login".to_owned(),
            first_sent_at: FIRST_SENT,
        }
    );
    assert_eq!(office.tasks.find_task("t-1").expect("find"), Some(again));
    assert_eq!(office.tasks.find_task("T-2").expect("find"), None);
}

#[test]
fn rows_keep_the_stored_id_and_a_second_reopenable_session_is_refused() {
    let (_folder, office) = new_office();
    let lead = stored_agent(&office, "Lead");
    let member = stored_agent(&office, "Member");
    office
        .tasks
        .insert_or_find_task("T-1", "fix login", FIRST_SENT)
        .expect("task");
    let first = task_session_of(&member, "t-1", 10);
    office.tasks.insert_task_session(&first).expect("session");
    let delivery = delivery_of("t-1", &lead, &member);
    office.tasks.insert_delivery(&delivery).expect("delivery");

    let stored = office
        .tasks
        .reopenable_task_session(member.id, "T-1")
        .expect("find")
        .expect("stored");
    assert_eq!(stored.task_id, "T-1");
    assert_eq!(
        office.tasks.open_deliveries().expect("open")[0].task_id,
        "T-1"
    );

    let second = office
        .tasks
        .insert_task_session(&task_session_of(&member, "t-1", 20));
    assert!(
        matches!(second, Err(PersistenceError::Duplicate { .. })),
        "{second:?}"
    );
}

#[test]
fn a_session_that_cannot_be_reopened_leaves_room_for_a_new_one() {
    let (_folder, office) = new_office();
    let member = stored_agent(&office, "Member");
    office
        .tasks
        .insert_or_find_task("T-1", "fix login", FIRST_SENT)
        .expect("task");
    let mut first = task_session_of(&member, "T-1", 10);
    office.tasks.insert_task_session(&first).expect("first");

    first.can_reopen = false;
    office.tasks.update_task_session(&first).expect("cut");
    let second = task_session_of(&member, "T-1", 20);
    office.tasks.insert_task_session(&second).expect("second");

    let listed = office
        .tasks
        .task_sessions_of_agent(member.id)
        .expect("list");
    assert_eq!(listed, vec![second.clone(), first]);
    assert_eq!(
        office
            .tasks
            .reopenable_task_session(member.id, "T-1")
            .expect("find"),
        Some(second)
    );
}

#[test]
fn a_row_with_an_unknown_task_id_is_refused() {
    let (_folder, office) = new_office();
    let lead = stored_agent(&office, "Lead");
    let member = stored_agent(&office, "Member");

    let session = office
        .tasks
        .insert_task_session(&task_session_of(&member, "T-404", 10));
    let delivery = office
        .tasks
        .insert_delivery(&delivery_of("T-404", &lead, &member));

    assert!(
        matches!(session, Err(PersistenceError::Storage(_))),
        "{session:?}"
    );
    assert!(
        matches!(delivery, Err(PersistenceError::Storage(_))),
        "{delivery:?}"
    );
}

#[test]
fn the_later_fields_of_a_task_session_are_written_and_read_back() {
    let (_folder, office) = new_office();
    let member = stored_agent(&office, "Member");
    office
        .tasks
        .insert_or_find_task("T-1", "fix login", FIRST_SENT)
        .expect("task");
    let mut session = task_session_of(&member, "T-1", 10);
    session.cli_session_id = None;
    office.tasks.insert_task_session(&session).expect("insert");

    session.name_in_cli = false;
    session.cli_session_id = Some("found-later".to_owned());
    session.last_used_at = Timestamp::from_unix_millis(30);
    session.last_text = Some("fix the login form".to_owned());
    session.submitted_at = Some(Timestamp::from_unix_millis(30));
    office.tasks.update_task_session(&session).expect("update");

    assert_eq!(
        office.tasks.find_task_session(session.id).expect("find"),
        Some(session)
    );
    let unknown = task_session_of(&member, "T-1", 40);
    assert!(matches!(
        office.tasks.update_task_session(&unknown),
        Err(PersistenceError::NotFound { .. })
    ));
}

#[test]
fn a_delivery_gets_its_session_and_ends_once() {
    let (_folder, office) = new_office();
    let lead = stored_agent(&office, "Lead");
    let member = stored_agent(&office, "Member");
    office
        .tasks
        .insert_or_find_task("T-1", "fix login", FIRST_SENT)
        .expect("task");
    let session = task_session_of(&member, "T-1", 10);
    office.tasks.insert_task_session(&session).expect("session");
    let delivery = delivery_of("T-1", &lead, &member);
    office.tasks.insert_delivery(&delivery).expect("delivery");

    office
        .tasks
        .set_delivery_session(delivery.id, session.id)
        .expect("opened");
    assert_eq!(
        office.tasks.open_deliveries().expect("open")[0].task_session_id,
        Some(session.id)
    );
    let ended_at = Timestamp::from_unix_millis(50);
    assert!(
        office
            .tasks
            .end_delivery(delivery.id, DeliveryEnd::Submitted, ended_at)
            .expect("end")
    );
    assert!(
        !office
            .tasks
            .end_delivery(delivery.id, DeliveryEnd::CutOff, ended_at)
            .expect("second end")
    );
    assert_eq!(office.tasks.open_deliveries().expect("open"), Vec::new());
    assert!(matches!(
        office
            .tasks
            .set_delivery_session(TaskDeliveryId::generate(), session.id),
        Err(PersistenceError::NotFound { .. })
    ));
}

#[test]
fn each_run_of_a_task_session_points_to_it_across_a_reopen() {
    let folder = TempDir::new().expect("folder");
    let database = folder.path().join("office.db");
    let office = open_office(&database);
    let member = stored_agent(&office, "Member");
    office
        .tasks
        .insert_or_find_task("T-1", "fix login", FIRST_SENT)
        .expect("task");
    let task_session = task_session_of(&member, "T-1", 10);
    office
        .tasks
        .insert_task_session(&task_session)
        .expect("task session");
    let run = Session::begin(
        SessionId::generate(),
        member.id,
        Some("cli-10".to_owned()),
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(10),
    )
    .holding_task_session(task_session.id);
    office.sessions.insert(&run).expect("run");
    drop(office);

    let office = open_office(&database);

    let latest = office
        .sessions
        .latest_for_agent(member.id)
        .expect("latest")
        .expect("run");
    assert_eq!(latest.task_session_id, Some(task_session.id));
    assert_eq!(
        office
            .tasks
            .find_task_session(task_session.id)
            .expect("find"),
        Some(task_session)
    );
}

#[test]
fn deleting_an_agent_removes_its_task_rows_and_keeps_the_rest() {
    let (_folder, office) = new_office();
    let lead = stored_agent(&office, "Lead");
    let member = stored_agent(&office, "Member");
    let other = stored_agent(&office, "Other");
    for task_id in ["T-1", "T-2"] {
        office
            .tasks
            .insert_or_find_task(task_id, "work", FIRST_SENT)
            .expect("task");
    }
    let member_session = task_session_of(&member, "T-1", 10);
    office
        .tasks
        .insert_task_session(&member_session)
        .expect("member session");
    let other_session = task_session_of(&other, "T-2", 20);
    office
        .tasks
        .insert_task_session(&other_session)
        .expect("other session");
    let to_member = delivery_of("T-1", &lead, &member);
    let from_member = delivery_of("T-2", &member, &other);
    let lead_to_other = delivery_of("T-2", &lead, &other);
    for delivery in [&to_member, &from_member, &lead_to_other] {
        office.tasks.insert_delivery(delivery).expect("delivery");
    }

    office.agents.delete(member.id).expect("delete");

    assert_eq!(
        office
            .tasks
            .find_task_session(member_session.id)
            .expect("find"),
        None
    );
    assert_eq!(
        office
            .tasks
            .find_task_session(other_session.id)
            .expect("find"),
        Some(other_session)
    );
    let open: Vec<TaskDeliveryId> = office
        .tasks
        .open_deliveries()
        .expect("open")
        .into_iter()
        .map(|delivery| delivery.id)
        .collect();
    assert_eq!(open, vec![lead_to_other.id]);
    assert!(office.tasks.find_task("T-1").expect("find").is_some());
    assert!(office.tasks.find_task("T-2").expect("find").is_some());
}

/// A database at the version before 0014 with a row in every table of the
/// module; the migration keeps each row and links no run to a task session.
#[test]
fn the_migration_keeps_every_existing_row() {
    let folder = TempDir::new().expect("folder");
    let database = folder.path().join("office.db");
    let connection = Connection::open(&database).expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .expect("pragma");
    for script in &SCRIPTS[..SCRIPTS_BEFORE_TASKS] {
        connection.execute_batch(script).expect("migrate");
    }
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES \
             ('00000000-0000-4000-8000-000000000001', 'office-host');
             INSERT INTO agent_projects (id, name, name_key, folder) VALUES \
             ('00000000-0000-4000-8000-000000000002', 'web', 'web', '/tmp');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, project_id, \
             machine_id, status, created_at, task_text, task_set_at, task_source) VALUES \
             ('00000000-0000-4000-8000-000000000003', 'Ana', 'ana', 'claude', '/tmp', \
             '00000000-0000-4000-8000-000000000002', '00000000-0000-4000-8000-000000000001', \
             'stopped', 1, 'fix it', 2, 'user');
             INSERT INTO agent_settings (key, value) VALUES ('theme', '\"dark\"');
             INSERT INTO agent_office_additions (agent_id, additions, updated_at) VALUES \
             ('00000000-0000-4000-8000-000000000003', '{}', 3);
             INSERT INTO agent_sessions (id, agent_id, cli_session_id, continued_from, \
             additions_snapshot, started_at, ended_at, exit_result, program, folder) VALUES \
             ('00000000-0000-4000-8000-000000000004', '00000000-0000-4000-8000-000000000003', \
             'cli-1', NULL, '{}', 4, 5, '0', 'claude', '/tmp');
             INSERT INTO agent_session_processes (session_id, pid, started_at, command_hash, \
             command_display, boot, kind, state) VALUES \
             ('00000000-0000-4000-8000-000000000004', 42, 6, x'00', 'claude', 'boot-1', 'cli', \
             'ended');
             INSERT INTO agent_finished_temps (id, agent_id, name, objective, creator, \
             started_at, ended_at, reason) VALUES \
             ('00000000-0000-4000-8000-000000000005', '00000000-0000-4000-8000-000000000003', \
             'Temp', 'job', 'user', 7, 8, 'done');
             INSERT INTO agent_maintenance (task, done_at) VALUES ('sweep', 9);",
        )
        .expect("rows of every kind");
    let counts_before = row_counts(&connection);
    drop(connection);

    let office = open_office(&database);
    drop(office);

    let connection = Connection::open(&database).expect("reopen");
    assert_eq!(row_counts(&connection), counts_before);
    let linked: Option<String> = connection
        .query_row(
            "SELECT task_session_id FROM agent_sessions WHERE id = \
             '00000000-0000-4000-8000-000000000004'",
            [],
            |row| row.get(0),
        )
        .expect("session");
    assert_eq!(linked, None);
    let task_text: String = connection
        .query_row("SELECT task_text FROM agent_agents", [], |row| row.get(0))
        .expect("agent");
    assert_eq!(task_text, "fix it");
}

/// A database at version 14 with an agent, a task, a task session, and a task
/// delivery; the archive script keeps each row and leaves the agent active.
#[test]
fn the_archive_migration_keeps_the_task_rows_of_a_version_14_database() {
    let folder = TempDir::new().expect("folder");
    let connection = Connection::open(folder.path().join("office.db")).expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .expect("pragma");
    for script in &SCRIPTS[..SCRIPTS_BEFORE_ARCHIVE] {
        connection.execute_batch(script).expect("migrate");
    }
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES \
             ('00000000-0000-4000-8000-000000000001', 'office-host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, \
             machine_id, status, created_at) VALUES \
             ('00000000-0000-4000-8000-000000000003', 'Ana', 'ana', 'claude', '/tmp', \
             '00000000-0000-4000-8000-000000000001', 'stopped', 1);
             INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', 'fix', 2);
             INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, name_in_cli, \
             can_reopen, started_at, last_used_at) VALUES \
             ('00000000-0000-4000-8000-000000000006', '00000000-0000-4000-8000-000000000003', \
             'T-1', 'shop T-1 fix', 0, 1, 3, 3);
             INSERT INTO agent_task_deliveries (id, task_id, sender_agent_id, target_agent_id, \
             task_session_id, accepted_at) VALUES \
             ('00000000-0000-4000-8000-000000000007', 'T-1', \
             '00000000-0000-4000-8000-000000000003', '00000000-0000-4000-8000-000000000003', \
             '00000000-0000-4000-8000-000000000006', 4);",
        )
        .expect("rows of 0052");
    for script in &SCRIPTS[SCRIPTS_BEFORE_ARCHIVE..] {
        connection.execute_batch(script).expect("archive script");
    }

    for table in [
        "agent_tasks",
        "agent_task_sessions",
        "agent_task_deliveries",
    ] {
        let rows: i64 = connection
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .expect("count");
        assert_eq!(rows, 1, "{table}");
    }
    let archived_at: Option<i64> = connection
        .query_row("SELECT archived_at FROM agent_agents", [], |row| row.get(0))
        .expect("agent");
    assert_eq!(archived_at, None);
}

const EXISTING_TABLES: [&str; 9] = [
    "agent_machines",
    "agent_projects",
    "agent_agents",
    "agent_settings",
    "agent_office_additions",
    "agent_sessions",
    "agent_session_processes",
    "agent_finished_temps",
    "agent_maintenance",
];

fn row_counts(connection: &Connection) -> Vec<i64> {
    EXISTING_TABLES
        .iter()
        .map(|table| {
            connection
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .expect("count")
        })
        .collect()
}

#[test]
fn changes_of_different_fields_by_two_writers_both_stay() {
    let (_folder, office) = new_office();
    let member = stored_agent(&office, "Member");
    office
        .tasks
        .insert_or_find_task("T-1", "fix login", FIRST_SENT)
        .expect("task");
    let session = task_session_of(&member, "T-1", 10);
    office.tasks.insert_task_session(&session).expect("insert");

    office
        .tasks
        .change_task_session(session.id, &mut |row| row.name_in_cli = false)
        .expect("name");
    office
        .tasks
        .change_task_session(session.id, &mut |row| {
            row.cli_session_id = Some("found-later".to_owned());
        })
        .expect("id");

    office
        .tasks
        .change_task_session(session.id, &mut |row| {
            row.session_name = "proj fix the login form T-1".to_owned();
        })
        .expect("rename");
    let changed = office
        .tasks
        .find_task_session(session.id)
        .expect("find")
        .expect("stored");

    assert!(!changed.name_in_cli);
    assert_eq!(changed.cli_session_id.as_deref(), Some("found-later"));
    assert_eq!(changed.session_name, "proj fix the login form T-1");
    assert_eq!(
        office.tasks.find_task_session(session.id).expect("find"),
        Some(changed)
    );
    let unknown = office
        .tasks
        .change_task_session(task_session_of(&member, "T-1", 40).id, &mut |_| {});
    assert!(
        matches!(unknown, Err(PersistenceError::NotFound { .. })),
        "{unknown:?}"
    );
}
