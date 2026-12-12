// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock};

use agent_domain::value_objects::ProjectId;

use crate::common::errors::PortError;

/// The names of the teams that use a project, which the hierarchy owns
/// (0040 D8).
pub trait ProjectTeams: Send + Sync {
    /// # Errors
    /// `Storage` when the teams cannot be read.
    fn team_names_using(&self, project_id: ProjectId) -> Result<Vec<String>, PortError>;
}

/// The project teams port that the host connects after the hierarchy is
/// built, because the hierarchy is built after the agent module. Until it is
/// connected, no team uses any project, as in a host with no hierarchy.
#[derive(Default)]
pub struct LateProjectTeams {
    inner: OnceLock<Arc<dyn ProjectTeams>>,
}

impl LateProjectTeams {
    /// The host connects once; a second call has nothing to change.
    pub fn connect(&self, teams: Arc<dyn ProjectTeams>) {
        let _ = self.inner.set(teams);
    }
}

impl ProjectTeams for LateProjectTeams {
    fn team_names_using(&self, project_id: ProjectId) -> Result<Vec<String>, PortError> {
        self.inner.get().map_or_else(
            || Ok(Vec::new()),
            |teams| teams.team_names_using(project_id),
        )
    }
}
