// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_domain::entities::TeamId;
use hierarchy_domain::{
    HierarchyError, KeptHold, PlaceChange, Role, Team, TreeRow, apply_place_change, covered_by,
    kept_holds,
};
use kernel::{AgentId, ProjectId};

use crate::commands::hold::HoldService;
use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::{HierarchyStore, PlaceChangeStore, PlaceChangeWrite, TreeSnapshot};
use crate::common::ports::{PlaceChangeJournal, PlaceChangePorts};

/// One change of place as the window asks for it. Each `expected_*` value is
/// what the window showed; a stored value that differs refuses the change
/// as stale (0040 D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceChangeRequest {
    AgentMove {
        agent_id: AgentId,
        team_id: Option<TeamId>,
        expected_team_id: Option<TeamId>,
        expected_role: Option<Role>,
    },
    TeamMove {
        team_id: TeamId,
        project_id: Option<ProjectId>,
        expected_project_id: Option<ProjectId>,
    },
    LeadChange {
        team_id: TeamId,
        new_lead_id: AgentId,
        old_lead_stays: bool,
        /// `None` for a team that showed no lead (0098).
        expected_lead_id: Option<AgentId>,
    },
    /// The client asked the counted question first; `confirm` must be true.
    /// `expected_agent_ids`, when given, is the set of agents the delete
    /// takes out of the team; a different current set is stale (0074 D19).
    TeamDelete {
        team_id: TeamId,
        confirm: bool,
        expected_agent_ids: Option<Vec<AgentId>>,
    },
}

/// One agent whose role, parent, or team the change rewrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceMove {
    pub before: TreeRow,
    pub after: TreeRow,
}

impl PlaceMove {
    /// True when the agent got a new role or a new parent, which its action
    /// record names; a team that changed alone does not count.
    #[must_use]
    pub fn changes_role_or_parent(&self) -> bool {
        self.before.role != self.after.role
            || self.before.parent_agent_id != self.after.parent_agent_id
    }
}

/// What a change of place did, for its answer and its records.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlaceChangeOutcome {
    pub changed: Vec<PlaceMove>,
    pub kept_holds: Vec<KeptHold>,
    /// Each agent that the change put under a held ancestor, with the
    /// nearest held ancestor.
    pub covered_by: Vec<(AgentId, AgentId)>,
}

/// The one use case behind `agent.move`, `team.move`, `team.change_lead`,
/// and `team.delete` (0040 D4): it checks the change against the stored
/// tree, builds the new places with the domain rules, and writes them with
/// the kept holds in one transaction under the tree exclusion.
pub struct PlaceChangeService {
    store: Arc<dyn HierarchyStore>,
    writer: Arc<dyn PlaceChangeStore>,
    holds: Arc<HoldService>,
    ports: PlaceChangePorts,
}

impl PlaceChangeService {
    #[must_use]
    pub fn new(
        store: Arc<dyn HierarchyStore>,
        writer: Arc<dyn PlaceChangeStore>,
        holds: Arc<HoldService>,
        ports: PlaceChangePorts,
    ) -> Self {
        Self {
            store,
            writer,
            holds,
            ports,
        }
    }

