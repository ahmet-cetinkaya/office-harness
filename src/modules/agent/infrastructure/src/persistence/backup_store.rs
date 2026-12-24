// SPDX-License-Identifier: AGPL-3.0-or-later

//! The agent module's part of an office backup (plan 0061, D2): reads the
//! carried agent data into plain rows and writes such rows into an empty
//! office inside a transaction that the caller owns. The rows name no
//! backup type; the host maps them to and from the export file.

use agent_domain::value_objects::{DisplayName, EnvEntry, OfficeAdditions, SettingKey};
use rusqlite::{Connection, Transaction, params};

use super::PersistenceError;
use super::additions_document::AdditionsDocument;

/// The settings keys that an export carries, the `setting` lines of the
/// format-version-1 snapshot. Every other key is left out on read and write.
pub const CARRIED_SETTING_KEYS: [&str; 20] = [
    "agents_edit_definitions",
    "agents_manage_schedules",
    "hook_status",
    "idle_sleep_minutes",
    "limit_board_changes_per_agent",
    "limit_creates_per_agent",
    "limit_directives_per_agent",
    "limit_directives_per_target",
    "limit_lifecycle_per_agent",
    "limit_reports_per_agent",
    "limit_schedule_changes_per_agent",
    "limit_schedules_per_agent",
    "limit_secret_reads_per_agent",
    "output_line_limit",
    "quiet_period_ms",
    "schedule_cap",
    "stop_grace_ms",
    "temp_cap",
    "temp_idle_minutes",
    "worktree_dependency_links",
];

const KIND_AGENTS: &str = "agents";
const KIND_PROJECTS: &str = "projects";
const KIND_TASKS: &str = "tasks";

/// The status that every imported agent starts in.
const STOPPED_STATUS: &str = "stopped";
/// The stored word of the role that has the keep-awake switch.
const CEO_ROLE: &str = "ceo";
const SWITCH_OFF: &str = "off";

/// Everything the agent module carries in a backup. Ids are stored ids: on
/// read the ones of this office, on write the new ones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AgentBackupRows {
    pub projects: Vec<ProjectRow>,
    /// Agents that are not temps, in rowid order.
    pub agents: Vec<AgentRow>,
    /// The ids and shown names of temps, so a link to one can become
    /// `not_carried`. Read only; `write` ignores it.
    pub temps: Vec<TempName>,
    pub tasks: Vec<TaskRow>,
    /// Every task session, including those of temps (the mapping drops them).
    pub task_sessions: Vec<TaskSessionRow>,
    /// Carried keys only, with their stored text.
    pub settings: Vec<SettingRow>,
    /// How many environment variables of the carried agents hold a value that
    /// the rows leave out. Read only; `write` ignores it.
    pub environment_values_emptied: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRow {
    pub id: String,
    pub name: String,
    pub folder: String,
}

/// An agent with its definition, office additions (environment names only),
/// own-worktree columns, place columns, and archive marks. `write` never writes the
/// worktree columns: an import does not make a worktree (A8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRow {
    pub id: String,
    pub name: String,
    pub command: String,
    pub working_folder: Option<String>,
    pub project_id: Option<String>,
    pub role: Option<String>,
    pub parent_agent_id: Option<String>,
    pub team_id: Option<String>,
    pub created_at: i64,
    pub flags: Vec<String>,
    pub startup_prompt: Option<String>,
    pub env_names: Vec<String>,
    pub worktree_repository: Option<String>,
    pub worktree_folder: Option<String>,
    pub worktree_branch: Option<String>,
    pub archive: Option<ArchiveMarks>,
}

