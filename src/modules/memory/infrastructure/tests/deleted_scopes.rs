// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What keeps a write out while a project or a team goes (0100/FR-007).

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kernel::Timestamp;
use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::{
    AddRequest, DeleteFault, DeleteScopes, MemoryLock, QUESTION_LIMIT, SaveEntry,
};
use memory_domain::{Author, AuthorKind, ContentDraft, Scope, ScopeKind, WriteWay};
use memory_infrastructure::persistence::{MemoryRepository, SCRIPTS};
use rusqlite::Connection;

struct Memory {
    save: SaveEntry,
    deletes: DeleteScopes,
}

impl Memory {
    fn new() -> Self {
        Self::under(MemoryLock::default())
    }

    fn under(lock: MemoryLock) -> Self {
        let connection = Connection::open_in_memory().expect("open");
        for script in SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
        let store = Arc::new(MemoryRepository::new(Arc::new(Mutex::new(connection))));
        Self {
            save: SaveEntry::new(store.clone(), lock.clone()),
            deletes: DeleteScopes::new(store, lock),
        }
    }

    fn add(
        &self,
        scope: &Scope,
        title: &str,
        kind: AuthorKind,
        at: i64,
    ) -> Result<(), MemoryApplicationError> {
        let request = AddRequest {
            scope: scope.clone(),
            draft: ContentDraft {
                title: title.to_owned(),
                text: "text".to_owned(),
                kind: "fact".to_owned(),
                source: None,
            },
            author: Author {
                kind,
                agent_id: None,
                name: "Writer".to_owned(),
            },
            way: WriteWay::AtOnce,
            at: Timestamp::from_unix_millis(at),
        };
        self.save.add(request).map(|_| ())
    }

    fn count(&self, scope: &Scope) -> usize {
        self.deletes
            .count(std::slice::from_ref(scope))
            .expect("count")
    }
}

const CLOSED: Result<(), MemoryApplicationError> =
    Err(MemoryApplicationError::ScopeClosed(ScopeKind::Team));

#[test]
fn a_question_keeps_agents_out_for_five_minutes_and_never_the_person() {
    let start = Instant::now();
    let passed = Arc::new(Mutex::new(Duration::ZERO));
    let stopwatch = Arc::clone(&passed);
    let memory = Memory::under(MemoryLock::timed_by(move || {
        start + *stopwatch.lock().expect("stopwatch")
    }));
    let (web, ops) = (Scope::team("web"), Scope::team("ops"));
    let question = memory.deletes.ask(vec![web.clone()]).expect("question");
    assert_eq!(question.entry_count, 0);
    *passed.lock().expect("stopwatch") = QUESTION_LIMIT - Duration::from_millis(1);
    // The clock of the computer went back a day, which changes nothing.
    let day_before = -24 * 60 * 60 * 1_000;
    assert_eq!(memory.add(&web, "a", AuthorKind::Agent, day_before), CLOSED);
    assert_eq!(memory.add(&web, "b", AuthorKind::Person, 1), Ok(()));
    assert_eq!(memory.add(&ops, "a", AuthorKind::Agent, 1), Ok(()));
    *passed.lock().expect("stopwatch") = QUESTION_LIMIT;
    assert_eq!(memory.add(&web, "a", AuthorKind::Agent, day_before), Ok(()));
}

#[test]
fn a_running_delete_keeps_everyone_out_and_takes_only_what_is_gone() {
    let memory = Memory::new();
    let (web, ops) = (Scope::team("web"), Scope::team("ops"));
    for scope in [&web, &ops] {
        memory.add(scope, "a", AuthorKind::Agent, 0).expect("added");
    }
    let both = [web.clone(), ops.clone()];
    assert_eq!(
        memory.deletes.begin(&both, 1),
        Err(DeleteFault::CountChanged { current: 2 })
    );
    assert_eq!(memory.add(&web, "b", AuthorKind::Person, 1), Ok(()));
    memory.deletes.begin(&both, 3).expect("begun");
    assert_eq!(memory.add(&web, "c", AuthorKind::Person, 1), CLOSED);
    memory
        .deletes
        .end(&both, std::slice::from_ref(&web))
        .expect("ended");
    assert_eq!((memory.count(&web), memory.count(&ops)), (0, 1));
    assert_eq!(memory.add(&ops, "b", AuthorKind::Agent, 1), Ok(()));
}

#[test]
fn the_sweep_removes_the_entries_of_a_scope_that_does_not_exist() {
    let memory = Memory::new();
    let (web, ops) = (Scope::team("web"), Scope::team("ops"));
    for scope in [&web, &ops] {
        memory.add(scope, "a", AuthorKind::Agent, 0).expect("added");
    }
    let swept = memory.deletes.sweep(&HashSet::from([web.clone()]));
    assert_eq!(swept, Ok(1));
    assert_eq!((memory.count(&web), memory.count(&ops)), (1, 0));
}
