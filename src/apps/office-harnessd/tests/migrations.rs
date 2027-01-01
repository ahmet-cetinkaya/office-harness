// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use agent_infrastructure::persistence::{LEDGER_TABLE, PRE_MIGRATION_CHECKS, SCRIPTS};
use board_infrastructure::persistence::{LEDGER_TABLE as BOARD_LEDGER, SCRIPTS as BOARD_SCRIPTS};
use hierarchy_infrastructure::persistence::migrations::{
    LEDGER_TABLE as HIERARCHY_LEDGER, SCRIPTS as HIERARCHY_SCRIPTS,
};
use office_harnessd::bootstrap::{StartupError, run_migrations};
use rusqlite::Connection;
use template_infrastructure::persistence::{
    LEDGER_TABLE as TEMPLATE_LEDGER, SCRIPTS as TEMPLATE_SCRIPTS,
};

fn schema_dump(connection: &Connection) -> Vec<(String, String)> {
    let mut statement = connection
        .prepare("SELECT name, sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
        .expect("prepare");
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

/// The ledger versions after every script ran: 1, 2, and so on.
fn all_versions() -> Vec<i64> {
    (1..).take(SCRIPTS.len()).collect()
}

fn ledger_versions(connection: &Connection) -> Vec<i64> {
    let mut statement = connection
        .prepare(&format!(
            "SELECT version FROM {LEDGER_TABLE} ORDER BY version"
        ))
        .expect("prepare");
    statement
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

#[test]
fn a_ledger_at_an_older_version_migrates_forward_without_data_loss() {
    let mut connection = Connection::open_in_memory().expect("database");
    assert_eq!(
        run_migrations(&mut connection, LEDGER_TABLE, &SCRIPTS[..1], &[]).expect("v1"),
        1
    );
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at)
             VALUES ('a1', 'Ana', 'ana', 'claude', '/work', 'm1', 'stopped', 1);",
        )
        .expect("data at version 1");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    assert_eq!(applied, SCRIPTS.len() - 1);
    assert_eq!(ledger_versions(&connection), all_versions());
    let agent_name: String = connection
        .query_row("SELECT name FROM agent_agents WHERE id = 'a1'", [], |row| {
            row.get(0)
        })
        .expect("agent kept");
    assert_eq!(agent_name, "Ana");
    connection
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES ('quiet_period_ms', '1')",
            [],
        )
        .expect("version 2 table exists");
}

#[test]
fn a_name_key_that_differs_only_by_case_is_refused() {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("current");
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_projects (id, name, name_key, folder) VALUES ('p1', 'Web', 'web', '/w');
             INSERT INTO agent_agents (id, name, name_key, command, machine_id, status, created_at)
             VALUES ('a1', 'Ana', 'ana', 'claude', 'm1', 'stopped', 1);",
        )
        .expect("first rows");

    let project = connection.execute(
        "INSERT INTO agent_projects (id, name, name_key, folder) VALUES ('p2', 'WEB', 'WEB', '/w')",
        [],
    );
    let agent = connection.execute(
        "INSERT INTO agent_agents (id, name, name_key, command, machine_id, status, created_at)
         VALUES ('a2', 'ANA', 'ANA', 'claude', 'm1', 'stopped', 1)",
        [],
    );

    assert!(project.is_err(), "project key ignores case");
    assert!(agent.is_err(), "agent key ignores case");
}

#[test]
fn a_second_run_changes_nothing() {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("first run");
    let schema = schema_dump(&connection);
    let ledger: Vec<(i64, i64)> = connection
        .prepare(&format!("SELECT version, applied_at FROM {LEDGER_TABLE}"))
        .expect("prepare")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("second run");

    assert_eq!(applied, 0);
    assert_eq!(schema_dump(&connection), schema);
    let ledger_after: Vec<(i64, i64)> = connection
        .prepare(&format!("SELECT version, applied_at FROM {LEDGER_TABLE}"))
        .expect("prepare")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    assert_eq!(ledger_after, ledger);
}

