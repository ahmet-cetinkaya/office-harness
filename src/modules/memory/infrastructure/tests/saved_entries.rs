// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The rules of 0100/FR-006 and the caps of FR-007 on a real database file.

use std::path::Path;
use std::sync::{Arc, Mutex};

use kernel::Timestamp;
use memory_application::common::errors::{MemoryApplicationError, MemoryCap};
use memory_application::common::interfaces::{EntryStep, MemoryStore};
use memory_application::services::{AddRequest, MemoryLock, ReplaceRequest, SaveEntry, Saved};
use memory_domain::{
    ACTIVE_ENTRY_CAP, Author, AuthorKind, ContentDraft, EntryState, KEPT_ARCHIVED_CAP,
    KEPT_REJECTED_CAP, KEPT_VERSION_CAP, MemoryId, REPLACE_CAP, REPLACE_CAP_PERIOD_MS, Scope,
    WAITING_PROPOSAL_CAP_PER_AGENT, WAITING_PROPOSAL_CAP_PER_SCOPE, WriteWay,
};
use memory_infrastructure::persistence::{MemoryRepository, SCRIPTS};
use rusqlite::Connection;

const START: i64 = 1_800_000_000_000;

struct Memory {
    connection: Arc<Mutex<Connection>>,
    store: Arc<MemoryRepository>,
    save: SaveEntry,
}

impl Memory {
    fn new() -> Self {
        let connection = Connection::open_in_memory().expect("open");
        migrate(&connection);
        Self::over(connection)
    }

    fn over(connection: Connection) -> Self {
        let connection = Arc::new(Mutex::new(connection));
        let store = Arc::new(MemoryRepository::new(Arc::clone(&connection)));
        let save = SaveEntry::new(store.clone(), MemoryLock::default());
        Self {
            connection,
            store,
            save,
        }
    }

    fn execute(&self, statement: &str) {
        self.connection
            .lock()
            .expect("connection")
            .execute_batch(statement)
            .expect("statement");
    }

    fn set_state(
        &self,
        entry_id: MemoryId,
        state: EntryState,
        at: Timestamp,
    ) -> Result<(), MemoryApplicationError> {
        self.store.apply(&[EntryStep::SetState {
            entry_id,
            state,
            at,
        }])
    }

    fn add(&self, title: &str, author: &Author, way: WriteWay) -> Saved {
        self.try_add(title, author, way).expect("added")
    }

    fn try_add(
        &self,
        title: &str,
        author: &Author,
        way: WriteWay,
    ) -> Result<Saved, MemoryApplicationError> {
        self.save.add(AddRequest {
            scope: team(),
            draft: draft(title, "text"),
            author: author.clone(),
            way,
            at: at(0),
        })
    }

    /// Replaces the current version at `after` milliseconds.
    fn replace(
        &self,
        id: MemoryId,
        text: &str,
        author: &Author,
        after: i64,
    ) -> Result<Saved, MemoryApplicationError> {
        let entry = self.store.entry(id).expect("read").expect("entry");
        self.save.replace(ReplaceRequest {
            entry_id: id,
            version: entry.version,
            draft: draft(&entry.content.title, text),
            author: author.clone(),
            way: WriteWay::AtOnce,
            at: at(after),
        })
    }

    fn numbers(&self, id: MemoryId) -> Vec<u32> {
        let versions = self.store.versions(id).expect("versions");
        versions.iter().map(|version| version.number).collect()
    }

    fn state(&self, id: MemoryId) -> Option<EntryState> {
        self.store.entry(id).expect("read").map(|entry| entry.state)
    }
}

fn migrate(connection: &Connection) {
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
}

fn at(after: i64) -> Timestamp {
    Timestamp::from_unix_millis(START + after)
}

fn team() -> Scope {
    Scope::team("team-1")
}

fn draft(title: &str, text: &str) -> ContentDraft {
    ContentDraft {
        title: title.to_owned(),
        text: text.to_owned(),
        kind: "fact".to_owned(),
        source: Some("docs/testing.md".to_owned()),
    }
}

fn agent(id: &str) -> Author {
    Author {
        kind: AuthorKind::Agent,
        agent_id: Some(id.to_owned()),
        name: format!("Agent {id}"),
    }
}

fn person() -> Author {
    Author {
        kind: AuthorKind::Person,
        agent_id: None,
        name: "You".to_owned(),
    }
}

