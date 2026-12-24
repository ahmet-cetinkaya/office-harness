// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use rusqlite::Connection;

use super::*;
use crate::persistence::SCRIPTS;

const CARRIED_SNAPSHOT: &str =
    include_str!("../../../../backup/domain/tests/fixtures/carried-v1.txt");
const ENV_VALUE: &str = "hunter2-value";
const OWN_WORKTREE_AGENT: &str = "agent-10";
const TEMP_AGENT: &str = "agent-12";
const MACHINE_ID: &str = "machine-1";
const ARCHIVED_AGENT: &str = "agent-6";
const ARCHIVED_AT: i64 = 1_700_000_000_000;

fn new_database() -> Connection {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .expect("pragma");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection
        .execute(
            "INSERT INTO agent_machines (id, name) VALUES (?1, 'host')",
            [MACHINE_ID],
        )
        .expect("machine");
    connection
}

/// Twelve agents: ten plain, `agent-6` archived, `agent-10` with an own
/// worktree, `agent-12` a temp; three projects; two tasks; a session of a permanent agent and one
/// of the temp; settings that are carried and not carried.
fn seeded_office() -> Connection {
    let connection = new_database();
    for number in 1..=3 {
        connection
            .execute(
                "INSERT INTO agent_projects (id, name, name_key, folder) VALUES (?1, ?2, ?3, ?4)",
                params![
                    format!("project-{number}"),
                    format!("Project {number}"),
                    format!("project {number}"),
                    format!("/work/{number}")
                ],
            )
            .expect("project");
    }
    for number in 1..=12 {
        insert_agent(&connection, number);
    }
    connection
        .execute(
            "UPDATE agent_agents SET archived_at = ?1, archived_by = 'person', \
             archive_set_id = 'set-1' WHERE id = ?2",
            params![ARCHIVED_AT, ARCHIVED_AGENT],
        )
        .expect("archive");
    connection
        .execute(
            "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', 'Fix', 100), ('t-Two', 'Ship', 200)",
            [],
        )
        .expect("tasks");
    connection
        .execute(
            "INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, name_in_cli, \
             cli_session_id, can_reopen, started_at, last_used_at, last_text, submitted_at) VALUES \
             ('ts-1', 'agent-1', 'T-1', 'fix-1', 1, 'cli-secret', 1, 110, 120, 'hello', 130), \
             ('ts-2', 'agent-12', 't-Two', 'ship-1', 0, NULL, 0, 210, 220, NULL, NULL)",
            [],
        )
        .expect("sessions");
    connection
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES ('temp_cap', '7'), \
             ('quiet_period_ms', '900'), ('focus_shortcut', 'Ctrl+K'), ('last_view', 'board')",
            [],
        )
        .expect("settings");
    connection
}

fn insert_agent(connection: &Connection, number: i64) {
    let id = format!("agent-{number}");
    let is_temp = id == TEMP_AGENT;
    let has_worktree = id == OWN_WORKTREE_AGENT;
    connection
        .execute(
            "INSERT INTO agent_agents (id, name, name_key, command, working_folder, project_id, \
             machine_id, status, created_at, role, parent_agent_id, team_id, worktree_repository, \
             worktree_base, worktree_branch, worktree_folder, temp_objective, temp_creator) \
             VALUES (?1, ?2, ?3, 'claude', ?4, ?5, ?6, 'running', ?7, ?8, ?9, ?10, ?11, ?12, ?13, \
             ?14, ?15, ?16)",
            params![
                id,
                format!("Agent {number}"),
                format!("agent {number}"),
                format!("/work/{number}"),
                (number <= 3).then(|| format!("project-{number}")),
                MACHINE_ID,
                1_000 + number,
                (number == 1).then_some("ceo"),
                (number > 1).then_some("agent-1"),
                (number > 5).then_some("team-1"),
                has_worktree.then_some("/repo"),
                has_worktree.then_some("main"),
                has_worktree.then_some("feature"),
                has_worktree.then_some("/worktrees/ten"),
                is_temp.then_some("a goal"),
                is_temp.then_some("user"),
            ],
        )
        .expect("agent");
    let document = format!(
        r#"{{"flags":["--fast"],"env":[["TOKEN","{ENV_VALUE}"],["NO_VALUE",null]],"startup_prompt":"hi {number}"}}"#
    );
    connection
        .execute(
            "INSERT INTO agent_office_additions (agent_id, additions, updated_at) VALUES (?1, ?2, 5)",
            params![id, document],
        )
        .expect("additions");
}