#[test]
fn a_failing_script_rolls_back_and_keeps_the_previous_version() {
    let mut connection = Connection::open_in_memory().expect("database");
    let scripts = [
        "CREATE TABLE agent_a (id TEXT);",
        "CREATE TABLE agent_b (id TEXT); SELECT nonsense FROM nowhere;",
    ];

    run_migrations(&mut connection, LEDGER_TABLE, &scripts[..1], &[]).expect("version 1");

    let error = run_migrations(&mut connection, LEDGER_TABLE, &scripts, &[]).expect_err("fails");

    assert!(
        matches!(error, StartupError::Migration { version: 2, .. }),
        "{error}"
    );
    assert_eq!(ledger_versions(&connection), [1]);
    let has_table_b: i64 = connection
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name = 'agent_b'",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(has_table_b, 0);
}

#[test]
fn a_database_newer_than_the_server_is_refused() {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("current");

    let error =
        run_migrations(&mut connection, LEDGER_TABLE, &SCRIPTS[..1], &[]).expect_err("downgrade");

    assert!(
        matches!(
            error,
            StartupError::DatabaseTooNew {
                found,
                supported: 1,
                ..
            } if usize::try_from(found).is_ok_and(|found| found == SCRIPTS.len())
        ),
        "{error}"
    );
}

#[test]
fn each_module_keeps_its_own_ledger() {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("agent");

    run_migrations(
        &mut connection,
        "terminal_schema_version",
        &["CREATE TABLE terminal_x (id TEXT);"],
        &[],
    )
    .expect("terminal");

    assert_eq!(ledger_versions(&connection), all_versions());
}

#[test]
fn an_office_from_before_templates_gains_the_template_table_and_keeps_its_agents() {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, PRE_MIGRATION_CHECKS).expect("agent");
    let agent_tables = schema_dump(&connection);

    let applied =
        run_migrations(&mut connection, TEMPLATE_LEDGER, TEMPLATE_SCRIPTS, &[]).expect("template");

    assert_eq!(applied, TEMPLATE_SCRIPTS.len());
    connection
        .execute_batch(
            "INSERT INTO template_templates (id, name, name_key, kind, body, updated_at) \
             VALUES ('t1', 'T', 't', 'agent', '{}', 1)",
        )
        .expect("template table exists");
    let kept: Vec<_> = schema_dump(&connection)
        .into_iter()
        .filter(|entry| agent_tables.contains(entry))
        .collect();
    assert_eq!(kept, agent_tables, "the agent tables are unchanged");
    let again =
        run_migrations(&mut connection, TEMPLATE_LEDGER, TEMPLATE_SCRIPTS, &[]).expect("again");
    assert_eq!(again, 0);
}

#[test]
fn a_ledger_name_that_is_not_a_plain_table_name_is_refused() {
    let mut connection = Connection::open_in_memory().expect("database");

    let error = run_migrations(&mut connection, "x; DROP TABLE y", &[], &[]).expect_err("refused");

    assert!(
        matches!(error, StartupError::InvalidLedgerName(_)),
        "{error}"
    );
}

/// A database at version 3 with one machine, so agent rows can reference it.
fn version_three_with(project_keys: &[(&str, &str)], agent_keys: &[(&str, &str)]) -> Connection {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, &SCRIPTS[..3], &[]).expect("version 3");
    connection
        .execute_batch("INSERT INTO agent_machines (id, name) VALUES ('m1', 'host')")
        .expect("machine");
    for (index, (name, name_key)) in project_keys.iter().enumerate() {
        let id = format!("p{}", index + 1);
        connection
            .execute(
                "INSERT INTO agent_projects (id, name, name_key, folder) VALUES (?1, ?2, ?3, '/w')",
                rusqlite::params![id, name, name_key],
            )
            .expect("project row");
    }
    for (index, (name, name_key)) in agent_keys.iter().enumerate() {
        let id = format!("a{}", index + 1);
        connection
            .execute(
                "INSERT INTO agent_agents (id, name, name_key, command, machine_id, status, created_at)
                 VALUES (?1, ?2, ?3, 'claude', 'm1', 'stopped', 1)",
                rusqlite::params![id, name, name_key],
            )
            .expect("agent row");
    }
    connection
}