    /// # Errors
    /// `Invalid` when a team delete is not confirmed or the new place breaks
    /// a tree rule; `NotFound` when the agent, the team, or the project is
    /// gone;
    /// `Conflict` when an `expected_*` value is stale or the seat is taken;
    /// `Refused` when the agent keeps its place or cannot lead; `Storage`
    /// when a read or the write fails, in which case nothing changed.
    pub fn handle(
        &self,
        request: PlaceChangeRequest,
    ) -> Result<PlaceChangeOutcome, HierarchyApplicationError> {
        if let PlaceChangeRequest::TeamDelete { confirm: false, .. } = request {
            return Err(HierarchyApplicationError::Invalid(HierarchyError::Empty {
                field: "confirm",
            }));
        }
        let tree = self.store.tree_exclusion();
        let snapshot = self.store.snapshot()?;
        let change = checked_change(&snapshot, request)?;
        self.check_project(&change)?;
        let temps = self
            .ports
            .temps
            .temp_ids()
            .map_err(HierarchyApplicationError::Storage)?;
        let (rows, teams) = apply_place_change(&snapshot.rows, &snapshot.teams, &change, &temps)
            .map_err(place_change_error)?;
        let outcome = self.holds.change_place(|holds, now| {
            let kept = kept_holds(&snapshot.rows, &rows, holds, now);
            let write = PlaceChangeWrite {
                rows: changed_rows(&snapshot.rows, &rows)
                    .map(|moved| moved.after)
                    .collect(),
                teams: changed_teams(&snapshot.teams, &teams),
                deleted_team: deleted_team(&change),
                kept_holds: kept.iter().map(KeptHold::as_hold).collect(),
            };
            self.writer.write_place_change_held(&tree, &write)?;
            let outcome = PlaceChangeOutcome {
                changed: changed_rows(&snapshot.rows, &rows).collect(),
                covered_by: covered_by(&snapshot.rows, &rows, holds),
                kept_holds: kept,
            };
            Ok((outcome, write.kept_holds))
        })?;
        self.journal(&snapshot, &change, &outcome);
        Ok(outcome)
    }

    fn check_project(&self, change: &PlaceChange) -> Result<(), HierarchyApplicationError> {
        let PlaceChange::TeamMove {
            to_project: Some(project_id),
            ..
        } = change
        else {
            return Ok(());
        };
        let exists = self
            .ports
            .projects
            .exists(*project_id)
            .map_err(HierarchyApplicationError::Storage)?;
        if exists {
            Ok(())
        } else {
            Err(HierarchyApplicationError::NotFound(
                "the project does not exist".to_owned(),
            ))
        }
    }

    /// One entry per agent whose place changed, and for a moved team one for
    /// its lead, or for each member of a team without one (0040 D7, 0098).
    fn journal(&self, snapshot: &TreeSnapshot, change: &PlaceChange, outcome: &PlaceChangeOutcome) {
        let journal = &self.ports.journal;
        // A temp that only followed its parent into another team changed
        // neither role nor parent, so it has no entry (0040 D7).
        for moved in outcome
            .changed
            .iter()
            .filter(|moved| moved.changes_role_or_parent())
        {
            let kept = outcome
                .kept_holds
                .iter()
                .find(|kept| kept.agent_id == moved.after.agent_id);
            journal.agent_moved(moved.after.agent_id, &place_detail(snapshot, moved, kept));
        }
        if let PlaceChange::TeamMove { team, to_project } = change
            && let Ok(moved_team) = stored_team(snapshot, *team)
        {
            for agent_id in agents_of_moved_team(snapshot, moved_team) {
                journal.team_moved(
                    agent_id,
                    moved_team.name().display(),
                    moved_team.project_id(),
                    *to_project,
                );
            }
        }
    }
}

/// The agents that hold the entry of a moved team: its lead, or without one
/// each member (0098). A team with no agents has no record to write to.
fn agents_of_moved_team(snapshot: &TreeSnapshot, team: &Team) -> Vec<AgentId> {
    if let Some(lead_agent_id) = team.lead_agent_id() {
        return vec![lead_agent_id];
    }
    snapshot
        .rows
        .iter()
        .filter(|row| row.team_id == Some(team.id()))
        .map(|row| row.agent_id)
        .collect()
}

/// Places an agent and records each member that an arriving lead takes over,
/// as a change of lead does (0040 D7, 0098).
///
/// # Errors
/// `Storage` when the tree cannot be read or written.
pub fn place_and_record(
    store: &dyn HierarchyStore,
    journal: Option<&dyn PlaceChangeJournal>,
    agent_id: AgentId,
    role: Role,
    parent_agent_id: Option<AgentId>,
    team_id: Option<TeamId>,
) -> Result<(), HierarchyApplicationError> {
    let Some(journal) = journal.filter(|_| role == Role::Lead) else {
        return store.place_agent(agent_id, Some(role), parent_agent_id, team_id);
    };
    let before = store.snapshot()?;
    store.place_agent(agent_id, Some(role), parent_agent_id, team_id)?;
    // The place is stored: an error now would make the caller undo it, so a
    // failed read only loses the entries.
    let Ok(after) = store.snapshot() else {
        return Ok(());
    };
    for moved in changed_parents(&before.rows, &after.rows, agent_id) {
        journal.agent_moved(moved.after.agent_id, &place_detail(&after, &moved, None));
    }
    Ok(())
}

