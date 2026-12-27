// SPDX-License-Identifier: AGPL-3.0-or-later

//! The preview of an import (FR-003): what the file will create, as one plain
//! text that the desktop core reads back whole. Every text of the file goes
//! through `visible_text`, so no control or bidirectional character reaches
//! the person as itself (0016/FR-009).

use std::collections::HashMap;

use backup_domain::{
    Agent, Hold, HoldSetter, Link, OfficeDocument, Schedule, Settings, Target, Template,
    TemplateKind, is_absolute_here,
};
use kernel::visible_text;
use serde::{Deserialize, Serialize};

use crate::error::BackupError;
use crate::memory_summary::pinned_titles;

/// The two switches that let agents act on schedules and definitions. A
/// person who turned one off must see it first (SC-012).
const PERMISSION_SWITCHES: [&str; 2] = ["agents_manage_schedules", "agents_edit_definitions"];

const NOT_CARRIED_SUFFIX: &str = "(not in the file)";
const NO_LINK_TEXT: &str = "none";
const FOLDER_OF_ANOTHER_SYSTEM: &str = "is not an absolute path on this system. It comes in as \
                                        it is, and no agent can start in it until you edit it.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preview {
    pub counts: PreviewCounts,
    pub memory: PreviewMemory,
    pub projects: Vec<PreviewProject>,
    pub agents: Vec<PreviewAgent>,
    pub schedules: Vec<PreviewSchedule>,
    pub templates: Vec<PreviewTemplate>,
    pub settings: Vec<PreviewSetting>,
    /// What comes in otherwise than the file says, or cannot be used as it
    /// is, one plain sentence each.
    pub warnings: Vec<String>,
}

/// The kinds that the preview counts instead of listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewCounts {
    pub teams: u64,
    pub cards: u64,
    pub tasks: u64,
    pub task_sessions: u64,
    pub memory_entries: u64,
}