#[test]
fn a_database_with_ascii_case_duplicate_name_keys_stops_before_version_four() {
    let mut connection = version_three_with(
        &[("Web", "web"), ("WEB", "WEB")],
        &[("Ana", "ana"), ("ANA", "ANA")],
    );

    let error = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, PRE_MIGRATION_CHECKS)
        .expect_err("collisions");

    let text = error.to_string();
    for fragment in [
        "agent_schema_version",
        "4",
        "agent_projects",
        "p1",
        "Web",
        "p2",
        "WEB",
        "agent_agents",
        "a1",
        "Ana",
        "a2",
        "ANA",
        "rename or delete",
    ] {
        assert!(text.contains(fragment), "missing {fragment} in: {text}");
    }
    assert_eq!(ledger_versions(&connection), [1, 2, 3]);
    let rows: i64 = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM agent_projects) + (SELECT COUNT(*) FROM agent_agents)",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(rows, 4, "the failed start must keep every row");
}

#[test]
fn a_database_without_duplicate_name_keys_migrates_to_version_five() {
    let mut connection = version_three_with(&[("Web", "web")], &[("Ana", "ana")]);

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, PRE_MIGRATION_CHECKS)
        .expect("migrates");

    assert_eq!(applied, SCRIPTS.len() - 3);
    assert_eq!(ledger_versions(&connection), all_versions());
}

#[test]
fn name_keys_that_differ_outside_ascii_case_migrate_to_version_five() {
    let mut connection = version_three_with(
        &[("Ana", "äna"), ("ANA", "ÄNA")],
        &[("Äna", "äna"), ("ÄNA", "ÄNA")],
    );

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, PRE_MIGRATION_CHECKS)
        .expect("migrates");

    assert_eq!(applied, SCRIPTS.len() - 3);
    assert_eq!(ledger_versions(&connection), all_versions());
}

#[test]
fn an_office_at_agent_version_five_upgrades_with_every_agent_and_no_task() {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, &SCRIPTS[..5], &[]).expect("version 5");
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at)
             VALUES ('a1', 'Ana', 'ana', 'claude', '/work', 'm1', 'stopped', 1),
                    ('a2', 'Ben', 'ben', 'claude', '/work', 'm1', 'exited', 2);",
        )
        .expect("agents at version 5");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("upgrade");

    assert_eq!(applied, SCRIPTS.len() - 5);
    assert_eq!(ledger_versions(&connection), all_versions());
    let agents_without_task: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM agent_agents \
             WHERE task_text IS NULL AND task_set_at IS NULL AND task_source IS NULL",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(agents_without_task, 2);
}

#[test]
fn an_office_from_before_own_worktrees_keeps_every_agent_without_one() {
    const WORKTREE_VERSION: usize = 7;
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..WORKTREE_VERSION - 1],
        &[],
    )
    .expect("version 6");
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at)
             VALUES ('a1', 'Ana', 'ana', 'claude', '/work', 'm1', 'stopped', 1);",
        )
        .expect("data at version 6");

    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    let worktree: (Option<String>, String) = connection
        .query_row(
            "SELECT worktree_folder, name FROM agent_agents WHERE id = 'a1'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("agent kept");
    assert_eq!(worktree, (None, "Ana".to_owned()));
}

#[test]
fn an_office_from_before_session_processes_keeps_its_sessions_and_stores_none() {
    const SESSION_PROCESSES_VERSION: usize = 8;
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..SESSION_PROCESSES_VERSION - 1],
        &[],
    )
    .expect("version 7");
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at)
             VALUES ('a1', 'Ana', 'ana', 'claude', '/work', 'm1', 'running', 1);
             INSERT INTO agent_sessions (id, agent_id, additions_snapshot, started_at)
             VALUES ('s1', 'a1', '{}', 1);",
        )
        .expect("data at version 7");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    // Every script from version 8 on runs once, the later ones included.
    assert_eq!(applied, SCRIPTS.len() - (SESSION_PROCESSES_VERSION - 1));
    assert_eq!(ledger_versions(&connection), all_versions());
    let (sessions, processes, capped): (i64, i64, i64) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM agent_sessions), \
             (SELECT COUNT(*) FROM agent_session_processes), \
             (SELECT helpers_capped FROM agent_sessions WHERE id = 's1')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("counts");
    assert_eq!((sessions, processes, capped), (1, 0, 0));
}

