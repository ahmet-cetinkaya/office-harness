// SPDX-License-Identifier: AGPL-3.0-or-later

//! Project, agent, task, task session, and settings rows to the records of
//! the export file, and back. Environment values never reach this layer: the
//! store gives names only.

use std::collections::HashMap;
use std::hash::BuildHasher;
use std::path::Path;

use agent_domain::value_objects::TaskSessionId;
use agent_infrastructure::persistence::backup_store::{
    AgentBackupRows, AgentRow, ArchiveMarks, ProjectRow, SettingRow, TaskRow, TaskSessionRow,
};
use backup_domain::{
    ARCHIVED_BY_PERSON, Agent, AgentRole, Archive, Hold, Link, Project, Settings, Task, TaskSession,
};
use kernel::ArchiveSetId;
use serde_json::{Map, Value};

use super::{ExportRefs, ImportIds};

const ROLE_CEO: &str = "ceo";
const ROLE_LEAD: &str = "lead";
const ROLE_MEMBER: &str = "member";
/// How the office stores the person as the actor of an archive.
const STORED_PERSON: &str = "user";

/// Gives every project and agent its ref (`p1`.., `a1`.., in rowid order) and
/// records the shown name of every temp, then returns the project records.
/// This runs first: teams, holds, cards, and schedules link by these refs.
pub fn export_projects(rows: &AgentBackupRows, refs: &mut ExportRefs) -> Vec<Project> {
    for (index, agent) in rows.agents.iter().enumerate() {
        refs.agents
            .insert(agent.id.clone(), format!("a{}", index + 1));
    }
    for temp in &rows.temps {
        refs.not_carried_agent_names
            .insert(temp.id.clone(), temp.name.clone());
    }
    rows.projects
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let reference = format!("p{}", index + 1);
            refs.projects.insert(row.id.clone(), reference.clone());
            Project {
                reference,
                name: row.name.clone(),
                folder: row.folder.clone(),
            }
        })
        .collect()
}

/// The agent records in rowid order. `refs.teams` must be filled (by the
/// hierarchy export): an agent whose team the file does not carry has no
/// team. `holds_by_agent` is keyed by agent ref.
#[must_use]
pub fn export_agents<S: BuildHasher>(
    rows: &AgentBackupRows,
    refs: &ExportRefs,
    holds_by_agent: &HashMap<String, Vec<Hold>, S>,
) -> Vec<Agent> {
    let set_labels = archive_set_labels(&rows.agents);
    rows.agents
        .iter()
        .filter_map(|row| {
            let reference = refs.agents.get(&row.id)?.clone();
            Some(Agent {
                holds: holds_by_agent.get(&reference).cloned().unwrap_or_default(),
                reference,
                name: row.name.clone(),
                command: row.command.clone(),
                working_folder: chosen_folder(row),
                project: row
                    .project_id
                    .as_ref()
                    .and_then(|project_id| refs.projects.get(project_id))
                    .cloned(),
                role: row.role.as_deref().and_then(record_role),
                parent: parent_link(row, &rows.agents, refs),
                team: row
                    .team_id
                    .as_ref()
                    .and_then(|team_id| refs.teams.get(team_id))
                    .cloned(),
                created_at: row.created_at,
                flags: row.flags.clone(),
                startup_prompt: row.startup_prompt.clone(),
                env_names: row.env_names.clone(),
                archive: row.archive.as_ref().map(|marks| Archive {
                    archived_at: marks.archived_at,
                    archived_by: file_actor(&marks.archived_by),
                    archive_set: set_labels[marks.archive_set_id.as_str()].clone(),
                }),
                worktree_branch: row.worktree_branch.clone(),
            })
        })
        .collect()
}

/// The parent of a record. An archived member whose parent was deleted keeps
/// its place with no parent: a restore finds the parent from its team (0098),
/// which a parent marked as left out would take away at the import.
fn parent_link(row: &AgentRow, agents: &[AgentRow], refs: &ExportRefs) -> Link {
    let parent_id = row.parent_agent_id.as_deref();
    let is_archived_member = row.archive.is_some() && row.role.as_deref() == Some(ROLE_MEMBER);
    let is_parent_deleted = !agents
        .iter()
        .any(|agent| Some(agent.id.as_str()) == parent_id);
    if is_archived_member && is_parent_deleted {
        return Link::None;
    }
    refs.agent_link(parent_id, None)
}

