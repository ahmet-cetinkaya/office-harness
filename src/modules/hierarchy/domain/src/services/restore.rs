// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

use crate::entities::{Team, TeamId};
use crate::services::archive::{ArchiveSet, ArchivedRow, rows_of_set_of};
use crate::services::tree_rules::{TreeRow, descendants_in_tree_order, lead_in_team};
use crate::value_objects::Role;

/// Why a restored agent comes back without a role in the No team group
/// (0044 FR-006).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPlaceReason {
    /// The lead of the member is not active, or does not lead its team.
    LeadNotActive,
    /// The team of the last place does not exist any more.
    TeamGone,
    /// The team of the last place has another lead now.
    RoleTaken,
}

impl NoPlaceReason {
    /// The word of the wire answer.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LeadNotActive => "lead_not_active",
            Self::TeamGone => "team_gone",
            Self::RoleTaken => "role_taken",
        }
    }

    /// The text that the window and the record show.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::LeadNotActive => "its lead is not active",
            Self::TeamGone => "its team is gone",
            Self::RoleTaken => "its role is taken",
        }
    }
}

/// Where one restored agent goes: its last place, or no role and no team with
/// the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoredPlace {
    pub agent_id: AgentId,
    pub role: Option<Role>,
    pub parent_agent_id: Option<AgentId>,
    pub team_id: Option<TeamId>,
    pub reason: Option<NoPlaceReason>,
}

impl RestoredPlace {
    fn at(row: &TreeRow, parent_agent_id: Option<AgentId>) -> Self {
        Self {
            agent_id: row.agent_id,
            role: row.role,
            parent_agent_id,
            team_id: row.team_id,
            reason: None,
        }
    }

    fn without_place(agent_id: AgentId, reason: Option<NoPlaceReason>) -> Self {
        Self {
            agent_id,
            role: None,
            parent_agent_id: None,
            team_id: None,
            reason,
        }
    }
}

/// Why a restore changes nothing, whatever the set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreRefusal {
    /// The agent is a CEO and an active CEO exists.
    CeoExists,
}

/// What restoring `agent_id` covers (0044 FR-006): the agent and the agents
/// of its archive set that are still archived and below it by last place,
/// each right after its parent, and the archived team that the agent leads.
/// `None` when the agent is not archived.
#[must_use]
pub fn restore_set(
    archived: &[ArchivedRow],
    archived_teams: &[Team],
    agent_id: AgentId,
) -> Option<ArchiveSet> {
    let same_set = rows_of_set_of(archived, agent_id)?;
    let picked = same_set.iter().find(|row| row.agent_id == agent_id)?;
    let mut agent_ids = vec![agent_id];
    agent_ids.extend(
        descendants_in_tree_order(&same_set, agent_id)
            .iter()
            .map(|row| row.agent_id),
    );
    Some(ArchiveSet {
        agent_ids,
        temp_ids: Vec::new(),
        team_ids: led_archived_team(picked, archived_teams)
            .map(Team::id)
            .into_iter()
            .collect(),
    })
}

fn led_archived_team<'teams>(row: &TreeRow, teams: &'teams [Team]) -> Option<&'teams Team> {
    let team_id = row.team_id.filter(|_| row.role == Some(Role::Lead))?;
    teams
        .iter()
        .find(|team| team.id() == team_id && team.lead_agent_id() == Some(row.agent_id))
}

