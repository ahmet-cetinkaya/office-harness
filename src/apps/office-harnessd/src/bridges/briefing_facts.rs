// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::Arc;

use agent_application::common::ceo_guide_service::CeoGuideService;
use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{
    AgentStore, BriefingFactsSource, FactsByAgent, ProjectStore,
};
use agent_domain::entities::Agent;
use agent_domain::services::{
    BriefingFacts, BriefingLead, BriefingMember, BriefingRole, HelperVariables,
};
use hierarchy_application::common::interfaces::{HierarchyStore, TreeSnapshot};
use hierarchy_domain::{Role, TreeRow};
use kernel::AgentId;

use crate::bridges::terminal_host::{AGENT_TOKEN_VARIABLE, CLI_VARIABLE, SERVER_FILE_VARIABLE};

/// What the briefing says for an agent with no project.
const NO_PROJECT: &str = "no project";

/// The facts of a briefing from the tree and the agent store, read anew at
/// each build so the briefing follows every change (0068 D10).
pub struct BriefingFactsBridge {
    tree: Arc<dyn HierarchyStore>,
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    guide: CeoGuideService,
}

impl BriefingFactsBridge {
    #[must_use]
    pub fn new(
        tree: Arc<dyn HierarchyStore>,
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
        guide: CeoGuideService,
    ) -> Self {
        Self {
            tree,
            agents,
            projects,
            guide,
        }
    }

    /// The guide in force, for a CEO and for no other role (0073/FR-002).
    fn guide_for(&self, role: BriefingRole) -> Result<Option<String>, PortError> {
        if role != BriefingRole::Ceo {
            return Ok(None);
        }
        self.guide
            .applied_text()
            .map(Some)
            .map_err(|error| guide_failure(&error.to_string()))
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

    fn snapshot(&self) -> Result<TreeSnapshot, PortError> {
        self.tree.snapshot().map_err(|error| PortError::Storage {
            message: error.to_string(),
            is_disk_failure: false,
        })
    }
}

impl BriefingFactsSource for BriefingFactsBridge {
    fn facts(&self, agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError> {
        let agents = self.all_agents()?;
        let Some(agent) = agents.get(&agent_id) else {
            return Ok(None);
        };
        let snapshot = self.snapshot()?;
        let project = self.project_name(agent)?;
        let mut facts = facts_of(agent, &snapshot, &agents, project);
        facts.ceo_guide = self.guide_for(facts.role)?;
        Ok(Some(facts))
    }

    /// One read of the agents and one of the tree for all of `agent_ids`, so
    /// the cost of a pass of the briefing watch does not grow with the
    /// number of agents that it builds for.
    fn facts_many(&self, agent_ids: &[AgentId]) -> Result<FactsByAgent, PortError> {
        if agent_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let agents = self.all_agents()?;
        let snapshot = self.snapshot()?;
        // One read of the guide for all CEOs, made when the first CEO shows.
        let guide = OnceCell::new();
        Ok(agent_ids
            .iter()
            .filter_map(|agent_id| agents.get(agent_id))
            .map(|agent| {
                let facts = self.project_name(agent).and_then(|project| {
                    let mut facts = facts_of(agent, &snapshot, &agents, project);
                    if facts.role == BriefingRole::Ceo {
                        facts.ceo_guide = guide
                            .get_or_init(|| {
                                self.guide_for(BriefingRole::Ceo)
                                    .map_err(|error| error.to_string())
                            })
                            .clone()
                            .map_err(|text| guide_failure(&text))?;
                    }
                    Ok(facts)
                });
                (agent.id, facts)
            })
            .collect())
    }
}

fn guide_failure(text: &str) -> PortError {
    PortError::Storage {
        message: format!("the CEO guide could not be read: {text}"),
        is_disk_failure: false,
    }
}

/// The facts of `agent`. An agent outside the tree has no role, no team, the
/// person as its lead, and no members.
pub(crate) fn facts_of(
    agent: &Agent,
    snapshot: &TreeSnapshot,
    agents: &HashMap<AgentId, Agent>,
    project: String,
) -> BriefingFacts {
    let row = snapshot.rows.iter().find(|row| row.agent_id == agent.id);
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
        role: role_of(agent, row.and_then(|row| row.role)),
        team,
        project,
        persona: agent
            .persona
            .as_ref()
            .map(|persona| persona.as_str().to_owned()),
        ceo_guide: None,
        lead: lead_of(row, &snapshot.rows, agents),
        may_direct: !members.is_empty(),
        members,
        helper: HelperVariables {
            cli: CLI_VARIABLE.to_owned(),
            agent_token: AGENT_TOKEN_VARIABLE.to_owned(),
            server_file: SERVER_FILE_VARIABLE.to_owned(),
        },
    }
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
