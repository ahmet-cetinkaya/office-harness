// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::interfaces::{AgentStore, ProjectStore};
use agent_infrastructure::persistence::{ProjectRepository, SharedConnection};
use audit_infrastructure::persistence::ActionRepository;
use hierarchy_application::queries::tree::TreeQuery;
use memory_application::common::interfaces::MemoryStore;
use memory_application::services::{
    CheckScopes, DeleteScopes, MeaningEntries, MemoryLock, OfficeView, PersonChanges, PersonView,
    ReadEntries, ReplaceValues, ReviewScopes, SaveEntry, UndoAgent,
};
use memory_infrastructure::model_program::{ModelProgramClient, system_resolver};
use memory_infrastructure::persistence::{MeaningRepository, MemoryRepository};
use memory_presentation::{
    AgentMemoryHandlers, PersonChangeHandlers, PersonMemoryHandlers, PersonUndoHandlers,
};

use super::{ServerLog, StorageAlerts};
use crate::bridges::{
    AgentMeaningSearch, MeaningHost, MemoryNews, MemoryReach, MemoryRefusals, MemoryReminder,
    MemoryReviews, MemoryScopes,
};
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
    pub reviews: Arc<MemoryReviews>,
    pub reminder: Arc<MemoryReminder>,
    pub refusals: Arc<MemoryRefusals>,
    pub meaning: Arc<MeaningHost>,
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
    let lock = MemoryLock::default();
    let projects: Arc<dyn ProjectStore> = Arc::new(ProjectRepository::new(connection.clone()));
    let reach = Arc::new(MemoryReach::new(
        Arc::clone(&tree),
        agents,
        Arc::clone(&projects),
    ));
    let prepared = Arc::new(MeaningEntries::new(
        Arc::clone(&store),
        Arc::new(MeaningRepository::new(connection.handle())),
        lock.clone(),
        Arc::clone(texts.redactor()),
    ));
    let meaning = Arc::new(MeaningHost::new(
        Arc::clone(&prepared),
        ModelProgramClient::new(system_resolver()),
        (Arc::clone(&reach), texts.clone()),
        (events.clone(), log.clone()),
    ));
    let entries = ReadEntries::new(
        Arc::clone(&store),
        lock.clone(),
        Arc::clone(texts.redactor()),
        Arc::new(AgentMeaningSearch::new(Arc::clone(&meaning))),
    );
    let view = Arc::new(PersonView::new(
        Arc::clone(&store),
        lock.clone(),
        Arc::clone(texts.redactor()),
    ));
    let office_view = OfficeView::new(
        Arc::clone(&store),
        lock.clone(),
        Arc::clone(texts.redactor()),
    );
    let news = MemoryNews::new(Arc::clone(&view), events.clone(), log.clone());
    let checks = Arc::new(CheckScopes::new(Arc::clone(&store), lock.clone()));
    let scopes = Arc::new(MemoryScopes::new(
        (
            DeleteScopes::new(Arc::clone(&store), lock.clone()),
            prepared,
        ),
        tree,
        projects,
        news.clone(),
        log.clone(),
    ));
    scopes.sweep();
    let reviews = Arc::new(MemoryReviews::new(
        ReviewScopes::new(lock.clone()),
        Arc::clone(&reach),
        news.clone(),
        log.clone(),
    ));
    let reminder = Arc::new(MemoryReminder::new(
        ActionRepository::new(connection.handle()),
        Arc::clone(&reach),
    ));
    MemoryServices {
        handlers: Arc::new(AgentMemoryHandlers::new(
            entries,
            SaveEntry::new(Arc::clone(&store), lock.clone()),
        )),
        person_handlers: Arc::new(PersonMemoryHandlers::new(
            view,
            office_view,
            Arc::clone(&checks),
        )),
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
        reach,
        reviews,
        reminder,
        meaning,
        refusals: Arc::default(),
        replace_values: Arc::new(ReplaceValues::new(store, lock)),
        texts,
        alerts,
        scopes,
    }
}