/// A label local to the file for each stored archive set (`s1`.., in the
/// order the agents first name them), so that no stored id leaves the office.
fn archive_set_labels(agents: &[AgentRow]) -> HashMap<&str, String> {
    let mut labels = HashMap::new();
    for marks in agents.iter().filter_map(|agent| agent.archive.as_ref()) {
        let next = format!("s{}", labels.len() + 1);
        labels.entry(marks.archive_set_id.as_str()).or_insert(next);
    }
    labels
}

/// The folder a new agent is created in. An agent with its own worktree works
/// inside a folder that the office owns, so the file keeps the same folder in
/// the repository instead, as a template made from the agent does.
fn chosen_folder(row: &AgentRow) -> Option<String> {
    let folder = row.working_folder.as_ref()?;
    let (Some(repository), Some(worktree_folder)) =
        (&row.worktree_repository, &row.worktree_folder)
    else {
        return Some(folder.clone());
    };
    match Path::new(folder).strip_prefix(worktree_folder) {
        // A join with an empty subfolder would add a trailing separator.
        Ok(subfolder) if subfolder.as_os_str().is_empty() => Some(repository.clone()),
        Ok(subfolder) => Some(
            Path::new(repository)
                .join(subfolder)
                .to_string_lossy()
                .into_owned(),
        ),
        Err(_) => Some(folder.clone()),
    }
}

fn record_role(stored: &str) -> Option<AgentRole> {
    match stored {
        ROLE_CEO => Some(AgentRole::Ceo),
        ROLE_LEAD => Some(AgentRole::Lead),
        ROLE_MEMBER => Some(AgentRole::Member),
        _ => None,
    }
}

fn stored_role(role: AgentRole) -> &'static str {
    match role {
        AgentRole::Ceo => ROLE_CEO,
        AgentRole::Lead => ROLE_LEAD,
        AgentRole::Member => ROLE_MEMBER,
    }
}

/// Tasks keep their ids. A session of a temp keeps its place in the file
/// with its agent link `not_carried`, named as the office shows the temp.
#[must_use]
pub fn export_tasks(rows: &AgentBackupRows, refs: &ExportRefs) -> (Vec<Task>, Vec<TaskSession>) {
    let tasks = rows
        .tasks
        .iter()
        .map(|row| Task {
            task_id: row.task_id.clone(),
            name: row.name.clone(),
            first_sent_at: row.first_sent_at,
        })
        .collect();
    let sessions = rows
        .task_sessions
        .iter()
        .map(|row| TaskSession {
            agent: refs.agent_link(Some(&row.agent_id), None),
            task_id: row.task_id.clone(),
            session_name: row.session_name.clone(),
            name_in_cli: row.name_in_cli,
            started_at: row.started_at,
            last_used_at: row.last_used_at,
            last_text: row.last_text.clone(),
        })
        .collect();
    (tasks, sessions)
}

/// # Errors
/// A stored key that the format does not carry (the store filters them, so
/// this means the two lists differ).
pub fn export_settings(rows: &AgentBackupRows) -> Result<Settings, serde_json::Error> {
    let fields: Map<String, Value> = rows
        .settings
        .iter()
        .map(|row| (row.key.clone(), Value::String(row.value.clone())))
        .collect();
    serde_json::from_value(Value::Object(fields))
}

/// The rows of an import with their new ids. Environment names come in with
/// no value. An agent whose parent the file does not carry has no role,
/// parent, or team (plan D8), and a task session whose agent the file does
/// not carry is left out (OD-5). Each archive set label becomes one new set.
/// `worktree_branch` is not read back: an import makes no worktree (A8).
///
/// # Errors
/// A settings record that cannot be turned into rows.
pub fn import_agents(
    projects: &[Project],
    agents: &[Agent],
    tasks: &[Task],
    task_sessions: &[TaskSession],
    settings: &Settings,
    ids: &ImportIds,
) -> Result<AgentBackupRows, serde_json::Error> {
    Ok(AgentBackupRows {
        projects: import_projects(projects, ids),
        agents: import_agent_rows(agents, ids),
        temps: Vec::new(),
        tasks: tasks.iter().map(import_task).collect(),
        task_sessions: import_task_sessions(task_sessions, ids),
        settings: import_settings(settings)?,
        environment_values_emptied: 0,
    })
}

