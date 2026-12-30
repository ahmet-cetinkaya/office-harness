// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use agent_application::common::interfaces::{AgentStore, ProjectStore};
use agent_domain::entities::Project;
use hierarchy_application::common::interfaces::TreeSnapshot;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::{Role, Team, TeamId, TreeRow};
use kernel::{AgentId, ProjectId};
use memory_application::services::OfficeScope;
use memory_domain::{Author, AuthorKind, Place, Scope, ScopeKind};
use memory_presentation::AgentCaller;

use super::memory_scopes::{project_scope, team_scope};

/// Says which project and which team an agent belongs to at the moment of its
/// request (0100/FR-002). It reads the tree and the agents, never the request.
pub struct MemoryReach {
    tree: Arc<TreeQuery>,
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
}

impl MemoryReach {
    #[must_use]
    pub fn new(
        tree: Arc<TreeQuery>,
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
    ) -> Self {
        Self {
            tree,
            agents,
            projects,
        }
    }

    /// The tree as one request sees it. The teams of an archived lead are not
    /// in it.
    ///
    /// # Errors
    /// The text of a failure to read it.
    pub fn tree_now(&self) -> Result<TreeSnapshot, String> {
        self.tree.snapshot().map_err(|error| error.to_string())
    }

    /// The name of a project or a team that is not archived; `None` for one
    /// that is not there.
    ///
    /// # Errors
    /// The text of a failure to read the office.
    pub fn scope_name(&self, scope: &Scope) -> Result<Option<String>, String> {
        let tree = self.tree_now()?;
        let projects = self.projects.list().map_err(|error| error.to_string())?;
        Ok(scope_names(&projects, &tree.teams).remove(scope))
    }

    /// The name for a line of the action record, that of an archived team too.
    ///
    /// # Errors
    /// The text of a failure to read the office.
    pub fn recorded_name(&self, scope: &Scope) -> Result<Option<String>, String> {
        if let Some(name) = self.scope_name(scope)? {
            return Ok(Some(name));
        }
        let archived = self
            .tree
            .archived_teams()
            .map_err(|error| error.to_string())?;
        Ok(scope_names(&[], &archived).remove(scope))
    }

    /// Every project and every team, the archived ones too, with the project
    /// that each team belongs to now.
    ///
    /// # Errors
    /// The text of a failure to read the office.
    pub fn office(&self) -> Result<Vec<OfficeScope>, String> {
        let active: HashSet<TeamId> = self.tree_now()?.teams.iter().map(Team::id).collect();
        let teams = self.tree.every_team().map_err(|error| error.to_string())?;
        let projects = self.projects.list().map_err(|error| error.to_string())?;
        let of_projects = projects.iter().map(|project| OfficeScope {
            scope: project_scope(project.id),
            project: None,
            is_archived: false,
        });
        let of_teams = teams.iter().map(|team| OfficeScope {
            scope: team_scope(team.id()),
            project: team.project_id().map(project_scope),
            is_archived: !active.contains(&team.id()),
        });
        Ok(of_projects.chain(of_teams).collect())
    }

    /// Whether the project or the team was deleted. No archive and no restore
    /// of a team runs during the look. The caller holds no lock of the tree.
    ///
    /// # Errors
    /// The text of a failure to read the office.
    pub fn is_deleted(&self, scope: &Scope) -> Result<bool, String> {
        let teams = self.tree.every_team().map_err(|error| error.to_string())?;
        let projects = self.projects.list().map_err(|error| error.to_string())?;
        Ok(!scope_names(&projects, &teams).contains_key(scope))
    }

    /// The folder of the project, or of the project that the team is in;
    /// `None` for a team without one and for a scope that is not there.
    ///
    /// # Errors
    /// The text of a failure to read the office.
    pub fn project_folder(&self, scope: &Scope) -> Result<Option<PathBuf>, String> {
        let project = match scope.kind {
            ScopeKind::Project => Some(scope.clone()),
            ScopeKind::Team => self
                .tree
                .every_team()
                .map_err(|error| error.to_string())?
                .iter()
                .find(|team| team_scope(team.id()) == *scope)
                .and_then(Team::project_id)
                .map(project_scope),
        };
        let projects = self.projects.list().map_err(|error| error.to_string())?;
        Ok(projects
            .into_iter()
            .find(|known| project == Some(project_scope(known.id)))
            .map(|known| known.folder))
    }

