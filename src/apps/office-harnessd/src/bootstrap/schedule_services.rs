// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::command_line::split_command;
use agent_application::common::interfaces::{AgentStore, SettingsStore};
use agent_domain::value_objects::AgentCommand;
use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::TreeQuery;
use hierarchy_domain::Role;
use kernel::AgentId;
use schedule_application::common::interfaces::{
    CommandCheck, ParentCheck, ParentStanding, ScheduleCapSource, ScheduleStore,
};
use schedule_application::services::RunBook;
use schedule_infrastructure::persistence::ScheduleRepository;

use super::ServerLog;
use crate::bridges::{ScheduleAgentSettings, SettingsScheduleCap};

const BLANK_COMMAND: &str = "must not be blank";
const UNREADABLE_COMMAND: &str = "must start with a program name and close every quote";

/// The schedule module's store and the cap sources over the office settings.
pub struct ScheduleServices {
    pub store: Arc<dyn ScheduleStore>,
    pub cap: Arc<dyn ScheduleCapSource>,
    /// The agent switch and the cap per agent (0035), read at each request.
    pub agent_settings: Arc<ScheduleAgentSettings>,
}

/// Builds the schedule services over the shared connection. A run that has no
/// result is a run that a stop cut short: it fails with the reason that the
/// server stopped, and nothing is started for it (0025 D4, PB-1).
#[must_use]
pub fn build_schedule_services(
    connection: &SharedConnection,
    settings: Arc<dyn SettingsStore>,
    log: &ServerLog,
) -> ScheduleServices {
    let store: Arc<dyn ScheduleStore> = Arc::new(ScheduleRepository::new(connection.handle()));
    match RunBook::new(Arc::clone(&store)).fail_open_runs() {
        Ok(0) => {}
        Ok(failed) => log.info(&format!("schedule runs failed at start: {failed}")),
        Err(error) => log.error(&format!("the open schedule runs were not failed: {error}")),
    }
    ScheduleServices {
        store,
        cap: Arc::new(SettingsScheduleCap::new(Arc::clone(&settings), log.clone())),
        agent_settings: Arc::new(ScheduleAgentSettings::new(settings, log.clone())),
    }
}

/// Answers whether an agent can be the parent of a scheduled new temp: it is
/// in the tree with the role of a team lead (0034/FR-001). A tree that cannot
/// be read answers `Missing`, so a save is refused and nothing is kept. An
/// agent that is outside the active tree and archived answers `Archived`
/// (0044/FR-002).
pub struct TreeParentCheck {
    tree: Arc<TreeQuery>,
    agents: Arc<dyn AgentStore>,
}

impl TreeParentCheck {
    #[must_use]
    pub fn new(tree: Arc<TreeQuery>, agents: Arc<dyn AgentStore>) -> Self {
        Self { tree, agents }
    }

    fn is_archived(&self, agent_id: AgentId) -> bool {
        matches!(self.agents.find(agent_id), Ok(Some(agent)) if agent.is_archived())
    }
}

impl ParentCheck for TreeParentCheck {
    fn standing(&self, agent_id: AgentId) -> ParentStanding {
        let Ok(rows) = self.tree.store_snapshot() else {
            return ParentStanding::Missing;
        };
        match rows.iter().find(|row| row.agent_id == agent_id) {
            None if self.is_archived(agent_id) => ParentStanding::Archived,
            None => ParentStanding::Missing,
            Some(row) if row.role == Some(Role::Lead) => ParentStanding::TeamLead,
            Some(_) => ParentStanding::NotTeamLead,
        }
    }
}

/// The rules that the person's create of an agent applies to a CLI command
/// (0001/FR-012): the create's own parse and split, so no rule is copied.
pub struct AgentCommandCheck;

impl CommandCheck for AgentCommandCheck {
    fn check(&self, command: &str) -> Result<(), &'static str> {
        let parsed = AgentCommand::parse(command).map_err(|_| BLANK_COMMAND)?;
        split_command(&parsed)
            .map(|_| ())
            .map_err(|_| UNREADABLE_COMMAND)
    }
}

#[cfg(test)]
#[path = "schedule_services.tests.rs"]
mod tests;
