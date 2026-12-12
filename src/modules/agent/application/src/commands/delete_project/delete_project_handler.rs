// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::value_objects::ProjectId;

use crate::common::errors::ApplicationError;
use crate::common::interfaces::{LateProjectTeams, ProjectStore, ProjectTeams};
use crate::common::lookup::require_project;

/// Deletes a project that no agent or team uses (`project.delete`, FR-013).
#[derive(Clone)]
pub struct DeleteProjectHandler {
    projects: Arc<dyn ProjectStore>,
    teams: Arc<dyn ProjectTeams>,
}

impl DeleteProjectHandler {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectStore>) -> Self {
        Self {
            projects,
            teams: Arc::new(LateProjectTeams::default()),
        }
    }

    #[must_use]
    pub fn with_teams(mut self, teams: Arc<dyn ProjectTeams>) -> Self {
        self.teams = teams;
        self
    }

    /// # Errors
    /// `NotFound`, or `Conflict` naming the agents and teams that still use the project.
    pub fn handle(&self, project_id: ProjectId) -> Result<(), ApplicationError> {
        require_project(&*self.projects, project_id)?;
        let teams = self.teams.team_names_using(project_id)?;
        Ok(self.projects.delete(project_id, &teams)?)
    }
}

#[cfg(test)]
#[path = "delete_project_handler.tests.rs"]
mod tests;