#[test]
fn an_entry_its_versions_and_its_proposals_are_there_after_a_restart() {
    let folder = tempfile::tempdir().expect("folder");
    let path: &Path = &folder.path().join("office.db");
    let connection = Connection::open(path).expect("open");
    migrate(&connection);
    let before = Memory::over(connection);
    let added = before.add("Port", &person(), WriteWay::AtOnce);
    before
        .replace(added.entry_id, "4100", &person(), 1)
        .expect("replaced");
    let proposed = before
        .replace(added.entry_id, "4200", &agent("a"), 2)
        .expect("proposed");
    assert_eq!(
        (proposed.version, proposed.way),
        (2, WriteWay::ForThePerson)
    );
    let entry = before.store.entry(added.entry_id).expect("read");
    let versions = before.store.versions(added.entry_id).expect("versions");
    let proposals = before.store.proposals(added.entry_id).expect("proposals");
    drop(before);

    let after = Memory::over(Connection::open(path).expect("open again"));
    assert_eq!(after.store.entry(added.entry_id).expect("read"), entry);
    assert_eq!(
        after.store.versions(added.entry_id).expect("versions"),
        versions
    );
    assert_eq!(
        after.store.proposals(added.entry_id).expect("proposals"),
        proposals
    );
    assert_eq!(versions.len(), 2);
    assert_eq!(proposals[0].content.text, "4200");
    assert_eq!(proposals[0].base_version, 2);
}

#[test]
fn a_title_is_active_once_in_a_scope_ignoring_case() {
    let memory = Memory::new();
    let first = memory.add("Übung", &agent("a"), WriteWay::AtOnce);
    let taken = MemoryApplicationError::TitleTaken {
        entry_id: first.entry_id,
    };
    assert_eq!(
        memory.try_add("ÜBUNG", &agent("b"), WriteWay::AtOnce),
        Err(taken)
    );
    memory
        .set_state(first.entry_id, EntryState::Archived, at(1))
        .expect("archive");
    memory.add("ÜBUNG", &agent("b"), WriteWay::AtOnce);
}

#[test]
fn two_adds_of_one_title_at_the_same_moment_keep_one() {
    let memory = Memory::new();
    let kept = std::thread::scope(|scope| {
        let adds: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    memory
                        .try_add("Port", &agent("a"), WriteWay::AtOnce)
                        .is_ok()
                })
            })
            .collect();
        adds.into_iter()
            .map(|add| add.join().expect("add"))
            .filter(|is_kept| *is_kept)
            .count()
    });
    assert_eq!(kept, 1);
    assert_eq!(memory.store.active_count(&team()), Ok(1));
}

#[test]
fn a_replace_needs_the_current_version_of_an_active_entry() {
    let memory = Memory::new();
    let id = memory.add("Port", &agent("a"), WriteWay::AtOnce).entry_id;
    let same = memory
        .replace(id, "text", &agent("b"), 1)
        .expect("same content");
    assert_eq!((same.version, same.is_changed), (1, false));
    memory
        .replace(id, "4100", &agent("b"), 1)
        .expect("replaced");

    let stale = ReplaceRequest {
        entry_id: id,
        version: 1,
        draft: draft("Port", "4200"),
        author: agent("a"),
        way: WriteWay::AtOnce,
        at: at(2),
    };
    let changed = MemoryApplicationError::VersionChanged { current: 2 };
    assert_eq!(memory.save.replace(stale), Err(changed));

    memory
        .set_state(id, EntryState::Archived, at(3))
        .expect("archive");
    let refused = memory.replace(id, "4300", &agent("a"), 4);
    assert_eq!(refused, Err(MemoryApplicationError::NotActive));
}

#[test]
fn what_the_person_wrote_or_pinned_changes_only_with_the_person() {
    let memory = Memory::new();
    let written = memory.add("Port", &person(), WriteWay::AtOnce).entry_id;
    let pinned = memory.add("Branch", &agent("a"), WriteWay::AtOnce).entry_id;
    memory.execute(&format!(
        "UPDATE memory_entries SET pinned_at = {START} WHERE id = '{pinned}'"
    ));
    for id in [written, pinned] {
        let saved = memory
            .replace(id, "other", &agent("a"), 1)
            .expect("proposed");
        assert_eq!(saved.way, WriteWay::ForThePerson);
        assert_eq!(memory.numbers(id), [1]);
        let saved = memory.replace(id, "mine", &person(), 2).expect("replaced");
        assert_eq!((saved.way, saved.version), (WriteWay::AtOnce, 2));
    }
}

#[test]
fn a_scope_has_at_most_200_active_entries() {
    let memory = Memory::new();
    for number in 0..ACTIVE_ENTRY_CAP {
        memory.add(&format!("entry {number}"), &agent("a"), WriteWay::AtOnce);
    }
    assert_eq!(
        memory.try_add("one more", &agent("a"), WriteWay::AtOnce),
        Err(MemoryCap::ActiveEntries.into())
    );
}

#[test]
fn agents_replace_an_entry_at_most_10_times_in_24_hours() {
    let memory = Memory::new();
    let id = memory.add("Port", &agent("a"), WriteWay::AtOnce).entry_id;
    for number in 0..REPLACE_CAP {
        memory
            .replace(id, &number.to_string(), &agent("a"), 0)
            .expect("replaced");
    }
    let before_the_end = memory.replace(id, "more", &agent("b"), REPLACE_CAP_PERIOD_MS - 1);
    assert_eq!(before_the_end, Err(MemoryCap::Replaces.into()));
    let after_the_end = memory.replace(id, "more", &agent("b"), REPLACE_CAP_PERIOD_MS);
    assert!(after_the_end.is_ok());
}

