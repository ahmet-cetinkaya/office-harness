// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use kernel::{AgentId, ProjectId, Timestamp};

use crate::entities::{Team, TeamId};
use crate::errors::HierarchyError;
use crate::services::hold::{Hold, HoldScope, HoldSetter};
use crate::services::tree_rules::{Placement, TreeRow, check_placement, resolved_parent};
use crate::value_objects::Role;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceChange {
    AgentMove {
        agent: AgentId,
        to_team: Option<TeamId>,
    },
    TeamMove {
        team: TeamId,
        to_project: Option<ProjectId>,
    },
    LeadChange {
        team: TeamId,
        new_lead: AgentId,
        old_lead_stays: bool,
    },
    TeamDelete {
        team: TeamId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptHold {
    pub agent_id: AgentId,
    pub set_by: HoldSetter,
    pub reason: Option<String>,
    pub since: Timestamp,
}

impl KeptHold {
    /// The own hold that the agent keeps, as the stores write it.
    #[must_use]
    pub fn as_hold(&self) -> Hold {
        Hold {
            scope: HoldScope::Agent(self.agent_id),
            set_by: self.set_by,
            since: self.since,
            reason: self.reason.clone(),
        }
    }
}

/// Candidates for becoming a team's lead: members of the team + non-temp agents
/// with role None and no team, excluding the current lead, excluding temps.
#[must_use]
pub fn lead_candidates<S: BuildHasher>(
    rows: &[TreeRow],
    team: TeamId,
    temps: &HashSet<AgentId, S>,
) -> Vec<AgentId> {
    let current_lead = rows
        .iter()
        .find(|row| row.team_id == Some(team) && row.role == Some(Role::Lead))
        .map(|r| r.agent_id);

    rows.iter()
        .filter(|row| {
            if Some(row.agent_id) == current_lead || temps.contains(&row.agent_id) {
                return false;
            }
            let is_member = row.team_id == Some(team) && row.role == Some(Role::Member);
            let is_non_temp_unassigned =
                row.role.is_none() && row.team_id.is_none() && row.parent_agent_id.is_none();
            is_member || is_non_temp_unassigned
        })
        .map(|row| row.agent_id)
        .collect()
}

/// Added to the reason of a hold that an agent keeps as its own after a change
/// of place took it out from under the hold that covered it (0040/A-15).
const KEPT_ON_CHANGE_OF_PLACE: &str = "kept on a change of place";

/// Added to the reason of a hold that an archived agent keeps as its own after
/// the archive took it out from under the hold that covered it (0044 D6).
pub(crate) const KEPT_ON_ARCHIVE: &str = "kept on an archive";

/// The holds that a change of place must add so that no agent loses a hold:
/// each agent that a hold covered before (its own or an ancestor's, not the
/// office hold) and that no held ancestor covers after keeps a hold of its
/// own, with the setter and the reason of the nearest hold that covered it.
/// Agents are visited top-down, so a temp under an agent that keeps a hold is
/// covered by that kept hold and gets none.
#[must_use]
pub fn kept_holds(
    before_rows: &[TreeRow],
    after_rows: &[TreeRow],
    holds: &[Hold],
    now: Timestamp,
) -> Vec<KeptHold> {
    kept_holds_with_suffix(before_rows, after_rows, holds, now, KEPT_ON_CHANGE_OF_PLACE)
}

/// `kept_holds` with the words that the reason of each kept hold gets added.
pub(crate) fn kept_holds_with_suffix(
    before_rows: &[TreeRow],
    after_rows: &[TreeRow],
    holds: &[Hold],
    now: Timestamp,
    suffix: &str,
) -> Vec<KeptHold> {
    let agent_holds = agent_holds_by_agent(holds);
    let parents_before = parents_of(before_rows);
    let parents_after = parents_of(after_rows);
    let mut holders_after: HashSet<AgentId> = agent_holds.keys().copied().collect();
    let mut kept = Vec::new();
    for agent_id in top_down(after_rows, &parents_after) {
        if agent_holds.contains_key(&agent_id) {
            continue;
        }
        let Some(holder) = nearest_holder(&parents_before, agent_id, |id| {
            agent_holds.contains_key(&id)
        }) else {
            continue;
        };
        if nearest_holder(&parents_after, agent_id, |id| holders_after.contains(&id)).is_some() {
            continue;
        }
        let covering_hold = agent_holds[&holder];
        kept.push(KeptHold {
            agent_id,
            set_by: covering_hold.set_by,
            reason: Some(kept_reason(covering_hold.reason.as_deref(), suffix)),
            since: now,
        });
        holders_after.insert(agent_id);
    }
    kept
}

/// The agents that a change of place puts under a held ancestor, each with
/// the nearest holder, so the result of the change can name the hold.
#[must_use]
pub fn covered_by(
    before_rows: &[TreeRow],
    after_rows: &[TreeRow],
    holds: &[Hold],
) -> Vec<(AgentId, AgentId)> {
    let agent_holds = agent_holds_by_agent(holds);
    let is_held = |id: AgentId| agent_holds.contains_key(&id);
    let parents_before = parents_of(before_rows);
    let parents_after = parents_of(after_rows);
    after_rows
        .iter()
        .filter(|row| nearest_holder(&parents_before, row.agent_id, is_held).is_none())
        .filter_map(|row| {
            nearest_holder(&parents_after, row.agent_id, is_held)
                .map(|holder| (row.agent_id, holder))
        })
        .collect()
}

fn kept_reason(covering_reason: Option<&str>, suffix: &str) -> String {
    match covering_reason {
        Some(reason) if !reason.is_empty() => format!("{reason}; {suffix}"),
        _ => suffix.to_owned(),
    }
}

fn agent_holds_by_agent(holds: &[Hold]) -> HashMap<AgentId, &Hold> {
    holds
        .iter()
        .filter_map(|hold| match hold.scope {
            HoldScope::Agent(agent_id) => Some((agent_id, hold)),
            HoldScope::Office => None,
        })
        .collect()
}

fn parents_of(rows: &[TreeRow]) -> HashMap<AgentId, Option<AgentId>> {
    rows.iter()
        .map(|row| (row.agent_id, row.parent_agent_id))
        .collect()
}

/// The agent itself or its nearest ancestor that `is_held` names. The walk
/// stops after as many steps as there are agents, so a broken stored cycle
/// cannot loop.
fn nearest_holder(
    parents: &HashMap<AgentId, Option<AgentId>>,
    agent_id: AgentId,
    is_held: impl Fn(AgentId) -> bool,
) -> Option<AgentId> {
    let mut current = agent_id;
    for _ in 0..=parents.len() {
        if is_held(current) {
            return Some(current);
        }
        current = (*parents.get(&current)?)?;
    }
    None
}

/// The agents in an order where each parent comes before its children; the
/// rows' own order breaks ties.
fn top_down(rows: &[TreeRow], parents: &HashMap<AgentId, Option<AgentId>>) -> Vec<AgentId> {
    let mut ordered: Vec<(usize, AgentId)> = rows
        .iter()
        .map(|row| (depth_of(parents, row.agent_id), row.agent_id))
        .collect();
    ordered.sort_by_key(|(depth, _)| *depth);
    ordered.into_iter().map(|(_, agent_id)| agent_id).collect()
}

fn depth_of(parents: &HashMap<AgentId, Option<AgentId>>, agent_id: AgentId) -> usize {
    let mut depth = 0;
    let mut current = agent_id;
    while depth < parents.len() {
        let Some(Some(parent)) = parents.get(&current) else {
            break;
        };
        current = *parent;
        depth += 1;
    }
    depth
}

/// Applies a place change and returns the new tree rows and teams. No row is
/// ever dropped: an agent that loses its place keeps its row, unplaced.
///
/// # Errors
/// The placement errors of `check_placement`, plus `AgentNotFound`,
/// `TeamNotFound`, `LeadMissing`, `NotMovable`, `NoSuchLeadCandidate`,
/// `CurrentPlace`, and `SameProject`.
pub fn apply_place_change<S: BuildHasher>(
    rows: &[TreeRow],
    teams: &[Team],
    change: &PlaceChange,
    temps: &HashSet<AgentId, S>,
) -> Result<(Vec<TreeRow>, Vec<Team>), HierarchyError> {
    let (mut new_rows, new_teams) = match change {
        PlaceChange::AgentMove { agent, to_team } => {
            let new_rows = move_agent(rows, teams, *agent, *to_team, temps)?;
            (new_rows, teams.to_vec())
        }
        PlaceChange::TeamMove { team, to_project } => {
            let new_teams = move_team(teams, *team, *to_project)?;
            (rows.to_vec(), new_teams)
        }
        PlaceChange::LeadChange {
            team,
            new_lead,
            old_lead_stays,
        } => change_lead(rows, teams, *team, *new_lead, *old_lead_stays, temps)?,
        PlaceChange::TeamDelete { team } => delete_team(rows, teams, *team, temps)?,
    };
    temps_follow_parents(&mut new_rows, temps);
    Ok((new_rows, new_teams))
}

/// A temp keeps its parent through every change of place and is stored in its
/// parent's team (0040/A-13), so each temp takes its parent's team after the
/// change. A temp of a temp follows on the next pass. A chain of parents is
/// at most as long as the rows, so the passes stop after that many, also for
/// a hand-made cycle of temps, which never settles (as `nearest_holder`).
fn temps_follow_parents<S: BuildHasher>(rows: &mut [TreeRow], temps: &HashSet<AgentId, S>) {
    for _ in 0..=rows.len() {
        let mut is_changed = false;
        for index in 0..rows.len() {
            if !temps.contains(&rows[index].agent_id) {
                continue;
            }
            let parent_team = rows[index]
                .parent_agent_id
                .and_then(|parent| rows.iter().find(|row| row.agent_id == parent))
                .map(|parent| parent.team_id);
            if let Some(team_id) = parent_team
                && rows[index].team_id != team_id
            {
                rows[index].team_id = team_id;
                is_changed = true;
            }
        }
        if !is_changed {
            return;
        }
    }
}

/// Every agent keeps its row: a change of place only rewrites role, parent,
/// and team, and never touches a temp, whose parent link carries it along.
fn move_agent<S: BuildHasher>(
    rows: &[TreeRow],
    teams: &[Team],
    agent_id: AgentId,
    to_team: Option<TeamId>,
    temps: &HashSet<AgentId, S>,
) -> Result<Vec<TreeRow>, HierarchyError> {
    let row = row_of(rows, agent_id)?;
    if let Some(reason) = fixed_place_reason(row, temps) {
        return Err(HierarchyError::NotMovable {
            name: row.name.clone(),
            reason,
        });
    }
    if row.team_id == to_team {
        return Err(HierarchyError::CurrentPlace);
    }
    let mut new_rows = rows.to_vec();
    let Some(team_id) = to_team else {
        unplace(&mut new_rows, agent_id);
        return Ok(new_rows);
    };
    team_of(teams, team_id)?;
    let lead_id = lead_of(rows, team_id)?;
    let placement = Placement {
        agent_id,
        role: Role::Member,
        parent_agent_id: Some(lead_id),
        team_id: Some(team_id),
    };
    check_placement(&rows_without(rows, &[agent_id]), placement)?;
    place(&mut new_rows, placement);
    Ok(new_rows)
}

fn move_team(
    teams: &[Team],
    team_id: TeamId,
    to_project: Option<ProjectId>,
) -> Result<Vec<Team>, HierarchyError> {
    let team = team_of(teams, team_id)?;
    if team.project_id() == to_project {
        return Err(HierarchyError::SameProject);
    }
    Ok(with_team(teams, team_id, |team| {
        Team::stored(
            team.id(),
            team.name().clone(),
            to_project,
            team.lead_agent_id(),
            team.created_at(),
        )
    }))
}

fn change_lead<S: BuildHasher>(
    rows: &[TreeRow],
    teams: &[Team],
    team_id: TeamId,
    new_lead: AgentId,
    old_lead_stays: bool,
    temps: &HashSet<AgentId, S>,
) -> Result<(Vec<TreeRow>, Vec<Team>), HierarchyError> {
    if !lead_candidates(rows, team_id, temps).contains(&new_lead) {
        let name =
            row_of(rows, new_lead).map_or_else(|_| new_lead.to_string(), |row| row.name.clone());
        return Err(HierarchyError::NoSuchLeadCandidate { name });
    }
    let old_lead = lead_of(rows, team_id)?;
    let ceo = rows
        .iter()
        .find(|row| row.role == Some(Role::Ceo))
        .map(|row| row.agent_id);
    let lead_placement = Placement {
        agent_id: new_lead,
        role: Role::Lead,
        parent_agent_id: ceo,
        team_id: Some(team_id),
    };
    let rows_without_leads = rows_without(rows, &[new_lead, old_lead]);
    check_placement(&rows_without_leads, lead_placement)?;
    let mut new_rows = rows.to_vec();
    place(
        &mut new_rows,
        Placement {
            parent_agent_id: resolved_parent(&rows_without_leads, lead_placement),
            ..lead_placement
        },
    );
    let members = new_rows
        .iter()
        .filter(|row| {
            row.team_id == Some(team_id)
                && row.role == Some(Role::Member)
                && !temps.contains(&row.agent_id)
        })
        .map(|row| row.agent_id)
        .collect::<Vec<_>>();
    for member in members {
        place(&mut new_rows, member_under(member, new_lead, team_id));
    }
    if old_lead_stays {
        place(&mut new_rows, member_under(old_lead, new_lead, team_id));
    } else {
        unplace(&mut new_rows, old_lead);
    }
    let new_teams = with_team(teams, team_id, |team| {
        Team::stored(
            team.id(),
            team.name().clone(),
            team.project_id(),
            new_lead,
            team.created_at(),
        )
    });
    Ok((new_rows, new_teams))
}

/// The lead and the members lose their place; each temp keeps its parent
/// (0040/A-13).
fn delete_team<S: BuildHasher>(
    rows: &[TreeRow],
    teams: &[Team],
    team_id: TeamId,
    temps: &HashSet<AgentId, S>,
) -> Result<(Vec<TreeRow>, Vec<Team>), HierarchyError> {
    team_of(teams, team_id)?;
    let mut new_rows = rows.to_vec();
    let placed_in_team = rows
        .iter()
        .filter(|row| row.team_id == Some(team_id) && !temps.contains(&row.agent_id))
        .map(|row| row.agent_id)
        .collect::<Vec<_>>();
    for agent_id in placed_in_team {
        unplace(&mut new_rows, agent_id);
    }
    let new_teams = teams
        .iter()
        .filter(|team| team.id() != team_id)
        .cloned()
        .collect();
    Ok((new_rows, new_teams))
}

/// Why an agent keeps its place on `agent.move`, or `None` when it may move.
fn fixed_place_reason<S: BuildHasher>(
    row: &TreeRow,
    temps: &HashSet<AgentId, S>,
) -> Option<&'static str> {
    if temps.contains(&row.agent_id) {
        return Some("a temp moves with its parent");
    }
    match row.role {
        Some(Role::Ceo) => Some("the CEO has no team"),
        Some(Role::Lead) => Some("a lead leaves its team only through a lead change"),
        Some(Role::Member) | None => None,
    }
}

fn row_of(rows: &[TreeRow], agent_id: AgentId) -> Result<&TreeRow, HierarchyError> {
    rows.iter()
        .find(|row| row.agent_id == agent_id)
        .ok_or_else(|| HierarchyError::AgentNotFound {
            name: agent_id.to_string(),
        })
}

fn team_of(teams: &[Team], team_id: TeamId) -> Result<&Team, HierarchyError> {
    teams
        .iter()
        .find(|team| team.id() == team_id)
        .ok_or(HierarchyError::TeamNotFound)
}

fn lead_of(rows: &[TreeRow], team_id: TeamId) -> Result<AgentId, HierarchyError> {
    rows.iter()
        .find(|row| row.team_id == Some(team_id) && row.role == Some(Role::Lead))
        .map(|row| row.agent_id)
        .ok_or(HierarchyError::LeadMissing)
}

fn rows_without(rows: &[TreeRow], left_out: &[AgentId]) -> Vec<TreeRow> {
    rows.iter()
        .filter(|row| !left_out.contains(&row.agent_id))
        .cloned()
        .collect()
}

const fn member_under(agent_id: AgentId, lead: AgentId, team_id: TeamId) -> Placement {
    Placement {
        agent_id,
        role: Role::Member,
        parent_agent_id: Some(lead),
        team_id: Some(team_id),
    }
}

fn place(rows: &mut [TreeRow], placement: Placement) {
    if let Some(row) = rows
        .iter_mut()
        .find(|row| row.agent_id == placement.agent_id)
    {
        row.role = Some(placement.role);
        row.parent_agent_id = placement.parent_agent_id;
        row.team_id = placement.team_id;
    }
}

fn unplace(rows: &mut [TreeRow], agent_id: AgentId) {
    if let Some(row) = rows.iter_mut().find(|row| row.agent_id == agent_id) {
        row.role = None;
        row.parent_agent_id = None;
        row.team_id = None;
    }
}

fn with_team(teams: &[Team], team_id: TeamId, rebuilt: impl Fn(&Team) -> Team) -> Vec<Team> {
    teams
        .iter()
        .map(|team| {
            if team.id() == team_id {
                rebuilt(team)
            } else {
                team.clone()
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "place_change.tests.rs"]
mod tests;
