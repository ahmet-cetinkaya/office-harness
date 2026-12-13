// SPDX-License-Identifier: AGPL-3.0-or-later

//! The place of each active agent in the company tree, judged by the real
//! `check_placement` over the active rows of the file. Archived agents are
//! not in the tree (the office reads the tree without them), so a member
//! whose lead is archived is refused and an archived member is not judged.

use std::collections::HashMap;

use backup_domain::{Agent, AgentRole, Link, OfficeDocument, Refusal};
use hierarchy_domain::{HierarchyError, Placement, Role, TeamId, TreeRow, check_placement};
use kernel::AgentId;

use super::names::record_of;

const SECTION: &str = "agents";

/// The place an agent has once the file is imported: an agent whose parent
/// the file does not carry has no role, no parent, and no team (FR-007).
struct EffectivePlace {
    role: Option<Role>,
    parent: Option<AgentId>,
    team: Option<TeamId>,
}

/// # Errors
/// The `Refusal` of the first active agent whose place the tree rules refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let agent_ids: HashMap<&str, AgentId> = document
        .agents
        .iter()
        .map(|agent| (agent.reference.as_str(), AgentId::generate()))
        .collect();
    let team_ids: HashMap<&str, TeamId> = document
        .teams
        .iter()
        .map(|team| (team.reference.as_str(), TeamId::generate()))
        .collect();
    let places: Vec<(usize, &Agent, EffectivePlace)> = document
        .agents
        .iter()
        .enumerate()
        .filter(|(_, agent)| agent.archive.is_none())
        .map(|(index, agent)| (index, agent, place_of(agent, &agent_ids, &team_ids)))
        .collect();
    let rows: Vec<TreeRow> = places
        .iter()
        .map(|(_, agent, place)| TreeRow {
            agent_id: agent_ids[agent.reference.as_str()],
            name: agent.name.clone(),
            role: place.role,
            parent_agent_id: place.parent,
            team_id: place.team,
        })
        .collect();
    for (index, agent, place) in &places {
        check_agent(*index, place, &rows, agent_ids[agent.reference.as_str()])?;
    }
    Ok(())
}

fn place_of(
    agent: &Agent,
    agent_ids: &HashMap<&str, AgentId>,
    team_ids: &HashMap<&str, TeamId>,
) -> EffectivePlace {
    if matches!(agent.parent, Link::NotCarried(_)) {
        return EffectivePlace {
            role: None,
            parent: None,
            team: None,
        };
    }
    EffectivePlace {
        role: agent.role.map(role_of),
        parent: agent
            .parent
            .reference()
            .and_then(|reference| agent_ids.get(reference).copied()),
        team: agent
            .team
            .as_deref()
            .and_then(|reference| team_ids.get(reference).copied()),
    }
}

const fn role_of(role: AgentRole) -> Role {
    match role {
        AgentRole::Ceo => Role::Ceo,
        AgentRole::Lead => Role::Lead,
        AgentRole::Member => Role::Member,
    }
}

fn check_agent(
    index: usize,
    place: &EffectivePlace,
    rows: &[TreeRow],
    agent_id: AgentId,
) -> Result<(), Refusal> {
    let record = record_of(SECTION, index);
    let Some(role) = place.role else {
        if place.parent.is_some() || place.team.is_some() {
            return Err(Refusal::new(
                record,
                "role",
                "an agent with a parent or a team needs a role",
            ));
        }
        return Ok(());
    };
    if role == Role::Lead && place.team.is_none() {
        return Err(Refusal::new(record, "team", "a team lead needs a team"));
    }
    check_placement(
        rows,
        Placement {
            agent_id,
            role,
            parent_agent_id: place.parent,
            team_id: place.team,
        },
    )
    .map_err(|error| refusal_of(&record, &error))
}

/// A fixed text per rule: the tree error's own text names agents.
fn refusal_of(record: &str, error: &HierarchyError) -> Refusal {
    let (field, reason) = match error {
        HierarchyError::SecondCeo { .. } => ("role", "the office has a second CEO"),
        HierarchyError::SecondLead { .. } => ("role", "the team has a second lead"),
        HierarchyError::LeadsAnotherTeam => ("team", "the agent leads another team"),
        HierarchyError::ParentNotFound => {
            ("parent", "the parent is not an active agent of the file")
        }
        HierarchyError::LeadMissing => ("parent", "a member needs a team lead as its parent"),
        HierarchyError::RoleNotAllowed { .. } => {
            ("role", "the role cannot sit under the role of its parent")
        }
        HierarchyError::NotInHierarchy => ("team", "the team is not the team of the parent"),
        HierarchyError::Cycle => ("parent", "the parent chain makes a cycle"),
        _ => ("role", "the place breaks a rule of the company tree"),
    };
    Refusal::new(record, field, reason)
}
