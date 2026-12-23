// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use agent_infrastructure::persistence::SCRIPTS;
use agent_infrastructure::persistence::backup_store;
use kernel::AgentId;
use rusqlite::{Connection, params};

use super::*;

const MACHINE_ID: &str = "machine-1";
const ENV_VALUE: &str = "value-that-must-not-leave";

struct Exported {
    projects: Vec<Project>,
    agents: Vec<Agent>,
    tasks: Vec<Task>,
    task_sessions: Vec<TaskSession>,
    settings: Settings,
}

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

fn insert_agent(connection: &Connection, id: &str, name: &str, parent: Option<&str>, temp: bool) {
    connection
        .execute(
            "INSERT INTO agent_agents (id, name, name_key, command, working_folder, machine_id, \
             status, created_at, role, parent_agent_id, worktree_repository, worktree_base, \
             worktree_branch, worktree_folder, temp_objective, temp_creator) \
             VALUES (?1, ?2, ?3, 'claude', '/worktrees/b/sub', ?4, 'running', 50, ?5, ?6, \
             '/repo', 'main', 'feature', '/worktrees/b', ?7, ?8)",
            params![
                id,
                name,
                name.to_lowercase(),
                MACHINE_ID,
                parent.map(|_| "member").or(Some("ceo")),
                parent,
                temp.then_some("goal"),
                temp.then_some("user"),
            ],
        )
        .expect("agent");
    connection
        .execute(
            "INSERT INTO agent_office_additions (agent_id, additions, updated_at) VALUES (?1, ?2, 1)",
            params![
                id,
                format!(
                    r#"{{"flags":["--x"],"env":[["TOKEN","{ENV_VALUE}"]],"startup_prompt":"go"}}"#
                )
            ],
        )
        .expect("additions");
}

fn seeded_office(temp_id: &str) -> Connection {
    let connection = new_database();
    connection
        .execute(
            "INSERT INTO agent_projects (id, name, name_key, folder) VALUES ('proj-1', 'Docs', 'docs', '/docs')",
            [],
        )
        .expect("project");
    insert_agent(&connection, "agent-1", "Boss", None, false);
    insert_agent(&connection, "agent-2", "Bee", Some("agent-1"), false);
    insert_agent(&connection, "agent-3", "Orphan", Some(temp_id), false);
    insert_agent(&connection, temp_id, "Tempy", Some("agent-1"), true);
    connection
        .execute(
            "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', 'Fix', 9)",
            [],
        )
        .expect("task");
    connection
        .execute(
            "INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, name_in_cli, \
             can_reopen, started_at, last_used_at) VALUES \
             ('s-1', 'agent-2', 'T-1', 'one', 1, 0, 1, 2), ('s-2', ?1, 'T-1', 'two', 0, 0, 3, 4)",
            [temp_id],
        )
        .expect("sessions");
    connection
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES ('temp_cap', '7'), ('last_view', 'board')",
            [],
        )
        .expect("settings");
    connection
}

fn export_all(connection: &Connection) -> (Exported, ExportRefs) {
    let rows = backup_store::read(connection).expect("read");
    let mut refs = ExportRefs::default();
    let projects = export_projects(&rows, &mut refs);
    let agents = export_agents(&rows, &refs, &HashMap::new());
    let (tasks, task_sessions) = export_tasks(&rows, &refs);
    let settings = export_settings(&rows).expect("settings");
    (
        Exported {
            projects,
            agents,
            tasks,
            task_sessions,
            settings,
        },
        refs,
    )
}

fn new_ids(exported: &Exported) -> ImportIds {
    let mut ids = ImportIds::default();
    for project in &exported.projects {
        ids.projects
            .insert(project.reference.clone(), AgentId::generate().to_string());
    }
    for agent in &exported.agents {
        ids.agents
            .insert(agent.reference.clone(), AgentId::generate().to_string());
    }
    ids
}

fn imported_rows(exported: &Exported, ids: &ImportIds) -> AgentBackupRows {
    import_agents(
        &exported.projects,
        &exported.agents,
        &exported.tasks,
        &exported.task_sessions,
        &exported.settings,
        ids,
    )
    .expect("import")
}

#[test]
fn export_gives_refs_in_rowid_order_and_names_each_temp() {
    let (exported, refs) = export_all(&seeded_office("agent-9"));

    assert_eq!(exported.projects[0].reference, "p1");
    let references: Vec<_> = exported
        .agents
        .iter()
        .map(|a| a.reference.as_str())
        .collect();
    assert_eq!(references, vec!["a1", "a2", "a3"]);
    assert_eq!(
        refs.not_carried_agent_names
            .get("agent-9")
            .map(String::as_str),
        Some("Tempy")
    );
    assert_eq!(exported.agents[1].parent, Link::Ref("a1".to_owned()));
    assert_eq!(
        exported.agents[2].parent,
        Link::NotCarried("Tempy".to_owned())
    );
}

