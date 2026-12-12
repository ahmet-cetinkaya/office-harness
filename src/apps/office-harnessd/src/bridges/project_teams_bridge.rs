// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::ProjectTeams;
use agent_domain::value_objects::ProjectId;
use hierarchy_application::TreeQuery;

/// Answers the agent module's project-teams port from the hierarchy's tree,
/// so a project delete can name the teams that use the project (0040 D8).
pub struct ProjectTeamsBridge {
    tree: Arc<TreeQuery>,
}

impl ProjectTeamsBridge {
    #[must_use]
    pub fn new(tree: Arc<TreeQuery>) -> Self {
        Self { tree }
    }
}

impl ProjectTeams for ProjectTeamsBridge {
    fn team_names_using(&self, project_id: ProjectId) -> Result<Vec<String>, PortError> {
        let tree = self.tree.fetch().map_err(|error| PortError::Storage {
            message: error.to_string(),
            is_disk_failure: false,
        })?;
        let mut names: Vec<String> = tree
            .teams
            .iter()
            .filter(|team_branch| team_branch.team.project_id() == Some(project_id))
            .map(|team_branch| team_branch.team.name().display().to_owned())
            .collect();
        names.sort_by_key(|name| name.to_lowercase());
        Ok(names)
    }
}
