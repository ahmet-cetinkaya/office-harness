// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::Arc;

use hierarchy_domain::entities::TeamId;
use hierarchy_domain::{ArchivedRow, Role, Team, TreeRow, archived_below};
use kernel::{AgentId, ProjectId};

use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::{ArchiveStore, HierarchyStore, TreeSnapshot};

/// One agent as the tree shows it (FR-004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeAgent {
    pub agent_id: AgentId,
    pub role: Option<Role>,
    pub team_id: Option<TeamId>,
}

/// One team branch: the lead, when the team has one, and its members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeTeam {
    pub team: Team,
    pub lead: Option<TreeAgent>,
    pub members: Vec<TreeAgent>,
}

/// The whole company in one read (FR-004).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree {
    pub ceo: Option<TreeAgent>,
    pub teams: Vec<TreeTeam>,
    pub unassigned: Vec<TreeAgent>,
}

/// Reads the tree for `hierarchy.tree`.
pub struct TreeQuery {
    store: Arc<dyn HierarchyStore>,
    archive: Option<Arc<dyn ArchiveStore>>,
}

impl TreeQuery {
    #[must_use]
    pub fn new(store: Arc<dyn HierarchyStore>) -> Self {
        Self {
            store,
            archive: None,
        }
    }

    /// Attaches the archive, which `last_places` reads.
    #[must_use]
    pub fn with_archive(mut self, archive: Arc<dyn ArchiveStore>) -> Self {
        self.archive = Some(archive);
        self
    }

    /// The last place of every archived agent, named as the archive shows it
    /// (0044 contract). Empty while no archive is attached.
    ///
    /// # Errors
    /// `Storage` when a read fails.
    pub fn last_places(&self) -> Result<HashMap<AgentId, LastPlace>, HierarchyApplicationError> {
        let Some(archive) = &self.archive else {
            return Ok(HashMap::new());
        };
        let archived = archive.archived()?;
        let active = self.store.snapshot()?;
        let teams: Vec<Team> = active.teams.into_iter().chain(archived.teams).collect();
        Ok(last_places(&archived.agents, &active.rows, &teams))
    }

    /// The teams whose lead is archived, for the refusal of a project delete
    /// (0044 D13). Empty while no archive is attached.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn archived_teams(&self) -> Result<Vec<Team>, HierarchyApplicationError> {
        match &self.archive {
            Some(archive) => Ok(archive.archived()?.teams),
            None => Ok(Vec::new()),
        }
    }

    /// Every team, the archived ones included. No archive and no restore runs
    /// between the two reads, so no team is missing from both.
    ///
    /// # Errors
    /// `Storage` when a read fails.
    pub fn every_team(&self) -> Result<Vec<Team>, HierarchyApplicationError> {
        let _tree = self.store.tree_exclusion();
        let mut teams = self.store.snapshot()?.teams;
        teams.extend(self.archived_teams()?);
        Ok(teams)
    }

    /// The archived agents as tree rows at their last place, which the rules
    /// that walk a chain read beside `store_snapshot` to tell an archived
    /// agent that a caller could have acted on (0044 D10). Empty while no
    /// archive is attached.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn archived_rows(&self) -> Result<Vec<TreeRow>, HierarchyApplicationError> {
        let Some(archive) = &self.archive else {
            return Ok(Vec::new());
        };
        Ok(archive
            .archived()?
            .agents
            .into_iter()
            .map(|entry| entry.row)
            .collect())
    }

    /// The archived agents below `agent_id` by last place that were archived
    /// in its set, as a permanent delete takes them; empty when the agent is
    /// not archived.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn archived_below(
        &self,
        agent_id: AgentId,
    ) -> Result<Vec<AgentId>, HierarchyApplicationError> {
        let Some(archive) = &self.archive else {
            return Ok(Vec::new());
        };
        Ok(archived_below(&archive.archived()?.agents, agent_id).unwrap_or_default())
    }

    /// # Errors
    /// `Storage` when the read fails.
    pub fn fetch(&self) -> Result<Tree, HierarchyApplicationError> {
        let snapshot = self.store.snapshot()?;
        Ok(assemble(&snapshot.rows, &snapshot.teams))
    }

    /// The tree rows as they are right now, for the rules that walk a chain
    /// (the agent-call descendant check, FR-008). The tree query itself
    /// assembles; this is the raw walk's input.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn store_snapshot(&self) -> Result<Vec<TreeRow>, HierarchyApplicationError> {
        Ok(self.store.snapshot()?.rows)
    }

    /// The rows and the active teams in one read, for a rule that needs the
    /// project of a team too.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn snapshot(&self) -> Result<TreeSnapshot, HierarchyApplicationError> {
        self.store.snapshot()
    }

    /// Every placed agent's role and team name as the rows hold them now,
    /// for the agent rows the server answers with. An agent outside the map
    /// is outside the hierarchy.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn row_places(&self) -> Result<HashMap<AgentId, RowPlace>, HierarchyApplicationError> {
        let snapshot = self.store.snapshot()?;
        Ok(row_places(&snapshot.rows, &snapshot.teams))
    }
}

