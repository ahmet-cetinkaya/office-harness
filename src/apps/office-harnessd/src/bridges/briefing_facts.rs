// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use agent_application::common::ceo_guide_service::CeoGuideService;
use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{
    AgentStore, BriefingFactsSource, CeoGuideSource, FactsByAgent, ProjectStore, SettingsStore,
};
use agent_domain::entities::{Agent, Project};
use agent_domain::services::{
    BriefingFacts, BriefingKind, BriefingLead, BriefingMember, BriefingRole, BriefingTeam,
    BriefingTeamLead, CallHelperFacts, PinnedTitle, SystemPromptFacts, briefing_kind,
    command_program_stem, default_text_of,
};
use agent_domain::value_objects::AgentLanguage;
use hierarchy_application::common::interfaces::{HierarchyStore, TreeSnapshot};
use hierarchy_domain::{Role, Team, TreeRow};
use kernel::{AgentId, ProjectId};
use memory_application::common::interfaces::MemoryStore;
use memory_domain::{MemoryEntry, Place};

use crate::bootstrap::ServerLog;
use crate::bridges::call_folder::{CallFolder, HELPER_NAME};
use crate::bridges::memory_reach::place_of;
use crate::bridges::terminal_host::{AGENT_TOKEN_VARIABLE, CLI_VARIABLE, SERVER_FILE_VARIABLE};

/// What the briefing says for an agent with no project.
const NO_PROJECT: &str = "no project";

/// The CEO guide that applies (0073), as the default text of the CEO role
/// (0079 D6).
pub struct AppliedCeoGuide(pub CeoGuideService);

impl CeoGuideSource for AppliedCeoGuide {
    fn guide(&self) -> Result<Option<String>, PortError> {
        self.0
            .applied_text()
            .map(Some)
            .map_err(|error| PortError::Storage {
                message: format!("the CEO guide could not be read: {error}"),
                is_disk_failure: false,
            })
    }
}

/// Reads the CEO guide for a build. A guide that cannot be read gives none,
/// and the failure goes to the log once, again only after a read worked in
/// between, so a lasting failure does not fill the log at each pass.
struct GuideReader {
    source: Arc<dyn CeoGuideSource>,
    log: ServerLog,
    is_failure_logged: AtomicBool,
}

impl GuideReader {
    fn read(&self) -> Option<String> {
        match self.source.guide() {
            Ok(guide) => {
                self.is_failure_logged.store(false, Ordering::Relaxed);
                guide
            }
            Err(error) => {
                if !self.is_failure_logged.swap(true, Ordering::Relaxed) {
                    self.log.error(&format!(
                        "the briefing facts cannot read the CEO guide: {error}"
                    ));
                }
                None
            }
        }
    }
}

/// The facts of a briefing from the tree and the agent store, read anew at
/// each build so the briefing follows every change (0068 D10).
pub struct BriefingFactsBridge {
    tree: Arc<dyn HierarchyStore>,
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    settings: Arc<dyn SettingsStore>,
    memory: Arc<dyn MemoryStore>,
    guide: GuideReader,
    call_folder: Arc<CallFolder>,
}

/// The pinned entries, the newest pin first, and the projects that a CEO
/// reaches, read once for a pass.
struct PinnedNow {
    entries: Vec<MemoryEntry>,
    projects: Vec<ProjectId>,
}

impl BriefingFactsBridge {
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "the facts of a briefing come from many stores"
    )]
    pub fn new(
        tree: Arc<dyn HierarchyStore>,
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
        settings: Arc<dyn SettingsStore>,
        memory: Arc<dyn MemoryStore>,
        guide: Arc<dyn CeoGuideSource>,
        call_folder: Arc<CallFolder>,
        log: ServerLog,
    ) -> Self {
        Self {
            tree,
            agents,
            projects,
            settings,
            memory,
            guide: GuideReader {
                source: guide,
                log,
                is_failure_logged: AtomicBool::new(false),
            },
            call_folder,
        }
    }

    fn project_name(&self, agent: &Agent) -> Result<String, PortError> {
        let Some(project_id) = agent.project_id else {
            return Ok(NO_PROJECT.to_owned());
        };
        Ok(self.projects.find(project_id)?.map_or_else(
            || NO_PROJECT.to_owned(),
            |project| project.name.as_str().to_owned(),
        ))
    }

    fn all_agents(&self) -> Result<HashMap<AgentId, Agent>, PortError> {
        Ok(self
            .agents
            .list()?
            .into_iter()
            .map(|agent| (agent.id, agent))
            .collect())
    }

    fn language(&self) -> Result<Option<AgentLanguage>, PortError> {
        Ok(self.settings.load()?.language_in_use())
    }

    fn pinned_now(&self, projects: &[Project]) -> Result<PinnedNow, PortError> {
        let entries = self
            .memory
            .pinned_entries()
            .map_err(|error| PortError::Storage {
                message: error.to_string(),
                is_disk_failure: false,
            })?;
        Ok(PinnedNow {
            entries,
            projects: projects.iter().map(|project| project.id).collect(),
        })
    }

    fn snapshot(&self) -> Result<TreeSnapshot, PortError> {
        self.tree.snapshot().map_err(|error| PortError::Storage {
            message: error.to_string(),
            is_disk_failure: false,
        })
    }
}

