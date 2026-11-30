// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::Arc;

use agent_application::common::errors::PortError;
use agent_application::common::interfaces::{AgentStore, ProjectStore};
use board_application::common::errors::BoardApplicationError;
use board_application::common::interfaces::OfficeDirectory;
use kernel::{AgentId, ProjectId};

/// Tells the board which agents and projects the office has. The board keeps
/// them as ids in text and never names the agent or project module.
pub struct BoardDirectory {
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
}

impl BoardDirectory {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>, projects: Arc<dyn ProjectStore>) -> Self {
        Self { agents, projects }
    }
}

fn unreadable(error: &PortError) -> BoardApplicationError {
    BoardApplicationError::Storage {
        message: format!("the office cannot be read: {error}"),
        is_disk_failure: false,
    }
}

impl OfficeDirectory for BoardDirectory {
    fn agent_exists(&self, id: &str) -> Result<bool, BoardApplicationError> {
        let Some(agent_id) = AgentId::from_uuid_text(id) else {
            return Ok(false);
        };
        // Only the standard text is stored, so a card never names an agent
        // by a form that the clear and the window cannot match.
        let found = self.agents.find(agent_id).map_err(|e| unreadable(&e))?;
        Ok(found.is_some() && agent_id.to_string() == id)
    }

    fn project_exists(&self, id: &str) -> Result<bool, BoardApplicationError> {
        let Some(project_id) = ProjectId::from_uuid_text(id) else {
            return Ok(false);
        };
        let found = self.projects.find(project_id).map_err(|e| unreadable(&e))?;
        Ok(found.is_some() && project_id.to_string() == id)
    }

    fn live_agent_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        let agents = self.agents.list().map_err(|e| unreadable(&e))?;
        Ok(agents.iter().map(|agent| agent.id.to_string()).collect())
    }

    fn live_project_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        let projects = self.projects.list().map_err(|e| unreadable(&e))?;
        Ok(projects
            .iter()
            .map(|project| project.id.to_string())
            .collect())
    }
}
