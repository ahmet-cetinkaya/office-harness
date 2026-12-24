// SPDX-License-Identifier: AGPL-3.0-or-later

//! The ports of a change of place that the agent and audit modules answer
//! (0040 D4, D7): which agents are temps, whether a project exists, and the
//! `place_change` entries of the action record.

use std::collections::HashSet;
use std::sync::Arc;

use agent_application::common::interfaces::AgentStore;
use agent_application::queries::list_projects::ListProjectsHandler;
use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::ActionKind;
use hierarchy_application::common::ports::{KnownProjects, PlaceChangeJournal, TempAgents};
use kernel::{AgentId, ProjectId};

use super::change_entries::ChangeEntries;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;

const NO_PROJECT: &str = "no project";

/// The temps of the office, read from the agent store.
pub struct TempAgentsBridge {
    agents: Arc<dyn AgentStore>,
}

impl TempAgentsBridge {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>) -> Self {
        Self { agents }
    }
}

impl TempAgents for TempAgentsBridge {
    fn temp_ids(&self) -> Result<HashSet<AgentId>, String> {
        let agents = self.agents.list().map_err(|error| error.to_string())?;
        Ok(agents
            .into_iter()
            .filter(|agent| agent.temp.is_some())
            .map(|agent| agent.id)
            .collect())
    }
}

/// The projects of the office, as the agent module lists them. It answers
/// both whether a project exists and its name for a record entry.
#[derive(Clone)]
pub struct ProjectsBridge {
    projects: ListProjectsHandler,
}

impl ProjectsBridge {
    #[must_use]
    pub fn new(projects: ListProjectsHandler) -> Self {
        Self { projects }
    }

    fn name_of(&self, project_id: Option<ProjectId>) -> String {
        let Some(project_id) = project_id else {
            return NO_PROJECT.to_owned();
        };
        self.projects
            .handle()
            .ok()
            .and_then(|projects| {
                projects
                    .into_iter()
                    .find(|project| project.id == project_id)
            })
            .map_or_else(
                || project_id.to_string(),
                |project| project.name.to_string(),
            )
    }
}

impl KnownProjects for ProjectsBridge {
    fn exists(&self, project_id: ProjectId) -> Result<bool, String> {
        let projects = self.projects.handle().map_err(|error| error.to_string())?;
        Ok(projects.iter().any(|project| project.id == project_id))
    }
}

/// Writes one `place_change` entry per moved agent with whoever asked for the
/// change as actor, and tells the clients with `action.recorded`. A failed record
/// write is the bridge's to report: the change itself is already stored.
pub struct PlaceChangeJournalBridge {
    entries: ChangeEntries,
    projects: ProjectsBridge,
}

impl PlaceChangeJournalBridge {
    #[must_use]
    pub fn new(
        record: RecordActionHandler,
        projects: ProjectsBridge,
        hub: EventHub,
        alerts: StorageAlerts,
    ) -> Self {
        Self {
            entries: ChangeEntries::new(record, hub, alerts),
            projects,
        }
    }

    fn record_entry(&self, agent_id: AgentId, detail: String) {
        self.entries
            .write_of_requester(ActionKind::PlaceChange, agent_id, detail);
    }
}

impl PlaceChangeJournal for PlaceChangeJournalBridge {
    fn agent_moved(&self, agent_id: AgentId, detail: &str) {
        self.record_entry(agent_id, detail.to_owned());
    }

    fn team_moved(
        &self,
        agent_id: AgentId,
        team_name: &str,
        from: Option<ProjectId>,
        to: Option<ProjectId>,
    ) {
        let detail = format!(
            "team {team_name}: project: {} -> {}",
            self.projects.name_of(from),
            self.projects.name_of(to)
        );
        self.record_entry(agent_id, detail);
    }
}