/// The agents other than `placed` whose parent is new.
fn changed_parents<'a>(
    before: &'a [TreeRow],
    after: &'a [TreeRow],
    placed: AgentId,
) -> impl Iterator<Item = PlaceMove> + 'a {
    after.iter().filter_map(move |new| {
        let old = before.iter().find(|old| old.agent_id == new.agent_id)?;
        (new.agent_id != placed && old.parent_agent_id != new.parent_agent_id).then(|| PlaceMove {
            before: old.clone(),
            after: new.clone(),
        })
    })
}

/// `team: a -> b; role: x -> y; parent: p -> q`, and `hold kept: <reason>`
/// when the agent kept a hold (0040 D7).
fn place_detail(snapshot: &TreeSnapshot, moved: &PlaceMove, kept: Option<&KeptHold>) -> String {
    let (before, after) = (&moved.before, &moved.after);
    let role = |row: &TreeRow| row.role.map_or(NO_ROLE, Role::as_str);
    let parent = |row: &TreeRow| {
        row.parent_agent_id
            .and_then(|id| stored_row(snapshot, id).ok())
            .map_or(NO_PARENT, |parent| parent.name.as_str())
    };
    let hold = kept.map_or_else(String::new, |kept| {
        format!(
            "; hold kept: {}",
            kept.reason.as_deref().unwrap_or_default()
        )
    });
    format!(
        "team: {} -> {}; role: {} -> {}; parent: {} -> {}{hold}",
        team_name_text(snapshot, before.team_id),
        team_name_text(snapshot, after.team_id),
        role(before),
        role(after),
        parent(before),
        parent(after),
    )
}

fn team_name_text(snapshot: &TreeSnapshot, team_id: Option<TeamId>) -> &str {
    team_id
        .and_then(|id| snapshot.teams.iter().find(|team| team.id() == id))
        .map_or(NO_TEAM, |team| team.name().display())
}

/// The domain change of a request whose targets exist and whose expected
/// values match the stored tree.
fn checked_change(
    snapshot: &TreeSnapshot,
    request: PlaceChangeRequest,
) -> Result<PlaceChange, HierarchyApplicationError> {
    match request {
        PlaceChangeRequest::AgentMove {
            agent_id,
            team_id,
            expected_team_id,
            expected_role,
        } => {
            let row = stored_row(snapshot, agent_id)?;
            if row.team_id != expected_team_id || row.role != expected_role {
                return Err(stale(format!(
                    "{} changed its place: it is now {} in {}",
                    row.name,
                    row.role.map_or(NO_ROLE, Role::as_str),
                    team_text(snapshot, row.team_id),
                )));
            }
            Ok(PlaceChange::AgentMove {
                agent: agent_id,
                to_team: team_id,
            })
        }
        PlaceChangeRequest::TeamMove {
            team_id,
            project_id,
            expected_project_id,
        } => {
            let team = stored_team(snapshot, team_id)?;
            if team.project_id() != expected_project_id {
                return Err(stale(format!(
                    "the team {} changed its project",
                    team.name().display()
                )));
            }
            Ok(PlaceChange::TeamMove {
                team: team_id,
                to_project: project_id,
            })
        }
        PlaceChangeRequest::LeadChange {
            team_id,
            new_lead_id,
            old_lead_stays,
            expected_lead_id,
        } => {
            let team = stored_team(snapshot, team_id)?;
            if team.lead_agent_id() != expected_lead_id {
                let lead = team.lead_agent_id().map_or_else(
                    || NO_PARENT.to_owned(),
                    |id| {
                        stored_row(snapshot, id)
                            .map_or_else(|_| id.to_string(), |row| row.name.clone())
                    },
                );
                return Err(stale(format!(
                    "the team {} changed its lead: it is now {lead}",
                    team.name().display()
                )));
            }
            stored_row(snapshot, new_lead_id)?;
            Ok(PlaceChange::LeadChange {
                team: team_id,
                new_lead: new_lead_id,
                old_lead_stays,
            })
        }
        PlaceChangeRequest::TeamDelete {
            team_id,
            expected_agent_ids,
            ..
        } => {
            let team = stored_team(snapshot, team_id)?;
            if let Some(expected) = expected_agent_ids {
                let current = team_agent_ids(snapshot, team_id);
                if sorted(expected) != current {
                    let names: Vec<String> = current.iter().map(ToString::to_string).collect();
                    return Err(stale(format!(
                        "the team {} changed its agents: they are now {}",
                        team.name().display(),
                        names.join(", ")
                    )));
                }
            }
            Ok(PlaceChange::TeamDelete { team: team_id })
        }
    }
}