#[test]
fn the_board_ledger_creates_the_card_table_and_runs_once() {
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("agent");

    let first = run_migrations(&mut connection, BOARD_LEDGER, BOARD_SCRIPTS, &[]).expect("board");
    let second = run_migrations(&mut connection, BOARD_LEDGER, BOARD_SCRIPTS, &[]).expect("again");

    assert_eq!((first, second), (BOARD_SCRIPTS.len(), 0));
    assert_eq!(BOARD_LEDGER, "board_schema_version");
    connection
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version) \
             VALUES ('c1', 'task', '', 'todo', 1, 1)",
            [],
        )
        .expect("card table exists");
    let board_versions: Vec<i64> = connection
        .prepare(&format!(
            "SELECT version FROM {BOARD_LEDGER} ORDER BY version"
        ))
        .expect("prepare")
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    // One ledger row per script of the board module, in order.
    let expected: Vec<i64> = (1..=BOARD_SCRIPTS.len())
        .map(|version| i64::try_from(version).expect("version"))
        .collect();
    assert_eq!(board_versions, expected);
}

#[test]
fn an_office_from_before_the_archive_keeps_every_agent_team_hold_and_task_row_active() {
    const ARCHIVE_VERSION: usize = 15;
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..ARCHIVE_VERSION - 1],
        &[],
    )
    .expect("version 14");
    run_migrations(&mut connection, HIERARCHY_LEDGER, HIERARCHY_SCRIPTS, &[]).expect("hierarchy");
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at, role, parent_agent_id, team_id)
             VALUES ('lead', 'Lena', 'lena', 'claude', '/work', 'm1', 'stopped', 1, 'lead', NULL, 't1'),
                    ('member', 'Mo', 'mo', 'claude', '/work', 'm1', 'running', 2, 'member', 'lead', 't1'),
                    ('loner', 'Lo', 'lo', 'claude', '/work', 'm1', 'stopped', 3, NULL, NULL, NULL);
             INSERT INTO hierarchy_teams (id, name, name_key, lead_agent_id) VALUES ('t1', 'Core', 'core', 'lead');
             INSERT INTO hierarchy_team_members (agent_id, team_id, joined_at) VALUES ('lead', 't1', 1), ('member', 't1', 1);
             INSERT INTO hierarchy_holds (scope, set_by, reason, since) VALUES ('lead', 'user', 'pause', 5);
             INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', 'fix login', 1);
             INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, name_in_cli, can_reopen, started_at, last_used_at)
             VALUES ('ts1', 'member', 'T-1', 'fix login', 1, 1, 1, 1);
             INSERT INTO agent_task_deliveries (id, task_id, sender_agent_id, target_agent_id, task_session_id, accepted_at)
             VALUES ('d1', 'T-1', 'lead', 'member', 'ts1', 1);",
        )
        .expect("data at version 14");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    assert_eq!(applied, SCRIPTS.len() - (ARCHIVE_VERSION - 1));
    assert_eq!(ledger_versions(&connection), all_versions());
    let (agents, active, teams, holds, members): (i64, i64, i64, i64, i64) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM agent_agents), \
             (SELECT COUNT(*) FROM agent_agents WHERE archived_at IS NULL \
              AND archived_by IS NULL AND archive_set_id IS NULL), \
             (SELECT COUNT(*) FROM hierarchy_teams), \
             (SELECT COUNT(*) FROM hierarchy_holds), \
             (SELECT COUNT(*) FROM agent_agents WHERE team_id = 't1' AND role IS NOT NULL)",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .expect("counts");
    assert_eq!((agents, active, teams, holds, members), (3, 3, 1, 1, 2));
    let (tasks, task_sessions, open_deliveries): (i64, i64, i64) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM agent_tasks), \
             (SELECT COUNT(*) FROM agent_task_sessions), \
             (SELECT COUNT(*) FROM agent_task_deliveries WHERE ended_at IS NULL)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("task rows");
    assert_eq!((tasks, task_sessions, open_deliveries), (1, 1, 1));
    let archive_index: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = 'agent_agents_archive_set'",
            [],
            |row| row.get(0),
        )
        .expect("index");
    assert_eq!(archive_index, 1);
}

