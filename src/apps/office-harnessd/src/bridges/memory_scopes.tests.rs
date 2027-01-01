// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_infrastructure::persistence::{ProjectRepository, SharedConnection};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::NoRedaction;
use memory_application::services::{MemoryLock, PersonView};
use memory_infrastructure::persistence::{MeaningRepository, MemoryRepository};

use super::*;
use crate::bootstrap::{LEDGERS, migrate_all, open_log, prepare_folders};
use crate::config::Config;
use crate::server::EventHub;

const LEFT_OVER: &str = "INSERT INTO memory_entries (id, scope_kind, scope_id, state, version, \
     title, title_key, text, kind, author_kind, author_name, has_person_word, changed_at, \
     state_changed_at, added_change_number, change_number) \
     VALUES ('00000000-0000-4000-8000-000000000001', 'team', 'gone', 'active', 1, 'a', 'a', 'x', \
     'fact', 'person', 'You', 1, 1, 1, 0, 0)";

/// The entries that a sweep leaves, after `damage` ran on the database.
fn left_after_sweep(damage: &str) -> usize {
    let folder = tempfile::tempdir().expect("folder");
    let config = Config::at(folder.path().join("office"));
    prepare_folders(&config).expect("folders");
    let mut connection = rusqlite::Connection::open_in_memory().expect("open");
    migrate_all(&mut connection, &LEDGERS).expect("migrate");
    connection.execute_batch(LEFT_OVER).expect("entry");
    connection.execute_batch(damage).expect("damage");
    let connection = SharedConnection::new(connection);
    let tree = TreeQuery::new(Arc::new(HierarchyRepository::new(
        connection.handle(),
        AgentPlaces::new(),
    )));
    let store = Arc::new(MemoryRepository::new(connection.handle()));
    let log = open_log(&config).expect("log");
    let view = PersonView::new(store.clone(), MemoryLock::default(), Arc::new(NoRedaction));
    let meaning = MeaningEntries::new(
        store.clone(),
        Arc::new(MeaningRepository::new(connection.handle())),
        MemoryLock::default(),
        Arc::new(NoRedaction),
    );
    let scopes = MemoryScopes::new(
        (
            DeleteScopes::new(store.clone(), MemoryLock::default()),
            Arc::new(meaning),
        ),
        Arc::new(tree),
        Arc::new(ProjectRepository::new(connection)),
        MemoryNews::new(Arc::new(view), EventHub::new(), log.clone()),
        log,
    );
    scopes.sweep();
    scopes
        .deletes()
        .count(&[Scope::team("gone")])
        .expect("count")
}

#[test]
fn a_sweep_removes_nothing_when_it_cannot_read_which_scopes_exist() {
    assert_eq!(left_after_sweep(""), 0);
    let unreadable = "PRAGMA foreign_keys = OFF; ALTER TABLE agent_projects RENAME TO away";
    assert_eq!(left_after_sweep(unreadable), 1);
}