/// The place of each agent of `set`, in the order of the set, so that a lead
/// comes before its members. An agent comes back at its last place WHERE that
/// place is valid under 0002/FR-001 (0044 D8), and otherwise without a role
/// with the reason. The agents restored earlier in the set count as active
/// for the ones after them.
///
/// # Errors
/// `CeoExists` when a CEO of the set would join an active CEO.
pub fn restore_places(
    active: &[TreeRow],
    active_teams: &[Team],
    archived: &[ArchivedRow],
    archived_teams: &[Team],
    set: &ArchiveSet,
) -> Result<Vec<RestoredPlace>, RestoreRefusal> {
    let last_places = set
        .agent_ids
        .iter()
        .filter_map(|agent_id| {
            archived
                .iter()
                .find(|entry| entry.row.agent_id == *agent_id)
        })
        .map(|entry| &entry.row);
    let mut office = active.to_vec();
    let mut places = Vec::new();
    for row in last_places {
        let place = place_of(row, &office, active_teams, archived_teams)?;
        office.push(TreeRow {
            agent_id: place.agent_id,
            name: row.name.clone(),
            role: place.role,
            parent_agent_id: place.parent_agent_id,
            team_id: place.team_id,
        });
        places.push(place);
    }
    Ok(places)
}

fn place_of(
    row: &TreeRow,
    office: &[TreeRow],
    active_teams: &[Team],
    archived_teams: &[Team],
) -> Result<RestoredPlace, RestoreRefusal> {
    let active_ceo = office.iter().find(|other| other.role == Some(Role::Ceo));
    Ok(match row.role {
        None => RestoredPlace::without_place(row.agent_id, None),
        Some(Role::Ceo) if active_ceo.is_some() => return Err(RestoreRefusal::CeoExists),
        Some(Role::Ceo) => RestoredPlace::at(row, None),
        Some(Role::Lead) => lead_place(row, active_ceo, active_teams, archived_teams),
        Some(Role::Member) => member_place(row, office, active_teams, archived_teams),
    })
}

/// A lead goes back while its team is archived with it, under the active CEO
/// or none.
fn lead_place(
    row: &TreeRow,
    active_ceo: Option<&TreeRow>,
    active_teams: &[Team],
    archived_teams: &[Team],
) -> RestoredPlace {
    if led_archived_team(row, archived_teams).is_some() {
        return RestoredPlace::at(row, active_ceo.map(|ceo| ceo.agent_id));
    }
    let team_taken = row
        .team_id
        .is_some_and(|team_id| active_teams.iter().any(|team| team.id() == team_id));
    let reason = if team_taken {
        NoPlaceReason::RoleTaken
    } else {
        NoPlaceReason::TeamGone
    };
    RestoredPlace::without_place(row.agent_id, Some(reason))
}

/// A member goes back to its team under the lead that the team has now, or,
/// while an active team has none, under the CEO or no agent (0098). A team
/// that is gone is the reason before the lead, because the team delete leaves
/// the lead active without a place.
fn member_place(
    row: &TreeRow,
    office: &[TreeRow],
    active_teams: &[Team],
    archived_teams: &[Team],
) -> RestoredPlace {
    let team_in = |teams: &[Team]| {
        row.team_id
            .and_then(|team_id| teams.iter().find(|team| team.id() == team_id).cloned())
    };
    let active_team = team_in(active_teams);
    if row.team_id.is_some() && active_team.is_none() && team_in(archived_teams).is_none() {
        return RestoredPlace::without_place(row.agent_id, Some(NoPlaceReason::TeamGone));
    }
    if let Some(lead) = row
        .team_id
        .and_then(|team_id| lead_in_team(office, team_id))
    {
        return RestoredPlace::at(row, Some(lead));
    }
    if active_team.is_some_and(|team| team.lead_agent_id().is_none()) {
        let ceo = office.iter().find(|other| other.role == Some(Role::Ceo));
        return RestoredPlace::at(row, ceo.map(|ceo| ceo.agent_id));
    }
    let is_parent_a_lead = row.parent_agent_id.is_some_and(|parent| {
        office
            .iter()
            .any(|other| other.agent_id == parent && other.role == Some(Role::Lead))
    });
    let reason = if is_parent_a_lead {
        NoPlaceReason::TeamGone
    } else {
        NoPlaceReason::LeadNotActive
    };
    RestoredPlace::without_place(row.agent_id, Some(reason))
}

#[cfg(test)]
#[path = "restore.tests.rs"]
mod tests;