#[test]
fn an_office_from_before_approved_settings_copies_the_current_command_and_folder_of_every_agent() {
    const APPROVED_VERSION: usize = 17;
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..APPROVED_VERSION - 1],
        &[],
    )
    .expect("version 15");
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at, temp_objective, temp_creator)
             VALUES ('plain', 'Pia', 'pia', 'claude --model x', '/work', 'm1', 'stopped', 1, NULL, NULL),
                    ('nofolder', 'Nia', 'nia', 'codex', NULL, 'm1', 'stopped', 2, NULL, NULL),
                    ('temp', 'Tim 1', 'tim 1', 'claude', '/tmp/t', 'm1', 'working', 3, 'fix it', 'user');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at, archived_at, archived_by, archive_set_id)
             VALUES ('old', 'Olga', 'olga', 'gemini', '/old', 'm1', 'stopped', 4, 9, 'user', 's1');",
        )
        .expect("data at version 15");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    assert_eq!(applied, SCRIPTS.len() - (APPROVED_VERSION - 1));
    assert_eq!(ledger_versions(&connection), all_versions());
    let rows: Vec<(String, String, Option<String>, String)> = connection
        .prepare("SELECT id, approved_command, approved_folder, command FROM agent_agents ORDER BY created_at")
        .expect("prepare")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    let approved: Vec<(&str, &str, Option<&str>)> = rows
        .iter()
        .map(|(id, command, folder, _)| (id.as_str(), command.as_str(), folder.as_deref()))
        .collect();
    assert_eq!(
        approved,
        [
            ("plain", "claude --model x", Some("/work")),
            ("nofolder", "codex", Some("")),
            ("temp", "claude", Some("/tmp/t")),
            ("old", "gemini", Some("/old")),
        ]
    );
    let marked: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM agent_agents WHERE agent_command_by IS NOT NULL \
             OR agent_command_at IS NOT NULL OR agent_folder_by IS NOT NULL \
             OR agent_folder_at IS NOT NULL OR pending_command IS NOT NULL \
             OR pending_folder IS NOT NULL OR pending_item_id IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .expect("marks");
    assert_eq!(marked, 0);
}

#[test]
fn an_office_from_before_the_system_prompt_keeps_every_agent_on_its_default_text() {
    let system_prompt_version = SCRIPTS.len();
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..system_prompt_version - 1],
        &[],
    )
    .expect("the version before");
    connection
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, machine_id, status, created_at)
             VALUES ('a1', 'Ana', 'ana', 'claude', 'm1', 'stopped', 1);",
        )
        .expect("data before");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    assert_eq!(applied, 1);
    let (without_text, expert_mode): (bool, i64) = connection
        .query_row(
            "SELECT system_prompt IS NULL, is_expert_mode FROM agent_agents",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("agent");
    assert!(without_text);
    assert_eq!(expert_mode, 0);
    let refused = connection.execute("UPDATE agent_agents SET is_expert_mode = 2", []);
    assert!(refused.is_err(), "the flag holds 0 or 1 only");
}

#[test]
fn an_office_from_before_the_briefing_keeps_every_agent_with_no_persona() {
    const BRIEFING_VERSION: usize = 16;
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..BRIEFING_VERSION - 1],
        &[],
    )
    .expect("version 15");
    connection
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at, definition_version)
             VALUES ('a1', 'Ana', 'ana', 'claude', '/work', 'm1', 'stopped', 1, 3),
                    ('a2', 'Bo', 'bo', 'claude', '/work', 'm1', 'working', 2, 1);",
        )
        .expect("data at version 15");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    assert_eq!(applied, SCRIPTS.len() - (BRIEFING_VERSION - 1));
    let (agents, without_persona, versions): (i64, i64, i64) = connection
        .query_row(
            "SELECT COUNT(*), SUM(persona IS NULL), SUM(definition_version) FROM agent_agents",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("agents");
    assert_eq!((agents, without_persona, versions), (2, 2, 4));
    connection
        .execute(
            "INSERT INTO agent_given_briefings (agent_id, text, given_at, way, source) \
             VALUES ('a1', 'You are Ana.', 5, 'first_prompt', 'session_start')",
            [],
        )
        .expect("a given briefing");
    let wrong_way = connection.execute(
        "INSERT INTO agent_given_briefings (agent_id, text, given_at, way, source) \
         VALUES ('a2', '', 5, 'shouted', 'session_start')",
        [],
    );
    assert!(wrong_way.is_err(), "the way is checked");
    connection
        .execute("DELETE FROM agent_agents WHERE id = 'a1'", [])
        .expect("delete");
    let briefings: i64 = connection
        .query_row("SELECT COUNT(*) FROM agent_given_briefings", [], |row| {
            row.get(0)
        })
        .expect("briefings");
    assert_eq!(briefings, 0, "the briefing goes with its agent");
}