fn ids_renamed(rows: &AgentBackupRows) -> AgentBackupRows {
    let mut renamed = rows.clone();
    for project in &mut renamed.projects {
        project.id = format!("new-{}", project.id);
    }
    for agent in &mut renamed.agents {
        agent.id = format!("new-{}", agent.id);
        agent.project_id = agent.project_id.as_ref().map(|id| format!("new-{id}"));
        agent.parent_agent_id = agent.parent_agent_id.as_ref().map(|id| format!("new-{id}"));
    }
    renamed
        .task_sessions
        .retain(|session| !rows.temps.iter().any(|temp| temp.id == session.agent_id));
    for session in &mut renamed.task_sessions {
        session.id = format!("new-{}", session.id);
        session.agent_id = format!("new-{}", session.agent_id);
    }
    renamed
}

fn write_in_transaction(
    connection: &mut Connection,
    rows: &AgentBackupRows,
) -> Result<(), PersistenceError> {
    let transaction = connection.transaction().expect("begin");
    write(&transaction, rows)?;
    transaction.commit().expect("commit");
    Ok(())
}

#[test]
fn read_gives_the_carried_rows_and_none_of_a_temp() {
    let rows = read(&seeded_office()).expect("read");

    assert_eq!(rows.projects.len(), 3);
    assert_eq!(rows.agents.len(), 11);
    assert!(
        rows.agents.iter().all(|agent| agent.id != TEMP_AGENT),
        "a temp is not an agent row"
    );
    assert_eq!(
        rows.temps,
        vec![TempName {
            id: TEMP_AGENT.to_owned(),
            name: "Agent 12".to_owned()
        }]
    );
    let first = &rows.agents[0];
    assert_eq!(first.role.as_deref(), Some("ceo"));
    assert_eq!(first.flags, vec!["--fast".to_owned()]);
    assert_eq!(first.startup_prompt.as_deref(), Some("hi 1"));
    assert_eq!(
        first.env_names,
        vec!["TOKEN".to_owned(), "NO_VALUE".to_owned()]
    );
    let second = &rows.agents[1];
    assert_eq!(second.parent_agent_id.as_deref(), Some("agent-1"));
    assert_eq!(rows.agents[5].team_id.as_deref(), Some("team-1"));
    let worktree = &rows.agents[9];
    assert_eq!(worktree.worktree_repository.as_deref(), Some("/repo"));
    assert_eq!(worktree.worktree_folder.as_deref(), Some("/worktrees/ten"));
    assert_eq!(worktree.worktree_branch.as_deref(), Some("feature"));
    assert_eq!(rows.tasks.len(), 2);
}

#[test]
fn read_gives_the_archive_marks_of_an_archived_agent_only() {
    let rows = read(&seeded_office()).expect("read");

    let archived: Vec<_> = rows
        .agents
        .iter()
        .filter_map(|agent| Some((agent.id.as_str(), agent.archive.clone()?)))
        .collect();
    assert_eq!(
        archived,
        vec![(
            ARCHIVED_AGENT,
            ArchiveMarks {
                archived_at: ARCHIVED_AT,
                archived_by: "person".to_owned(),
                archive_set_id: "set-1".to_owned(),
            }
        )]
    );
}

#[test]
fn read_counts_the_environment_values_it_leaves_out() {
    let rows = read(&seeded_office()).expect("read");

    // Each carried agent holds one variable with a value and one without.
    assert_eq!(rows.environment_values_emptied, rows.agents.len() as u64);
}

#[test]
fn an_environment_value_never_leaves_the_store() {
    let rows = read(&seeded_office()).expect("read");

    assert!(
        !format!("{rows:?}").contains(ENV_VALUE),
        "no row holds an environment value"
    );
}

#[test]
fn a_task_session_of_a_temp_is_listed_by_read() {
    let rows = read(&seeded_office()).expect("read");

    let ids: Vec<_> = rows
        .task_sessions
        .iter()
        .map(|s| s.agent_id.as_str())
        .collect();
    assert_eq!(ids, vec!["agent-1", TEMP_AGENT]);
}

#[test]
fn write_reproduces_every_carried_value_with_new_ids() {
    let source = read(&seeded_office()).expect("read");
    let rows = ids_renamed(&source);
    let mut target = new_database();

    write_in_transaction(&mut target, &rows).expect("write");

    let again = read(&target).expect("read back");
    assert_eq!(again.projects, rows.projects);
    let carried_agents: Vec<_> = rows
        .agents
        .iter()
        .cloned()
        .map(|mut agent| {
            agent.worktree_repository = None;
            agent.worktree_folder = None;
            agent.worktree_branch = None;
            agent
        })
        .collect();
    assert_eq!(again.agents, carried_agents);
    assert_eq!(again.tasks, rows.tasks);
    assert_eq!(again.task_sessions, rows.task_sessions);
    assert_eq!(again.task_sessions.len(), 1);
    assert!(
        again
            .agents
            .iter()
            .all(|agent| !source.agents.iter().any(|old| old.id == agent.id)),
        "every agent has a new id"
    );
}