    /// Whether the agent is no temp and has a project or a team in its reach.
    ///
    /// # Errors
    /// The text of a failure to read the office, or that the agent is gone.
    pub fn has_lasting_memory(&self, id: AgentId) -> Result<bool, String> {
        let caller = self.caller(id, &self.tree_now()?)?;
        Ok(caller.author.kind != AuthorKind::Temp && !caller.place.reach().is_empty())
    }

    /// The agent, its place, and the names of the scopes in its reach.
    ///
    /// # Errors
    /// The text of a failure to read the office, or that the agent is gone.
    pub fn caller(&self, id: AgentId, tree: &TreeSnapshot) -> Result<AgentCaller, String> {
        let agent = self
            .agents
            .find(id)
            .map_err(|error| error.to_string())?
            .ok_or("the agent is gone")?;
        let projects = self.projects.list().map_err(|error| error.to_string())?;
        let is_temp = agent.temp.is_some();
        let place = place_of(id, is_temp, agent.project_id, tree, || {
            projects.iter().map(|project| project.id).collect()
        });
        Ok(AgentCaller {
            author: Author {
                kind: if is_temp {
                    AuthorKind::Temp
                } else {
                    AuthorKind::Agent
                },
                agent_id: Some(id.to_string()),
                name: agent.name.to_string(),
            },
            place,
            scope_names: scope_names(&projects, &tree.teams),
        })
    }
}

fn scope_names(projects: &[Project], teams: &[Team]) -> HashMap<Scope, String> {
    let of_projects = projects
        .iter()
        .map(|project| (project_scope(project.id), project.name.to_string()));
    let of_teams = teams
        .iter()
        .map(|team| (team_scope(team.id()), team.name().display().to_owned()));
    of_projects.chain(of_teams).collect()
}

pub(super) fn place_of(
    id: AgentId,
    is_temp: bool,
    own_project: Option<ProjectId>,
    tree: &TreeSnapshot,
    all_projects: impl FnOnce() -> Vec<ProjectId>,
) -> Place {
    let row = row_of(&tree.rows, id);
    if row.is_some_and(|row| row.role == Some(Role::Ceo)) {
        let projects = all_projects().into_iter().map(project_scope);
        let teams = tree.teams.iter().map(|team| team_scope(team.id()));
        return Place::Ceo {
            scopes: projects.chain(teams).collect(),
        };
    }
    let team = if is_temp {
        team_above(tree, id)
    } else {
        row.and_then(|row| team_of(&tree.teams, row))
    };
    Place::Agent {
        project: team
            .map_or(own_project, Team::project_id)
            .map(project_scope),
        team: team.map(|team| team_scope(team.id())),
        is_temp,
    }
}

/// The team of the temp itself or of the first agent above it that has one.
fn team_above(tree: &TreeSnapshot, id: AgentId) -> Option<&Team> {
    let mut current = row_of(&tree.rows, id);
    // A tree has no cycle; the bound keeps a damaged one from holding a
    // request for ever.
    for _ in 0..tree.rows.len() {
        let row = current?;
        if let Some(team) = team_of(&tree.teams, row) {
            return Some(team);
        }
        current = row.parent_agent_id.and_then(|id| row_of(&tree.rows, id));
    }
    None
}

fn row_of(rows: &[TreeRow], id: AgentId) -> Option<&TreeRow> {
    rows.iter().find(|row| row.agent_id == id)
}

fn team_of<'teams>(teams: &'teams [Team], row: &TreeRow) -> Option<&'teams Team> {
    teams
        .iter()
        .find(|team| row.team_id == Some(team.id()) || team.lead_agent_id() == Some(row.agent_id))
}