impl BriefingFactsSource for BriefingFactsBridge {
    fn facts(&self, agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError> {
        self.facts_many(&[agent_id])?.remove(&agent_id).transpose()
    }

    /// One read of the agents, the tree, the projects, the settings, and the
    /// pinned entries for all of `agent_ids`, so the cost of a pass of the
    /// briefing watch does not grow with the number of agents that it builds for.
    fn facts_many(&self, agent_ids: &[AgentId]) -> Result<FactsByAgent, PortError> {
        if agent_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let agents = self.all_agents()?;
        let snapshot = self.snapshot()?;
        let guide = guide_for(
            &self.guide,
            agent_ids.iter().filter_map(|agent_id| agents.get(agent_id)),
            &snapshot,
        );
        let language = self.language()?;
        let projects = self.projects.list()?;
        let pinned = self.pinned_now(&projects)?;
        let has_call_folder = self.call_folder.is_ready();
        Ok(agent_ids
            .iter()
            .filter_map(|agent_id| agents.get(agent_id))
            .map(|agent| {
                let facts = self.project_name(agent).map(|project| {
                    let mut facts = facts_of(
                        agent,
                        &snapshot,
                        &agents,
                        project,
                        guide.as_deref(),
                        language,
                        pinned.titles_for(agent, &snapshot),
                    );
                    facts.teams = teams_below(facts.role, &snapshot.teams, &agents, &projects);
                    with_call_command(agent, facts, has_call_folder)
                });
                (agent.id, facts)
            })
            .collect())
    }
}

impl PinnedNow {
    /// The titles in the reach of `agent`, those of its team first; `None`
    /// when it reaches no project and no team (0100/FR-009).
    fn titles_for(&self, agent: &Agent, snapshot: &TreeSnapshot) -> Option<Vec<PinnedTitle>> {
        let place = place_of(
            agent.id,
            agent.temp.is_some(),
            agent.project_id,
            snapshot,
            || self.projects.clone(),
        );
        if place.reach().is_empty() {
            return None;
        }
        let own_team = match &place {
            Place::Agent { team, .. } => team.as_ref(),
            Place::Ceo { .. } => None,
        };
        let (of_team, of_others): (Vec<&MemoryEntry>, Vec<&MemoryEntry>) = self
            .entries
            .iter()
            .filter(|entry| place.reaches(&entry.scope))
            .partition(|entry| Some(&entry.scope) == own_team);
        let titles = of_team
            .into_iter()
            .chain(of_others)
            .map(|entry| PinnedTitle {
                entry_id: entry.id.to_string(),
                title: entry.content.title.clone(),
            });
        Some(titles.collect())
    }
}

/// The guide, read once for `targets`, and only when one of them is a CEO with
/// no custom system prompt: a custom text never reads the guide.
fn guide_for<'a>(
    reader: &GuideReader,
    mut targets: impl Iterator<Item = &'a Agent>,
    snapshot: &TreeSnapshot,
) -> Option<String> {
    let is_guide_wanted = targets.any(|agent| {
        let role = role_of(agent, tree_role(agent.id, &snapshot.rows));
        agent.system_prompt.is_none() && role == BriefingRole::Ceo
    });
    is_guide_wanted.then(|| reader.read()).flatten()
}

