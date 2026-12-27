// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::interfaces::{AgentStore, ProjectStore};
use agent_infrastructure::persistence::{ProjectRepository, SharedConnection};
use hierarchy_application::queries::tree::TreeQuery;
use memory_application::common::interfaces::MemoryStore;
use memory_application::services::{
    CheckScopes, DeleteScopes, MemoryLock, PersonChanges, PersonView, ReadEntries, ReplaceValues,
    SaveEntry, UndoAgent,
};
use memory_infrastructure::persistence::MemoryRepository;
use memory_presentation::{
    AgentMemoryHandlers, PersonChangeHandlers, PersonMemoryHandlers, PersonUndoHandlers,
};

use super::{ServerLog, StorageAlerts};
use crate::bridges::{MemoryNews, MemoryReach, MemoryRefusals, MemoryScopes};
use crate::server::EventHub;

/// The memory of the projects and the teams (0100).
#[derive(Clone)]
pub struct MemoryServices {
    pub handlers: Arc<AgentMemoryHandlers>,
    pub person_handlers: Arc<PersonMemoryHandlers>,
    pub change_handlers: Arc<PersonChangeHandlers>,
    pub undo_handlers: Arc<PersonUndoHandlers>,
    pub news: MemoryNews,
    pub checks: Arc<CheckScopes>,
    pub reach: Arc<MemoryReach>,
    pub refusals: Arc<MemoryRefusals>,
    /// Runs before a change of a secret.
    pub replace_values: Arc<ReplaceValues>,
    /// Held over each request, so that no secret is saved between the
    /// replacement of the values and the write (0100/D4).
    pub texts: BriefingTextGate,
    pub alerts: StorageAlerts,
    /// The memory of what the office deletes.
    pub scopes: Arc<MemoryScopes>,
}

/// Builds the memory over the one database connection. The tree and the agents
/// say where a caller stands.
#[must_use]
pub fn build_memory_services(
    connection: &SharedConnection,
    (tree, agents): (Arc<TreeQuery>, Arc<dyn AgentStore>),
    texts: BriefingTextGate,
    (alerts, log): (StorageAlerts, &ServerLog),
    events: &EventHub,
) -> MemoryServices {
    let store: Arc<dyn MemoryStore> = Arc::new(MemoryRepository::new(connection.handle()));
    let entries = ReadEntries::new(Arc::clone(&store), Arc::clone(texts.redactor()));
    let lock = MemoryLock::default();
    let view = Arc::new(PersonView::new(
        Arc::clone(&store),
        lock.clone(),
        Arc::clone(texts.redactor()),
    ));
    let news = MemoryNews::new(Arc::clone(&view), events.clone(), log.clone());
    let checks = Arc::new(CheckScopes::new(Arc::clone(&store), lock.clone()));
    let projects: Arc<dyn ProjectStore> = Arc::new(ProjectRepository::new(connection.clone()));
    let scopes = Arc::new(MemoryScopes::new(
        DeleteScopes::new(Arc::clone(&store), lock.clone()),
        Arc::clone(&tree),
        Arc::clone(&projects),
        news.clone(),
        log.clone(),
    ));
    scopes.sweep();
    MemoryServices {
        handlers: Arc::new(AgentMemoryHandlers::new(
            entries,
            SaveEntry::new(Arc::clone(&store), lock.clone()),
        )),
        person_handlers: Arc::new(PersonMemoryHandlers::new(view, Arc::clone(&checks))),
        change_handlers: Arc::new(PersonChangeHandlers::new(
            PersonChanges::new(Arc::clone(&store), lock.clone()),
            SaveEntry::new(Arc::clone(&store), lock.clone()),
        )),
        undo_handlers: Arc::new(PersonUndoHandlers::new(UndoAgent::new(
            Arc::clone(&store),
            lock.clone(),
        ))),
        news,
        checks,
        reach: Arc::new(MemoryReach::new(tree, agents, projects)),
        refusals: Arc::default(),
        replace_values: Arc::new(ReplaceValues::new(store, lock)),
        texts,
        alerts,
        scopes,
    }
}