fn import_projects(projects: &[Project], ids: &ImportIds) -> Vec<ProjectRow> {
    projects
        .iter()
        .filter_map(|project| {
            Some(ProjectRow {
                id: ids.projects.get(&project.reference)?.clone(),
                name: project.name.clone(),
                folder: project.folder.clone(),
            })
        })
        .collect()
}

fn import_agent_rows(agents: &[Agent], ids: &ImportIds) -> Vec<AgentRow> {
    let new_sets = new_archive_sets(agents);
    agents
        .iter()
        .filter_map(|agent| {
            let has_place = !matches!(agent.parent, Link::NotCarried(_));
            let parent_reference = agent.parent.reference();
            Some(AgentRow {
                id: ids.agents.get(&agent.reference)?.clone(),
                name: agent.name.clone(),
                command: agent.command.clone(),
                working_folder: agent.working_folder.clone(),
                project_id: agent
                    .project
                    .as_ref()
                    .and_then(|reference| ids.projects.get(reference))
                    .cloned(),
                role: agent
                    .role
                    .filter(|_| has_place)
                    .map(|role| stored_role(role).to_owned()),
                parent_agent_id: parent_reference
                    .and_then(|reference| ids.agents.get(reference))
                    .cloned(),
                team_id: agent
                    .team
                    .as_ref()
                    .filter(|_| has_place)
                    .and_then(|reference| ids.teams.get(reference))
                    .cloned(),
                created_at: agent.created_at,
                flags: agent.flags.clone(),
                startup_prompt: agent.startup_prompt.clone(),
                env_names: agent.env_names.clone(),
                worktree_repository: None,
                worktree_folder: None,
                worktree_branch: None,
                archive: agent.archive.as_ref().map(|archive| ArchiveMarks {
                    archived_at: archive.archived_at,
                    archived_by: STORED_PERSON.to_owned(),
                    archive_set_id: new_sets[archive.archive_set.as_str()].clone(),
                }),
            })
        })
        .collect()
}

/// The person under the name of the file; any other actor stays as stored,
/// and an import refuses it.
fn file_actor(stored: &str) -> String {
    if stored == STORED_PERSON {
        ARCHIVED_BY_PERSON.to_owned()
    } else {
        stored.to_owned()
    }
}

fn new_archive_sets(agents: &[Agent]) -> HashMap<&str, String> {
    let mut sets = HashMap::new();
    for archive in agents.iter().filter_map(|agent| agent.archive.as_ref()) {
        sets.entry(archive.archive_set.as_str())
            .or_insert_with(|| ArchiveSetId::generate().as_uuid_text());
    }
    sets
}

fn import_task(task: &Task) -> TaskRow {
    TaskRow {
        task_id: task.task_id.clone(),
        name: task.name.clone(),
        first_sent_at: task.first_sent_at,
    }
}

fn import_task_sessions(sessions: &[TaskSession], ids: &ImportIds) -> Vec<TaskSessionRow> {
    sessions
        .iter()
        .filter_map(|session| {
            let agent_id = ids.agents.get(session.agent.reference()?)?.clone();
            Some(TaskSessionRow {
                id: TaskSessionId::generate().to_string(),
                agent_id,
                task_id: session.task_id.clone(),
                session_name: session.session_name.clone(),
                name_in_cli: session.name_in_cli,
                started_at: session.started_at,
                last_used_at: session.last_used_at,
                last_text: session.last_text.clone(),
            })
        })
        .collect()
}

fn import_settings(settings: &Settings) -> Result<Vec<SettingRow>, serde_json::Error> {
    let Value::Object(fields) = serde_json::to_value(settings)? else {
        return Ok(Vec::new());
    };
    Ok(fields
        .into_iter()
        .filter_map(|(key, value)| match value {
            Value::String(value) => Some(SettingRow { key, value }),
            _ => None,
        })
        .collect())
}

#[cfg(test)]
#[path = "agents.tests.rs"]
mod tests;