#[test]
fn proposals_have_a_cap_for_an_agent_and_for_a_scope() {
    let memory = Memory::new();
    let agents = WAITING_PROPOSAL_CAP_PER_SCOPE / WAITING_PROPOSAL_CAP_PER_AGENT;
    let entry = memory.add("Port", &person(), WriteWay::AtOnce).entry_id;
    for number in 0..agents {
        let author = agent(&number.to_string());
        for proposal in 1..WAITING_PROPOSAL_CAP_PER_AGENT {
            let title = format!("{number} {proposal}");
            memory.add(&title, &author, WriteWay::ForThePerson);
        }
        memory
            .replace(entry, "other", &author, 1)
            .expect("the 20th");
        assert_eq!(
            memory.try_add("one more", &author, WriteWay::ForThePerson),
            Err(MemoryCap::ProposalsOfAgent.into())
        );
    }
    assert_eq!(
        memory.try_add("one more", &agent("new"), WriteWay::ForThePerson),
        Err(MemoryCap::ProposalsOfScope.into())
    );
}

#[test]
fn an_entry_keeps_its_50_newest_versions_and_the_latest_word_of_the_person() {
    let memory = Memory::new();
    let id = memory.add("Port", &agent("a"), WriteWay::AtOnce).entry_id;
    memory
        .replace(id, "of the person", &person(), 0)
        .expect("replaced");
    // An undo can bring an entry back to agents; here the store is told so.
    memory.execute("UPDATE memory_entries SET has_person_word = 0");
    for number in 0..=KEPT_VERSION_CAP {
        let days = i64::try_from(number).expect("number") + 1;
        let text = number.to_string();
        memory
            .replace(id, &text, &agent("a"), days * REPLACE_CAP_PERIOD_MS)
            .expect("replaced");
    }
    let numbers = memory.numbers(id);
    assert_eq!(numbers.len(), KEPT_VERSION_CAP + 1);
    assert_eq!((numbers[0], numbers[KEPT_VERSION_CAP - 1]), (53, 4));
    assert_eq!(numbers[KEPT_VERSION_CAP], 2, "the word of the person");
}

#[test]
fn archived_and_rejected_items_are_capped_apart_and_the_oldest_go_first() {
    let memory = Memory::new();
    let anchor = memory.add("anchor", &person(), WriteWay::AtOnce).entry_id;
    memory
        .replace(anchor, "other", &agent("a"), 0)
        .expect("proposed");
    let proposal = memory.store.proposals(anchor).expect("proposals")[0].id;
    memory
        .store
        .apply(&[EntryStep::RejectProposal {
            id: proposal,
            at: at(0),
        }])
        .expect("reject");

    let mut archived = Vec::new();
    let mut rejected = Vec::new();
    for number in 1..=KEPT_ARCHIVED_CAP.max(KEPT_REJECTED_CAP) {
        let time = at(i64::try_from(number).expect("number"));
        let entry = memory.add(&format!("a {number}"), &agent("a"), WriteWay::AtOnce);
        memory
            .set_state(entry.entry_id, EntryState::Archived, time)
            .expect("archive");
        archived.push(entry.entry_id);
        let entry = memory.add(&format!("r {number}"), &agent("a"), WriteWay::ForThePerson);
        memory
            .set_state(entry.entry_id, EntryState::Rejected, time)
            .expect("reject");
        rejected.push(entry.entry_id);
    }
    assert_eq!(
        memory.store.proposals(anchor),
        Ok(Vec::new()),
        "the oldest rejected item"
    );
    assert_eq!(memory.state(rejected[0]), Some(EntryState::Rejected));
    assert_eq!(memory.state(archived[0]), Some(EntryState::Archived));

    memory
        .set_state(anchor, EntryState::Archived, at(10_000))
        .expect("archive");
    assert_eq!(memory.state(archived[0]), None);
    assert_eq!(memory.state(archived[1]), Some(EntryState::Archived));
    assert_eq!(memory.state(rejected[0]), Some(EntryState::Rejected));
}

#[test]
fn a_write_that_stops_leaves_nothing() {
    let memory = Memory::new();
    let id = memory.add("Port", &agent("a"), WriteWay::AtOnce).entry_id;
    memory.execute(
        "CREATE TRIGGER stop BEFORE INSERT ON memory_versions \
         BEGIN SELECT RAISE(ABORT, 'stopped'); END",
    );
    assert!(
        memory
            .try_add("Branch", &agent("a"), WriteWay::AtOnce)
            .is_err()
    );
    assert!(memory.replace(id, "4100", &agent("a"), 1).is_err());
    assert_eq!(memory.store.active_count(&team()), Ok(1));
    let entry = memory.store.entry(id).expect("read").expect("entry");
    assert_eq!((entry.version, entry.content.text.as_str()), (1, "text"));
}
