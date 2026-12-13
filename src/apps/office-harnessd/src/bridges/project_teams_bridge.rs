// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::ProjectTeams;
use agent_domain::value_objects::ProjectId;
use hierarchy_application::TreeQuery;
use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_domain::Team;

/// Follows the name of an archived team in the refusal of a project delete
/// (0044 D13).
const ARCHIVED_MARK: &str = "(archived)";

fn storage_failure(error: &HierarchyApplicationError) -> PortError {
    PortError::Storage {
        message: error.to_string(),
        is_disk_failure: false,
    }
}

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
        let tree = self.tree.fetch().map_err(|error| storage_failure(&error))?;
        let archived = self
            .tree
            .archived_teams()
            .map_err(|error| storage_failure(&error))?;
        let label_of = |team: &Team, is_archived: bool| {
            (team.project_id() == Some(project_id)).then(|| {
                let name = team.name().display();
                if is_archived {
                    format!("{name} {ARCHIVED_MARK}")
                } else {
                    name.to_owned()
                }
            })
        };
        let mut labels: Vec<String> = tree
            .teams
            .iter()
            .filter_map(|team_branch| label_of(&team_branch.team, false))
            .chain(archived.iter().filter_map(|team| label_of(team, true)))
            .collect();
        labels.sort_by_key(|label| label.to_lowercase());
        Ok(labels)
    }
}
