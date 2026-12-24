// SPDX-License-Identifier: AGPL-3.0-or-later

//! The ports of the archive that the agent and audit modules answer (0044 D5,
//! D12): the name and the stop of one agent, and the `archive` and `restore`
//! entries of the action record.

use std::sync::Arc;

use agent_application::commands::stop_agent::StopAgentHandler;
use agent_application::common::interfaces::AgentStore;
use agent_domain::enums::AgentStatus;
use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::ActionKind;
use hierarchy_application::common::ports::{ArchiveAgents, ArchiveJournal, SubtreeActionError};
use kernel::AgentId;

use super::change_entries::ChangeEntries;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;

/// Reads the names from the agent store and stops with the agent module's own
/// stop. A temp that stops here ends through the temp watcher, as the stop of
/// an ancestor ends it (0020/FR-005).
pub struct ArchiveAgentsBridge {
    agents: Arc<dyn AgentStore>,
    stop: StopAgentHandler,
}

impl ArchiveAgentsBridge {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>, stop: StopAgentHandler) -> Self {
        Self { agents, stop }
    }
}

impl ArchiveAgents for ArchiveAgentsBridge {
    fn name_of(&self, agent_id: AgentId) -> Result<Option<String>, String> {
        let found = self
            .agents
            .find(agent_id)
            .map_err(|error| error.to_string())?;
        Ok(found.map(|agent| agent.name.as_str().to_owned()))
    }

    fn stop_if_active(&self, agent_id: AgentId) -> Result<(), SubtreeActionError> {
        let found = self
            .agents
            .find(agent_id)
            .map_err(|error| SubtreeActionError(error.to_string()))?;
        let Some(agent) = found else {
            return Ok(());
        };
        if !agent.status.is_running() && agent.status != AgentStatus::Asleep {
            return Ok(());
        }
        self.stop
            .handle(agent_id)
            .map(|_| ())
            .map_err(|error| SubtreeActionError(error.to_string()))
    }
}

/// Writes one `archive` or `restore` entry per agent with the person as actor
/// and tells the clients with `action.recorded`.
pub struct ArchiveJournalBridge {
    entries: ChangeEntries,
}

impl ArchiveJournalBridge {
    #[must_use]
    pub fn new(record: RecordActionHandler, hub: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            entries: ChangeEntries::new(record, hub, alerts),
        }
    }
}

impl ArchiveJournal for ArchiveJournalBridge {
    fn archived(&self, agent_id: AgentId, detail: &str) {
        self.entries
            .write_of_person(ActionKind::Archive, agent_id, detail.to_owned());
    }

    fn restored(&self, agent_id: AgentId, detail: &str) {
        self.entries
            .write_of_person(ActionKind::Restore, agent_id, detail.to_owned());
    }
}