#[test]
fn an_office_from_before_keep_awake_keeps_every_agent_with_the_switch_on() {
    const KEEP_AWAKE_VERSION: usize = 18;
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..KEEP_AWAKE_VERSION - 1],
        &[],
    )
    .expect("version 17");
    connection
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, status, created_at, definition_version)
             VALUES ('a1', 'Ana', 'ana', 'claude', '/work', 'm1', 'stopped', 1, 3),
                    ('a2', 'Bo', 'bo', 'claude', '/work', 'm1', 'working', 2, 1);",
        )
        .expect("data at version 17");

    let applied = run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    assert_eq!(applied, SCRIPTS.len() - (KEEP_AWAKE_VERSION - 1));
    assert_eq!(ledger_versions(&connection), all_versions());
    let (agents, switched_on, versions): (i64, i64, i64) = connection
        .query_row(
            "SELECT COUNT(*), SUM(keep_awake = 1), SUM(definition_version) FROM agent_agents",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("agents");
    assert_eq!((agents, switched_on, versions), (2, 2, 4));
    let not_a_switch =
        connection.execute("UPDATE agent_agents SET keep_awake = 2 WHERE id = 'a1'", []);
    assert!(not_a_switch.is_err(), "the switch is 0 or 1");
    connection
        .execute("INSERT INTO agent_keep_awake (agent_id) VALUES ('a1')", [])
        .expect("a state row");
    let (short_runs, last_start_at, gave_up, in_flight): (i64, Option<i64>, i64, i64) = connection
        .query_row(
            "SELECT short_runs, last_start_at, gave_up, in_flight FROM agent_keep_awake",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .expect("defaults");
    assert_eq!(
        (short_runs, last_start_at, gave_up, in_flight),
        (0, None, 0, 0)
    );
    let too_many = connection.execute(
        "INSERT INTO agent_keep_awake (agent_id, short_runs) VALUES ('a2', 4)",
        [],
    );
    assert!(too_many.is_err(), "short runs stop at 3");
    connection
        .execute("DELETE FROM agent_agents WHERE id = 'a1'", [])
        .expect("delete");
    let rows: i64 = connection
        .query_row("SELECT COUNT(*) FROM agent_keep_awake", [], |row| {
            row.get(0)
        })
        .expect("rows");
    assert_eq!(rows, 0, "the state goes with its agent");
}

/// A row from before the change note may have lost that its session holds a
/// typed text, so it counts as one that does (0106/FR-001).
#[test]
fn a_given_briefing_from_before_the_change_note_counts_as_typed_into_the_session() {
    const TYPED_TEXT_VERSION: usize = 23;
    let mut connection = Connection::open_in_memory().expect("database");
    run_migrations(
        &mut connection,
        LEDGER_TABLE,
        &SCRIPTS[..TYPED_TEXT_VERSION - 1],
        &[],
    )
    .expect("the version before");
    connection
        .execute_batch(
            "INSERT INTO agent_machines (id, name) VALUES ('m1', 'host');
             INSERT INTO agent_agents (id, name, name_key, command, machine_id, status, created_at)
             VALUES ('old', 'Ana', 'ana', 'claude', 'm1', 'stopped', 1),
                    ('new', 'Bo', 'bo', 'claude', 'm1', 'stopped', 1),
                    ('typed', 'Cem', 'cem', 'claude', 'm1', 'stopped', 1);
             INSERT INTO agent_given_briefings (agent_id, text, given_at, way, source, parts)
             VALUES ('old', 'You are Ana.', 5, 'start_instructions', 'session_start', NULL),
                    ('new', 'You are Bo.', 5, 'start_instructions', 'session_start', '[]'),
                    ('typed', 'You are Cem.', 5, 'typed', 'session_start', '[]');",
        )
        .expect("rows before");

    run_migrations(&mut connection, LEDGER_TABLE, SCRIPTS, &[]).expect("forward");

    let holds_typed_text = |agent: &str| -> bool {
        connection
            .query_row(
                "SELECT has_typed_text FROM agent_given_briefings WHERE agent_id = ?1",
                [agent],
                |row| row.get(0),
            )
            .expect("row")
    };
    assert_eq!(
        ["old", "new", "typed"].map(holds_typed_text),
        [true, false, true]
    );
}