/// The facts of `agent` without the teams below it. An agent outside the tree
/// has no role, no team, the person as its lead, and no members. `ceo_guide` is
/// the default text of a CEO.
pub(crate) fn facts_of(
    agent: &Agent,
    snapshot: &TreeSnapshot,
    agents: &HashMap<AgentId, Agent>,
    project: String,
    ceo_guide: Option<&str>,
    language: Option<AgentLanguage>,
    memory: Option<Vec<PinnedTitle>>,
) -> BriefingFacts {
    let row = snapshot.rows.iter().find(|row| row.agent_id == agent.id);
    let role = role_of(agent, row.and_then(|row| row.role));
    let team = row.and_then(|row| row.team_id).and_then(|team_id| {
        snapshot
            .teams
            .iter()
            .find(|team| team.id() == team_id)
            .map(|team| team.name().display().to_owned())
    });
    let members = direct_members(agent.id, &snapshot.rows, agents);
    BriefingFacts {
        name: agent.name.as_str().to_owned(),
        role,
        team,
        project,
        system_prompt: SystemPromptFacts {
            default_text: default_text_of(role, ceo_guide).map(str::to_owned),
            custom_text: agent
                .system_prompt
                .as_ref()
                .map(|text| text.as_str().to_owned()),
        },
        persona: agent
            .persona
            .as_ref()
            .map(|persona| persona.as_str().to_owned()),
        lead: lead_of(row, &snapshot.rows, agents),
        teams: Vec::new(),
        may_direct: !members.is_empty(),
        members,
        helper: CallHelperFacts {
            command: command_by_variable(),
            agent_token: AGENT_TOKEN_VARIABLE.to_owned(),
            server_file: SERVER_FILE_VARIABLE.to_owned(),
        },
        language,
        memory,
    }
}

/// `claude` cannot check a variable before a command runs, so it would ask the
/// person at each call; its facts and its default text name the program that
/// its session finds in the call folder (0113/FR-001). The words of the person
/// stay as they are.
fn with_call_command(
    agent: &Agent,
    mut facts: BriefingFacts,
    has_call_folder: bool,
) -> BriefingFacts {
    let kind = command_program_stem(&agent.command)
        .as_deref()
        .and_then(briefing_kind);
    if has_call_folder && kind == Some(BriefingKind::Claude) {
        HELPER_NAME.clone_into(&mut facts.helper.command);
        if let Some(text) = &mut facts.system_prompt.default_text {
            *text = text.replace(&command_by_variable(), HELPER_NAME);
        }
    }
    facts
}

fn command_by_variable() -> String {
    format!("\"${CLI_VARIABLE}\"")
}

fn lead_of(
    row: Option<&TreeRow>,
    rows: &[TreeRow],
    agents: &HashMap<AgentId, Agent>,
) -> BriefingLead {
    let lead = row
        .and_then(|row| row.parent_agent_id)
        .and_then(|parent_id| agents.get(&parent_id));
    let Some(lead) = lead else {
        return BriefingLead::Person;
    };
    BriefingLead::Agent {
        id: lead.id,
        name: lead.name.as_str().to_owned(),
        role: role_of(lead, tree_role(lead.id, rows)),
    }
}

/// Every team of the office for its one CEO; no other role has a team below it
/// (0117/FR-001).
fn teams_below(
    role: BriefingRole,
    teams: &[Team],
    agents: &HashMap<AgentId, Agent>,
    projects: &[Project],
) -> Vec<BriefingTeam> {
    if role != BriefingRole::Ceo {
        return Vec::new();
    }
    teams
        .iter()
        .map(|team| BriefingTeam {
            name: team.name().display().to_owned(),
            project: projects
                .iter()
                .find(|project| Some(project.id) == team.project_id())
                .map(|project| project.name.as_str().to_owned()),
            lead: team
                .lead_agent_id()
                .and_then(|lead_id| agents.get(&lead_id))
                .map(|lead| BriefingTeamLead {
                    id: lead.id,
                    name: lead.name.as_str().to_owned(),
                }),
        })
        .collect()
}

/// The direct members in tree order, an archived one left out.
fn direct_members(
    agent_id: AgentId,
    rows: &[TreeRow],
    agents: &HashMap<AgentId, Agent>,
) -> Vec<BriefingMember> {
    rows.iter()
        .filter(|row| row.parent_agent_id == Some(agent_id))
        .filter_map(|row| agents.get(&row.agent_id).map(|member| (row, member)))
        .filter(|(_, member)| member.archive.is_none())
        .map(|(row, member)| BriefingMember {
            id: member.id,
            name: member.name.as_str().to_owned(),
            role: role_of(member, row.role),
            status: member.status,
        })
        .collect()
}

fn tree_role(agent_id: AgentId, rows: &[TreeRow]) -> Option<Role> {
    rows.iter()
        .find(|row| row.agent_id == agent_id)
        .and_then(|row| row.role)
}

/// A temp is a temp whatever its place in the tree (0068/FR-001).
fn role_of(agent: &Agent, role: Option<Role>) -> BriefingRole {
    if agent.temp.is_some() {
        return BriefingRole::Temp;
    }
    match role {
        Some(Role::Ceo) => BriefingRole::Ceo,
        Some(Role::Lead) => BriefingRole::TeamLead,
        Some(Role::Member) => BriefingRole::Member,
        None => BriefingRole::NoRole,
    }
}

#[cfg(test)]
#[path = "briefing_facts.tests.rs"]
mod tests;