/// The archive columns of an archived agent (0044). Its place columns stay
/// as its last place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveMarks {
    pub archived_at: i64,
    pub archived_by: String,
    pub archive_set_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TempName {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRow {
    pub task_id: String,
    pub name: String,
    pub first_sent_at: i64,
}

/// A task session without its CLI session id and submit time; `write` makes
/// it not reopenable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSessionRow {
    pub id: String,
    pub agent_id: String,
    pub task_id: String,
    pub session_name: String,
    pub name_in_cli: bool,
    pub started_at: i64,
    pub last_used_at: i64,
    pub last_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingRow {
    pub key: String,
    pub value: String,
}

/// # Errors
/// A storage failure, or stored additions that the domain rejects.
pub fn read(connection: &Connection) -> Result<AgentBackupRows, PersistenceError> {
    let (agents, environment_values_emptied) = read_agents(connection)?;
    Ok(AgentBackupRows {
        projects: read_projects(connection)?,
        agents,
        environment_values_emptied,
        temps: read_temps(connection)?,
        tasks: read_tasks(connection)?,
        task_sessions: read_task_sessions(connection)?,
        settings: read_settings(connection)?,
    })
}

/// The kinds of this module that the office holds: agents (a temp counts),
/// projects, and tasks.
///
/// # Errors
/// A storage failure.
pub fn kinds_present(connection: &Connection) -> Result<Vec<&'static str>, PersistenceError> {
    let tables = [
        (KIND_AGENTS, "agent_agents"),
        (KIND_PROJECTS, "agent_projects"),
        (KIND_TASKS, "agent_tasks"),
    ];
    let mut present = Vec::new();
    for (kind, table) in tables {
        let exists: bool = connection.query_row(
            &format!("SELECT EXISTS (SELECT 1 FROM {table})"),
            [],
            |row| row.get(0),
        )?;
        if exists {
            present.push(kind);
        }
    }
    Ok(present)
}

/// Writes the rows in import order. Agents get the stopped status and this
/// office's one machine; a task keeps its id; a task session cannot be
/// reopened and has no CLI session id; only carried settings are written, and
/// the two switches that let agents act and that no file carries go to off.
///
/// # Errors
/// A storage failure (including a missing machine row), or a name or
/// addition that the domain rejects. The caller rolls the transaction back.
pub fn write(transaction: &Transaction, rows: &AgentBackupRows) -> Result<(), PersistenceError> {
    for project in &rows.projects {
        write_project(transaction, project)?;
    }
    let machine_id = machine_id(transaction)?;
    for agent in &rows.agents {
        write_agent(transaction, agent, &machine_id)?;
    }
    for task in &rows.tasks {
        write_task(transaction, task)?;
    }
    for session in &rows.task_sessions {
        write_task_session(transaction, session)?;
    }
    for setting in &rows.settings {
        write_carried_setting(transaction, setting)?;
    }
    turn_off_structure_switch(transaction)
}