const NO_ROLE: &str = "no role";
const NO_TEAM: &str = "no team";
const NO_PARENT: &str = "none";

fn stored_row(
    snapshot: &TreeSnapshot,
    agent_id: AgentId,
) -> Result<&TreeRow, HierarchyApplicationError> {
    snapshot
        .rows
        .iter()
        .find(|row| row.agent_id == agent_id)
        .ok_or_else(|| HierarchyApplicationError::NotFound("the agent does not exist".to_owned()))
}

fn stored_team(
    snapshot: &TreeSnapshot,
    team_id: TeamId,
) -> Result<&Team, HierarchyApplicationError> {
    snapshot
        .teams
        .iter()
        .find(|team| team.id() == team_id)
        .ok_or_else(|| HierarchyApplicationError::NotFound("the team does not exist".to_owned()))
}

fn team_text(snapshot: &TreeSnapshot, team_id: Option<TeamId>) -> String {
    team_id
        .and_then(|id| snapshot.teams.iter().find(|team| team.id() == id))
        .map_or_else(
            || NO_TEAM.to_owned(),
            |team| format!("the team {}", team.name().display()),
        )
}

/// The agents whose team is `team_id`, in a stable order.
fn team_agent_ids(snapshot: &TreeSnapshot, team_id: TeamId) -> Vec<AgentId> {
    sorted(
        snapshot
            .rows
            .iter()
            .filter(|row| row.team_id == Some(team_id))
            .map(|row| row.agent_id)
            .collect(),
    )
}

fn sorted(mut agent_ids: Vec<AgentId>) -> Vec<AgentId> {
    agent_ids.sort_by_key(ToString::to_string);
    agent_ids.dedup();
    agent_ids
}

const fn stale(message: String) -> HierarchyApplicationError {
    HierarchyApplicationError::Conflict(message)
}

/// Maps a refused change to its wire class: a gone target is `not_found`,
/// an agent that keeps its place or cannot lead is `refused`, and every
/// broken tree rule keeps the class `from_place` gives it.
fn place_change_error(error: HierarchyError) -> HierarchyApplicationError {
    match error {
        HierarchyError::AgentNotFound { .. } | HierarchyError::TeamNotFound => {
            HierarchyApplicationError::NotFound(error.to_string())
        }
        HierarchyError::NotMovable { .. } | HierarchyError::NoSuchLeadCandidate { .. } => {
            HierarchyApplicationError::Refused(error.to_string())
        }
        other => HierarchyApplicationError::from_place(other),
    }
}

fn changed_rows<'a>(
    before: &'a [TreeRow],
    after: &'a [TreeRow],
) -> impl Iterator<Item = PlaceMove> + 'a {
    before.iter().zip(after).filter_map(|(old, new)| {
        let moved = old.role != new.role
            || old.parent_agent_id != new.parent_agent_id
            || old.team_id != new.team_id;
        moved.then(|| PlaceMove {
            before: old.clone(),
            after: new.clone(),
        })
    })
}

/// The teams whose project or lead the change rewrote; a deleted team is
/// not among them.
fn changed_teams(before: &[Team], after: &[Team]) -> Vec<Team> {
    after
        .iter()
        .filter(|team| !before.contains(team))
        .cloned()
        .collect()
}

const fn deleted_team(change: &PlaceChange) -> Option<TeamId> {
    match change {
        PlaceChange::TeamDelete { team } => Some(*team),
        _ => None,
    }
}

#[cfg(test)]
#[path = "place_change_service.tests.rs"]
mod tests;