/// The memory entries that the briefing of an agent will name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewMemory {
    pub pinned_titles: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewProject {
    pub name: String,
    pub folder: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewAgent {
    pub name: String,
    pub command: String,
    pub working_folder: Option<String>,
    pub flags: Vec<String>,
    pub env_names: Vec<String>,
    pub startup_prompt: Option<String>,
    pub holds: Vec<PreviewHold>,
    pub worktree_branch: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewHold {
    pub set_by: String,
    pub reason: Option<String>,
    pub since: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewSchedule {
    pub name: String,
    pub text: String,
    pub target: PreviewTarget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviewTarget {
    /// The name that the office will show for the agent.
    Agent(String),
    NewTemp {
        parent: String,
        command: String,
        working_folder: Option<String>,
        own_worktree: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewTemplate {
    pub kind: String,
    pub name: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewSetting {
    pub key: String,
    pub value: String,
}

impl Preview {
    /// The preview of a checked document against the office's current
    /// settings.
    #[must_use]
    pub fn of(document: &OfficeDocument, current_settings: &Settings) -> Self {
        let agent_names: HashMap<&str, &str> = document
            .agents
            .iter()
            .map(|agent| (agent.reference.as_str(), agent.name.as_str()))
            .collect();
        Self {
            counts: PreviewCounts {
                teams: document.teams.len() as u64,
                cards: document.cards.len() as u64,
                tasks: document.tasks.len() as u64,
                task_sessions: document.task_sessions.len() as u64,
                memory_entries: document.memory_entries.len() as u64,
            },
            memory: PreviewMemory {
                pinned_titles: pinned_titles(document),
            },
            projects: document
                .projects
                .iter()
                .map(|project| PreviewProject {
                    name: visible_text(&project.name),
                    folder: visible_text(&project.folder),
                })
                .collect(),
            agents: document.agents.iter().map(preview_agent).collect(),
            schedules: document
                .schedules
                .iter()
                .map(|schedule| preview_schedule(schedule, &agent_names))
                .collect(),
            templates: document.templates.iter().map(preview_template).collect(),
            settings: differing_settings(&document.settings, current_settings),
            warnings: warnings(document),
        }
    }

    /// The whole preview as one text.
    ///
    /// # Errors
    /// `Storage` when the preview cannot be written as text.
    pub fn to_text(&self) -> Result<String, BackupError> {
        serde_json::to_string(self)
            .map_err(|_| BackupError::Storage("the preview could not be written".to_owned()))
    }
}

fn preview_agent(agent: &Agent) -> PreviewAgent {
    PreviewAgent {
        name: visible_text(&agent.name),
        command: visible_text(&agent.command),
        working_folder: agent.working_folder.as_deref().map(visible_text),
        flags: agent.flags.iter().map(|flag| visible_text(flag)).collect(),
        env_names: agent
            .env_names
            .iter()
            .map(|name| visible_text(name))
            .collect(),
        startup_prompt: agent.startup_prompt.as_deref().map(visible_text),
        holds: agent.holds.iter().map(preview_hold).collect(),
        worktree_branch: agent.worktree_branch.as_deref().map(visible_text),
    }
}

fn preview_hold(hold: &Hold) -> PreviewHold {
    PreviewHold {
        set_by: match hold.set_by {
            HoldSetter::Person => "person",
            HoldSetter::Office => "office",
        }
        .to_owned(),
        reason: hold.reason.as_deref().map(visible_text),
        since: hold.since,
    }
}

fn preview_schedule(schedule: &Schedule, agent_names: &HashMap<&str, &str>) -> PreviewSchedule {
    let target = match &schedule.target {
        Target::Agent(link) => PreviewTarget::Agent(link_text(link, agent_names)),
        Target::NewTemp(temp) => PreviewTarget::NewTemp {
            parent: link_text(&temp.parent, agent_names),
            command: visible_text(&temp.command),
            working_folder: temp.working_folder.as_deref().map(visible_text),
            own_worktree: temp.own_worktree,
        },
    };
    PreviewSchedule {
        name: visible_text(&schedule.name),
        text: visible_text(&schedule.text),
        target,
    }
}

/// The name of the agent a link names; a link that the file does not carry
/// shows the name the office kept for it.
fn link_text(link: &Link, agent_names: &HashMap<&str, &str>) -> String {
    match link {
        Link::None => NO_LINK_TEXT.to_owned(),
        Link::Ref(reference) => agent_names
            .get(reference.as_str())
            .map_or_else(|| NO_LINK_TEXT.to_owned(), |name| visible_text(name)),
        Link::NotCarried(name) => format!("{} {NOT_CARRIED_SUFFIX}", visible_text(name)),
    }
}

fn preview_template(template: &Template) -> PreviewTemplate {
    PreviewTemplate {
        kind: match template.kind {
            TemplateKind::Agent => "agent",
            TemplateKind::Team => "team",
        }
        .to_owned(),
        name: visible_text(&template.name),
        body: visible_text(&template.body.to_string()),
    }
}

/// A folder that is absolute only on another system comes in as it is, and
/// an agent cannot start in it until the person edits it.
fn warnings(document: &OfficeDocument) -> Vec<String> {
    let projects = document.projects.iter().filter_map(|project| {
        folder_warning(
            &format!("Project \"{}\"", visible_text(&project.name)),
            &project.folder,
        )
    });
    let agents = document.agents.iter().filter_map(|agent| {
        let record = format!("Agent \"{}\"", visible_text(&agent.name));
        agent
            .working_folder
            .as_deref()
            .and_then(|folder| folder_warning(&record, folder))
    });
    let schedules = document
        .schedules
        .iter()
        .filter_map(|schedule| match &schedule.target {
            Target::NewTemp(temp) => temp.working_folder.as_deref().and_then(|folder| {
                folder_warning(
                    &format!("Schedule \"{}\"", visible_text(&schedule.name)),
                    folder,
                )
            }),
            Target::Agent(_) => None,
        });
    projects.chain(agents).chain(schedules).collect()
}

fn folder_warning(record: &str, folder: &str) -> Option<String> {
    (!is_absolute_here(folder)).then(|| {
        format!(
            "{record}: the folder {} {FOLDER_OF_ANOTHER_SYSTEM}",
            visible_text(folder)
        )
    })
}

/// The settings that the file sets to a value other than the office's
/// current one, the permission switches first.
fn differing_settings(file: &Settings, current: &Settings) -> Vec<PreviewSetting> {
    let current_entries = current.entries();
    let mut differing: Vec<PreviewSetting> = file
        .entries()
        .into_iter()
        .zip(current_entries)
        .filter_map(|((key, file_value), (_, current_value))| {
            let value = file_value.filter(|value| Some(*value) != current_value)?;
            Some(PreviewSetting {
                key: key.to_owned(),
                value: visible_text(value),
            })
        })
        .collect();
    differing.sort_by_key(|setting| !PERMISSION_SWITCHES.contains(&setting.key.as_str()));
    differing
}

#[cfg(test)]
#[path = "preview.tests.rs"]
pub(crate) mod tests;