/// One agent's place for its row: the role, and the team's name. The name
/// is display text read at the time of the answer, never a key (joins go
/// through the tree), so a renamed team shows in the next answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowPlace {
    pub role: Option<Role>,
    pub team_name: Option<String>,
}

/// Where an archived agent was: the place columns the archive left as they
/// were, with the names that a window shows (0044 D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastPlace {
    pub role: Option<Role>,
    pub parent_id: Option<AgentId>,
    pub parent_name: Option<String>,
    pub team_id: Option<TeamId>,
    pub team_name: Option<String>,
    /// The project of the team, when the agent had one.
    pub project_id: Option<ProjectId>,
}

/// Maps each archived agent to its last place. A parent is named from the
/// active rows or the archived ones, a team from the active or archived teams.
#[must_use]
pub fn last_places(
    archived: &[ArchivedRow],
    active: &[TreeRow],
    teams: &[Team],
) -> HashMap<AgentId, LastPlace> {
    let name_of = |agent_id: AgentId| {
        active
            .iter()
            .chain(archived.iter().map(|entry| &entry.row))
            .find(|row| row.agent_id == agent_id)
            .map(|row| row.name.clone())
    };
    archived
        .iter()
        .map(|entry| {
            let row = &entry.row;
            let team = row
                .team_id
                .and_then(|team_id| teams.iter().find(|team| team.id() == team_id));
            let place = LastPlace {
                role: row.role,
                parent_id: row.parent_agent_id,
                parent_name: row.parent_agent_id.and_then(name_of),
                team_id: row.team_id,
                team_name: team.map(|team| team.name().display().to_owned()),
                project_id: team.and_then(Team::project_id),
            };
            (row.agent_id, place)
        })
        .collect()
}

/// Maps each tree row to its place, naming its team from the team rows.
#[must_use]
pub fn row_places(rows: &[TreeRow], teams: &[Team]) -> HashMap<AgentId, RowPlace> {
    rows.iter()
        .map(|row| {
            let team_name = row.team_id.and_then(|team_id| {
                teams
                    .iter()
                    .find(|team| team.id() == team_id)
                    .map(|team| team.name().display().to_owned())
            });
            (
                row.agent_id,
                RowPlace {
                    role: row.role,
                    team_name,
                },
            )
        })
        .collect()
}

/// Assembles the tree: the CEO, every team with its lead and members, and
/// the agents that are outside the hierarchy.
#[must_use]
pub fn assemble(rows: &[TreeRow], teams: &[Team]) -> Tree {
    let mut tree = Tree::default();
    for row in rows {
        match row.role {
            Some(Role::Ceo) => tree.ceo = Some(TreeAgent::of(row)),
            Some(Role::Lead) => {
                // The row names the team it leads; matching the team by
                // its lead column instead would tie the tree to the seat's
                // stored state (a stale first lead_agent_id hides the team).
                if let Some(team) = teams.iter().find(|team| Some(team.id()) == row.team_id) {
                    tree.teams.push(TreeTeam {
                        team: team.clone(),
                        lead: Some(TreeAgent::of(row)),
                        members: rows
                            .iter()
                            .filter(|member| {
                                member.parent_agent_id == Some(row.agent_id)
                                    && member.role == Some(Role::Member)
                            })
                            .map(TreeAgent::of)
                            .collect(),
                    });
                }
            }
            Some(Role::Member) => {}
            None => tree.unassigned.push(TreeAgent::of(row)),
        }
    }
    tree.teams.extend(teams_without_lead(rows, teams));
    tree
}

/// The teams that have no lead, each with its members, which sit under the
/// CEO or under no agent (0098).
fn teams_without_lead<'a>(
    rows: &'a [TreeRow],
    teams: &'a [Team],
) -> impl Iterator<Item = TreeTeam> + 'a {
    let ceo_id = rows
        .iter()
        .find(|row| row.role == Some(Role::Ceo))
        .map(|row| row.agent_id);
    teams
        .iter()
        .filter(|team| team.lead_agent_id().is_none())
        .map(move |team| TreeTeam {
            team: team.clone(),
            lead: None,
            members: rows
                .iter()
                .filter(|member| {
                    member.team_id == Some(team.id())
                        && member.role == Some(Role::Member)
                        && member.parent_agent_id == ceo_id
                })
                .map(TreeAgent::of)
                .collect(),
        })
}

impl TreeAgent {
    fn of(row: &TreeRow) -> Self {
        Self {
            agent_id: row.agent_id,
            role: row.role,
            team_id: row.team_id,
        }
    }
}

#[cfg(test)]
#[path = "tree_query.tests.rs"]
mod tests;
