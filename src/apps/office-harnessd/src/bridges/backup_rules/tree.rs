// SPDX-License-Identifier: AGPL-3.0-or-later

//! The place of each agent in the company tree. The real `check_placement`
//! judges the active agents over the active rows of the file, as the office
//! leaves archived agents out of its tree. The archive rules of 0044 judge
//! the archived agents: an archived agent keeps its last place, which a
//! restore checks again, but no active agent sits under it and its team has
//! no other lead.

use std::collections::HashMap;

use backup_domain::{ARCHIVED_BY_PERSON, Agent, AgentRole, Link, OfficeDocument, Refusal};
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
/// The `Refusal` of the first agent whose place the tree rules refuse.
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
        .map(|(index, agent)| (index, agent, place_of(agent, &agent_ids, &team_ids)))
        .collect();
    let rows: Vec<TreeRow> = places
        .iter()
        .filter(|(_, agent, _)| agent.archive.is_none())
        .map(|(_, agent, place)| TreeRow {
            agent_id: agent_ids[agent.reference.as_str()],
            name: agent.name.clone(),
            role: place.role,
            parent_agent_id: place.parent,
            team_id: place.team,
        })
        .collect();
    for (index, agent, place) in &places {
        check_archive_rules(*index, agent, place, &places)?;
        if agent.archive.is_none() {
            check_team_of_member(*index, agent, place, document, &rows)?;
            check_agent(*index, place, &rows, agent_ids[agent.reference.as_str()])?;
        }
    }
    Ok(())
}

/// An archive by another actor than the person, an active agent under an
/// archived one, or a second lead of a team where either lead is archived.
/// The office makes none of them: only the person archives, an archive takes
/// every active agent below, and a restore never gives a team a second lead.
fn check_archive_rules(
    index: usize,
    agent: &Agent,
    place: &EffectivePlace,
    places: &[(usize, &Agent, EffectivePlace)],
) -> Result<(), Refusal> {
    let record = record_of(SECTION, index);
    if agent
        .archive
        .as_ref()
        .is_some_and(|archive| archive.archived_by != ARCHIVED_BY_PERSON)
    {
        return Err(Refusal::new(
            record,
            "archive.archived_by",
            "only the person archives an agent",
        ));
    }
    let parent_is_archived = place.parent.is_some()
        && agent.parent.reference().is_some_and(|reference| {
            places
                .iter()
                .any(|(_, other, _)| other.reference == reference && other.archive.is_some())
        });
    if agent.archive.is_none() && parent_is_archived {
        return Err(Refusal::new(
            record,
            "parent",
            "an active agent cannot sit under an archived agent",
        ));
    }
    let is_lead_of =
        |place: &EffectivePlace| place.role == Some(Role::Lead) && place.team.is_some();
    let has_earlier_lead = is_lead_of(place)
        && places[..index].iter().any(|(_, other, other_place)| {
            is_lead_of(other_place)
                && other_place.team == place.team
                && (agent.archive.is_some() || other.archive.is_some())
        });
    if has_earlier_lead {
        return Err(Refusal::new(record, "role", "the team has a second lead"));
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

/// A member of a team that the file gives a lead sits under a lead. The tree
/// rules take any team with no active lead as one without a lead (0098).
fn check_team_of_member(
    index: usize,
    agent: &Agent,
    place: &EffectivePlace,
    document: &OfficeDocument,
    rows: &[TreeRow],
) -> Result<(), Refusal> {
    let has_lead_in_file = document
        .teams
        .iter()
        .any(|team| agent.team.as_deref() == Some(team.reference.as_str()) && team.lead.is_some());
    let is_under_a_lead = rows
        .iter()
        .any(|row| Some(row.agent_id) == place.parent && row.role == Some(Role::Lead));
    if place.role == Some(Role::Member) && has_lead_in_file && !is_under_a_lead {
        return Err(refusal_of(
            &record_of(SECTION, index),
            &HierarchyError::LeadMissing,
        ));
    }
    Ok(())
}

/// A fixed text per rule: the tree error's own text names agents.
fn refusal_of(record: &str, error: &HierarchyError) -> Refusal {
    let (field, reason) = match error {
        HierarchyError::SecondCeo { .. } => ("role", "the office has a second CEO"),
        HierarchyError::SecondLead { .. } => ("role", "the team has a second lead"),
        HierarchyError::LeadsAnotherTeam => ("team", "the agent leads another team"),
        HierarchyError::ParentNotFound => ("parent", "the parent is not an agent of the file"),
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