fn read_projects(connection: &Connection) -> Result<Vec<ProjectRow>, PersistenceError> {
    let mut statement =
        connection.prepare("SELECT id, name, folder FROM agent_projects ORDER BY rowid")?;
    let rows = statement
        .query_map([], |row| {
            Ok(ProjectRow {
                id: row.get(0)?,
                name: row.get(1)?,
                folder: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// The carried agents and the count of environment values left out of them.
fn read_agents(connection: &Connection) -> Result<(Vec<AgentRow>, u64), PersistenceError> {
    let mut statement = connection.prepare(
        "SELECT agent.id, agent.name, agent.command, agent.working_folder, agent.project_id, \
         agent.role, agent.parent_agent_id, agent.team_id, agent.created_at, \
         agent.worktree_repository, agent.worktree_folder, agent.worktree_branch, \
         additions.additions, agent.archived_at, agent.archived_by, agent.archive_set_id \
         FROM agent_agents AS agent \
         LEFT JOIN agent_office_additions AS additions ON additions.agent_id = agent.id \
         WHERE agent.temp_objective IS NULL OR agent.temp_creator IS NULL \
         ORDER BY agent.rowid",
    )?;
    let stored = statement
        .query_map([], |row| {
            Ok((
                AgentRow {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    command: row.get(2)?,
                    working_folder: row.get(3)?,
                    project_id: row.get(4)?,
                    role: row.get(5)?,
                    parent_agent_id: row.get(6)?,
                    team_id: row.get(7)?,
                    created_at: row.get(8)?,
                    flags: Vec::new(),
                    startup_prompt: None,
                    env_names: Vec::new(),
                    worktree_repository: row.get(9)?,
                    worktree_folder: row.get(10)?,
                    worktree_branch: row.get(11)?,
                    archive: archive_marks(row.get(13)?, row.get(14)?, row.get(15)?),
                },
                row.get::<_, Option<String>>(12)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut agents = Vec::with_capacity(stored.len());
    let mut environment_values_emptied = 0;
    for (agent, document) in stored {
        let (agent, emptied) = with_additions(agent, document.as_deref())?;
        environment_values_emptied += emptied;
        agents.push(agent);
    }
    Ok((agents, environment_values_emptied))
}

/// The marks of an archived agent; a NULL `archived_at` is an active agent.
fn archive_marks(
    archived_at: Option<i64>,
    archived_by: Option<String>,
    archive_set_id: Option<String>,
) -> Option<ArchiveMarks> {
    Some(ArchiveMarks {
        archived_at: archived_at?,
        archived_by: archived_by.unwrap_or_default(),
        archive_set_id: archive_set_id.unwrap_or_default(),
    })
}

/// Copies the flags, the startup prompt, and the environment names; the
/// environment values stay in the database, and their count is returned.
fn with_additions(
    mut agent: AgentRow,
    document: Option<&str>,
) -> Result<(AgentRow, u64), PersistenceError> {
    let Some(document) = document else {
        return Ok((agent, 0));
    };
    let additions = AdditionsDocument::parse(document)?;
    agent.flags = additions.flags().to_vec();
    agent.startup_prompt = additions.startup_prompt().map(str::to_owned);
    agent.env_names = additions
        .env()
        .iter()
        .map(|entry| entry.name().to_owned())
        .collect();
    let emptied = additions
        .env()
        .iter()
        .filter(|entry| entry.value().is_some())
        .count() as u64;
    Ok((agent, emptied))
}

fn read_temps(connection: &Connection) -> Result<Vec<TempName>, PersistenceError> {
    let mut statement = connection.prepare(
        "SELECT id, name FROM agent_agents \
         WHERE temp_objective IS NOT NULL AND temp_creator IS NOT NULL ORDER BY rowid",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok(TempName {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn read_tasks(connection: &Connection) -> Result<Vec<TaskRow>, PersistenceError> {
    let mut statement = connection
        .prepare("SELECT task_id, name, first_sent_at FROM agent_tasks ORDER BY rowid")?;
    let rows = statement
        .query_map([], |row| {
            Ok(TaskRow {
                task_id: row.get(0)?,
                name: row.get(1)?,
                first_sent_at: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn read_task_sessions(connection: &Connection) -> Result<Vec<TaskSessionRow>, PersistenceError> {
    let mut statement = connection.prepare(
        "SELECT id, agent_id, task_id, session_name, name_in_cli, started_at, last_used_at, \
         last_text FROM agent_task_sessions ORDER BY rowid",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok(TaskSessionRow {
                id: row.get(0)?,
                agent_id: row.get(1)?,
                task_id: row.get(2)?,
                session_name: row.get(3)?,
                name_in_cli: row.get(4)?,
                started_at: row.get(5)?,
                last_used_at: row.get(6)?,
                last_text: row.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn read_settings(connection: &Connection) -> Result<Vec<SettingRow>, PersistenceError> {
    let mut statement = connection.prepare("SELECT key, value FROM agent_settings ORDER BY key")?;
    let rows = statement
        .query_map([], |row| {
            Ok(SettingRow {
                key: row.get(0)?,
                value: row.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows
        .into_iter()
        .filter(|setting| CARRIED_SETTING_KEYS.contains(&setting.key.as_str()))
        .collect())
}

fn machine_id(transaction: &Transaction) -> Result<String, PersistenceError> {
    transaction
        .query_row(
            "SELECT id FROM agent_machines ORDER BY rowid LIMIT 1",
            [],
            |row| row.get(0),
        )
        .map_err(|error| match error {
            rusqlite::Error::QueryReturnedNoRows => PersistenceError::NotFound {
                what: "the office machine".to_owned(),
            },
            other => PersistenceError::Storage(other),
        })
}

fn write_project(transaction: &Transaction, project: &ProjectRow) -> Result<(), PersistenceError> {
    let name = DisplayName::parse("project name", &project.name)?;
    transaction.execute(
        "INSERT INTO agent_projects (id, name, name_key, folder) VALUES (?1, ?2, ?3, ?4)",
        params![
            project.id,
            name.as_str(),
            name.uniqueness_key(),
            project.folder
        ],
    )?;
    Ok(())
}

/// The file does not say whether the person kept a CEO awake, so each CEO
/// comes in with the switch off: nothing starts one before the person says so.
fn write_agent(
    transaction: &Transaction,
    agent: &AgentRow,
    machine_id: &str,
) -> Result<(), PersistenceError> {
    let name = DisplayName::parse("agent name", &agent.name)?;
    transaction.execute(
        "INSERT INTO agent_agents (id, name, name_key, command, working_folder, project_id, \
         machine_id, status, created_at, role, parent_agent_id, team_id, \
         archived_at, archived_by, archive_set_id, keep_awake) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            agent.id,
            name.as_str(),
            name.uniqueness_key(),
            agent.command,
            agent.working_folder,
            agent.project_id,
            machine_id,
            STOPPED_STATUS,
            agent.created_at,
            agent.role,
            agent.parent_agent_id,
            agent.team_id,
            agent.archive.as_ref().map(|marks| marks.archived_at),
            agent.archive.as_ref().map(|marks| &marks.archived_by),
            agent.archive.as_ref().map(|marks| &marks.archive_set_id),
            agent.role.as_deref() != Some(CEO_ROLE),
        ],
    )?;
    write_additions(transaction, agent)
}

/// Environment names are written with no value (`None`), never an empty
/// text, which the office reads as a value set on purpose.
fn write_additions(transaction: &Transaction, agent: &AgentRow) -> Result<(), PersistenceError> {
    let env = agent
        .env_names
        .iter()
        .map(|name| EnvEntry::parse(name, None))
        .collect::<Result<Vec<_>, _>>()?;
    let additions = OfficeAdditions::new(agent.flags.clone(), env, agent.startup_prompt.clone())?;
    transaction.execute(
        "INSERT INTO agent_office_additions (agent_id, additions, updated_at) \
         VALUES (?1, ?2, ?3)",
        params![
            agent.id,
            AdditionsDocument::text_of(&additions)?,
            agent.created_at
        ],
    )?;
    Ok(())
}

fn write_task(transaction: &Transaction, task: &TaskRow) -> Result<(), PersistenceError> {
    transaction.execute(
        "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES (?1, ?2, ?3)",
        params![task.task_id, task.name, task.first_sent_at],
    )?;
    Ok(())
}

fn write_task_session(
    transaction: &Transaction,
    session: &TaskSessionRow,
) -> Result<(), PersistenceError> {
    transaction.execute(
        "INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, name_in_cli, \
         cli_session_id, can_reopen, started_at, last_used_at, last_text) \
         VALUES (?1, ?2, ?3, ?4, ?5, NULL, 0, ?6, ?7, ?8)",
        params![
            session.id,
            session.agent_id,
            session.task_id,
            session.session_name,
            session.name_in_cli,
            session.started_at,
            session.last_used_at,
            session.last_text,
        ],
    )?;
    Ok(())
}

fn write_carried_setting(
    transaction: &Transaction,
    setting: &SettingRow,
) -> Result<(), PersistenceError> {
    if !CARRIED_SETTING_KEYS.contains(&setting.key.as_str()) {
        return Ok(());
    }
    write_setting(transaction, &setting.key, &setting.value)
}

/// The file does not say whether agents may change the office structure, so an
/// import turns that off: the default is on.
fn turn_off_structure_switch(transaction: &Transaction) -> Result<(), PersistenceError> {
    write_setting(
        transaction,
        SettingKey::AgentsChangeStructure.as_str(),
        SWITCH_OFF,
    )
}

fn write_setting(
    transaction: &Transaction,
    key: &str,
    value: &str,
) -> Result<(), PersistenceError> {
    transaction.execute(
        "INSERT INTO agent_settings (key, value) VALUES (?1, ?2) \
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

#[cfg(test)]
#[path = "backup_store.tests.rs"]
mod tests;
