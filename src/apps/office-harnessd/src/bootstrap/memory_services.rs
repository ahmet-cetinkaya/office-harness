// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::interfaces::AgentStore;
use agent_infrastructure::persistence::{ProjectRepository, SharedConnection};
use hierarchy_application::queries::tree::TreeQuery;
use memory_application::common::interfaces::MemoryStore;
use memory_application::services::{MemoryLock, ReadEntries, ReplaceValues, SaveEntry};
use memory_infrastructure::persistence::MemoryRepository;
use memory_presentation::AgentMemoryHandlers;

use super::StorageAlerts;
use crate::bridges::{MemoryReach, MemoryRefusals};

/// The memory of the projects and the teams (0100).
#[derive(Clone)]
pub struct MemoryServices {
    pub handlers: Arc<AgentMemoryHandlers>,
    pub reach: Arc<MemoryReach>,
    pub refusals: Arc<MemoryRefusals>,
    /// Runs before a change of a secret.
    pub replace_values: Arc<ReplaceValues>,
    /// Held over each request, so that no secret is saved between the
    /// replacement of the values and the write (0100/D4).
    pub texts: BriefingTextGate,
    pub alerts: StorageAlerts,
}

/// Builds the memory over the one database connection. The tree and the agents
/// say where a caller stands.
#[must_use]
pub fn build_memory_services(
    connection: &SharedConnection,
    (tree, agents): (Arc<TreeQuery>, Arc<dyn AgentStore>),
    texts: BriefingTextGate,
    alerts: StorageAlerts,
) -> MemoryServices {
    let store: Arc<dyn MemoryStore> = Arc::new(MemoryRepository::new(connection.handle()));
    let entries = ReadEntries::new(Arc::clone(&store), Arc::clone(texts.redactor()));
    let lock = MemoryLock::default();
    let projects = Arc::new(ProjectRepository::new(connection.clone()));
    MemoryServices {
        handlers: Arc::new(AgentMemoryHandlers::new(
            entries,
            SaveEntry::new(Arc::clone(&store), lock.clone()),
        )),
        reach: Arc::new(MemoryReach::new(tree, agents, projects)),
        refusals: Arc::default(),
        replace_values: Arc::new(ReplaceValues::new(store, lock)),
        texts,
        alerts,
    }
}