#[test]
fn imported_agents_are_stopped_on_the_one_machine_with_no_value_and_a_fresh_version() {
    let mut target = new_database();
    write_in_transaction(
        &mut target,
        &ids_renamed(&read(&seeded_office()).expect("read")),
    )
    .expect("write");

    let (stopped, on_machine, version, task_text): (i64, i64, i64, i64) = target
        .query_row(
            "SELECT sum(status = 'stopped'), sum(machine_id = ?1), sum(definition_version = 1), \
             sum(task_text IS NULL) FROM agent_agents",
            [MACHINE_ID],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .expect("columns");
    assert_eq!((stopped, on_machine, version, task_text), (11, 11, 11, 11));
    let additions: String = target
        .query_row(
            "SELECT additions FROM agent_office_additions LIMIT 1",
            [],
            |row| row.get(0),
        )
        .expect("additions");
    assert!(additions.contains(r#"["TOKEN",null]"#), "{additions}");
    assert!(!additions.contains(ENV_VALUE));
}

#[test]
fn write_keeps_a_task_id_and_makes_its_session_not_reopenable() {
    let mut target = new_database();
    write_in_transaction(
        &mut target,
        &ids_renamed(&read(&seeded_office()).expect("read")),
    )
    .expect("write");

    let task_ids: Vec<String> = target
        .prepare("SELECT task_id FROM agent_tasks ORDER BY rowid")
        .expect("prepare")
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    assert_eq!(task_ids, vec!["T-1".to_owned(), "t-Two".to_owned()]);
    let (can_reopen, cli_session, submitted): (i64, Option<String>, Option<i64>) = target
        .query_row(
            "SELECT can_reopen, cli_session_id, submitted_at FROM agent_task_sessions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("session");
    assert_eq!((can_reopen, cli_session, submitted), (0, None, None));
}

#[test]
fn settings_write_the_carried_keys_and_turn_the_structure_switch_off() {
    let mut target = new_database();
    let rows = AgentBackupRows {
        settings: vec![
            SettingRow {
                key: "temp_cap".to_owned(),
                value: "7".to_owned(),
            },
            SettingRow {
                key: "focus_shortcut".to_owned(),
                value: "Ctrl+K".to_owned(),
            },
        ],
        ..AgentBackupRows::default()
    };

    write_in_transaction(&mut target, &rows).expect("write");

    let stored: Vec<(String, String)> = target
        .prepare("SELECT key, value FROM agent_settings ORDER BY key")
        .expect("prepare")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    assert_eq!(
        stored,
        [("agents_change_structure", "off"), ("temp_cap", "7")]
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
    );
    let read_back = read(&seeded_office()).expect("read");
    let read_keys: Vec<_> = read_back.settings.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(read_keys, vec!["quiet_period_ms", "temp_cap"]);
}

#[test]
fn the_carried_keys_are_the_snapshot_lines() {
    let snapshot: Vec<&str> = CARRIED_SNAPSHOT
        .lines()
        .filter_map(|line| line.strip_prefix("setting "))
        .collect();

    assert_eq!(snapshot, CARRIED_SETTING_KEYS);
}

#[test]
fn a_failing_statement_leaves_the_database_as_it_was() {
    let mut target = new_database();
    let mut rows = ids_renamed(&read(&seeded_office()).expect("read"));
    let duplicate = AgentRow {
        id: "new-duplicate".to_owned(),
        ..rows.agents[0].clone()
    };
    rows.agents.push(duplicate);

    let outcome = write_in_transaction(&mut target, &rows);

    assert!(
        matches!(outcome, Err(PersistenceError::Storage(_))),
        "the second name key fails"
    );
    let held = kinds_present(&target).expect("kinds");
    assert!(held.is_empty(), "nothing stays: {held:?}");
}

#[test]
fn kinds_present_names_each_kind_that_exists() {
    assert_eq!(
        kinds_present(&seeded_office()).expect("kinds"),
        vec!["agents", "projects", "tasks"]
    );
    let none = kinds_present(&new_database()).expect("kinds");
    assert!(none.is_empty(), "an empty office holds no kind: {none:?}");
}