#[test]
fn export_keeps_names_only_and_the_repository_folder_of_a_worktree() {
    let (exported, _) = export_all(&seeded_office("agent-9"));

    let agent = &exported.agents[0];
    assert_eq!(agent.env_names, vec!["TOKEN".to_owned()]);
    assert!(!format!("{:?}", exported.agents).contains(ENV_VALUE));
    let repository_folder = Path::new("/repo").join("sub");
    assert_eq!(
        agent.working_folder.as_deref(),
        Some(repository_folder.to_string_lossy().as_ref())
    );
    assert_eq!(agent.worktree_branch.as_deref(), Some("feature"));
    assert_eq!(agent.role, Some(AgentRole::Ceo));
}

#[test]
fn an_agent_at_the_root_of_its_worktree_exports_the_repository_folder_as_it_is() {
    let connection = seeded_office("agent-9");
    connection
        .execute(
            "UPDATE agent_agents SET working_folder = worktree_folder WHERE id = 'agent-1'",
            [],
        )
        .expect("root of the worktree");

    let (exported, _) = export_all(&connection);

    assert_eq!(exported.agents[0].working_folder.as_deref(), Some("/repo"));
}

#[test]
fn a_session_of_a_temp_is_exported_not_carried_and_not_imported() {
    let (exported, _) = export_all(&seeded_office("agent-9"));

    assert_eq!(exported.task_sessions.len(), 2);
    assert_eq!(
        exported.task_sessions[1].agent,
        Link::NotCarried("Tempy".to_owned())
    );
    let rows = imported_rows(&exported, &new_ids(&exported));
    assert_eq!(rows.task_sessions.len(), 1);
    assert_eq!(rows.task_sessions[0].session_name, "one");
}

#[test]
fn an_agent_whose_parent_is_not_carried_gets_no_place() {
    let (exported, _) = export_all(&seeded_office("agent-9"));
    let mut ids = new_ids(&exported);
    ids.teams.insert("t1".to_owned(), "team-new".to_owned());
    let mut agents = exported.agents.clone();
    agents[2].team = Some("t1".to_owned());
    agents[2].role = Some(AgentRole::Member);

    let rows = import_agent_rows(&agents, &ids);

    assert_eq!(
        (&rows[2].role, &rows[2].parent_agent_id, &rows[2].team_id),
        (&None, &None, &None)
    );
    assert_eq!(rows[1].parent_agent_id.as_ref(), ids.agents.get("a1"));
}

#[test]
fn a_round_trip_through_a_new_database_exports_the_same_records() {
    let (exported, _) = export_all(&seeded_office("agent-9"));
    let ids = new_ids(&exported);
    let rows = imported_rows(&exported, &ids);
    let mut target = new_database();
    let transaction = target.transaction().expect("begin");
    backup_store::write(&transaction, &rows).expect("write");
    transaction.commit().expect("commit");

    let (again, _) = export_all(&target);

    assert_eq!(again.projects, exported.projects);
    assert_eq!(again.tasks, exported.tasks);
    assert_eq!(again.settings, exported.settings);
    assert_eq!(again.settings.temp_cap.as_deref(), Some("7"));
    assert_eq!(again.task_sessions.len(), 1);
    for (before, after) in exported.agents.iter().zip(&again.agents) {
        assert_eq!(after.name, before.name);
        assert_eq!(after.flags, before.flags);
        assert_eq!(after.env_names, before.env_names);
        assert_eq!(after.startup_prompt, before.startup_prompt);
        assert_eq!(after.created_at, before.created_at);
    }
    assert_eq!(again.agents[1].parent, Link::Ref("a1".to_owned()));
    assert_eq!(again.agents[2].role, None);
    assert_eq!(again.agents[2].parent, Link::None);
}

/// A restore puts such a member back into its team (0098 SC-008), so the file
/// must not say that its parent was left out.
#[test]
fn an_archived_member_whose_parent_is_deleted_keeps_its_place_in_the_export() {
    let connection = seeded_office("agent-9");
    connection
        .execute(
            "UPDATE agent_agents SET parent_agent_id = 'deleted', archived_at = 1, \
             archived_by = 'user', archive_set_id = 'set' WHERE id = 'agent-2'",
            [],
        )
        .expect("archive");

    let (exported, _) = export_all(&connection);

    assert_eq!(exported.agents[1].parent, Link::None);
}
