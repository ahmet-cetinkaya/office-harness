// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The changes and decisions of the person (0101/FR-002, FR-003) on a real
//! database.

use std::sync::{Arc, Mutex};

use kernel::{NoRedaction, Timestamp};
use memory_application::common::errors::{MemoryApplicationError, MemoryCap};
use memory_application::common::interfaces::MemoryStore;
use memory_application::services::{
    AddRequest, Decision, DeleteScopes, EntryAtVersion, EntryView, MemoryLock, PersonChanges,
    PersonView, RemovalRequest, ReplaceRequest, SaveEntry, Saved,
};
use memory_domain::{
    ACTIVE_ENTRY_CAP, Author, AuthorKind, ContentDraft, EntryState, MemoryField, MemoryId,
    MemoryRule, REASON_MAX_CHARS, Scope, ScopeKind, ScopeNews, WriteWay,
};
use memory_infrastructure::persistence::{MemoryRepository, SCRIPTS};
use rusqlite::Connection;

struct Memory {
    store: Arc<MemoryRepository>,
    save: SaveEntry,
    changes: PersonChanges,
    deletes: DeleteScopes,
    view: PersonView,
}

impl Memory {
    fn new() -> Self {
        let connection = Connection::open_in_memory().expect("open");
        connection
            .execute_batch("PRAGMA foreign_keys = ON")
            .expect("foreign keys");
        for script in SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
        let store = Arc::new(MemoryRepository::new(Arc::new(Mutex::new(connection))));
        let lock = MemoryLock::default();
        Self {
            save: SaveEntry::new(store.clone(), lock.clone()),
            changes: PersonChanges::new(store.clone(), lock.clone()),
            deletes: DeleteScopes::new(store.clone(), lock.clone()),
            view: PersonView::new(store.clone(), lock, Arc::new(NoRedaction)),
            store,
        }
    }

    fn add(&self, title: &str, author: Author, way: WriteWay) -> MemoryId {
        let request = AddRequest {
            scope: team(),
            draft: draft(title, "text"),
            author,
            way,
            at: at(1),
        };
        self.save.add(request).expect("added").entry_id
    }

    /// A write of an agent to version 1.
    fn replace(&self, id: MemoryId, title: &str, text: &str, way: WriteWay) {
        let request = ReplaceRequest {
            entry_id: id,
            version: 1,
            draft: draft(title, text),
            author: agent(),
            way,
            at: at(2),
        };
        self.save.replace(request).expect("replaced");
    }

    /// A proposed change of version 1, and its id.
    fn propose(&self, id: MemoryId, title: &str, text: &str) -> MemoryId {
        self.replace(id, title, text, WriteWay::ForThePerson);
        self.store.proposals(id).expect("proposals")[0].id
    }

    /// A proposed removal of version 1, and its id.
    fn propose_removal(&self, id: MemoryId, reason: &str) -> MemoryId {
        self.try_removal(id, 1, reason).expect("proposed");
        self.store.proposals(id).expect("proposals")[0].id
    }

    fn try_removal(
        &self,
        entry_id: MemoryId,
        version: u32,
        reason: &str,
    ) -> Result<Saved, MemoryApplicationError> {
        self.save.propose_removal(RemovalRequest {
            entry_id,
            version,
            reason: reason.to_owned(),
            author: agent(),
            at: at(2),
        })
    }

    fn decide(
        &self,
        item: MemoryId,
        version: u32,
        decision: &Decision,
    ) -> Result<(u32, EntryState), MemoryApplicationError> {
        self.changes
            .decide(item, version, decision, at(3))
            .map(|entry| (entry.version, entry.state))
    }

    fn entry(&self, id: MemoryId) -> EntryView {
        self.view.entry(id).expect("entry")
    }

    /// Number, text, and whether the person stands behind it, newest first.
    fn versions(&self, id: MemoryId) -> Vec<(u32, String, AuthorKind, bool)> {
        self.entry(id)
            .versions
            .into_iter()
            .map(|version| {
                (
                    version.number,
                    version.content.text,
                    version.author.kind,
                    version.has_person_word,
                )
            })
            .collect()
    }

    fn news(&self) -> ScopeNews {
        self.view.news(&team()).expect("news")
    }
}

fn team() -> Scope {
    Scope::team("web")
}

fn agent() -> Author {
    Author {
        kind: AuthorKind::Agent,
        agent_id: Some("a".to_owned()),
        name: "Ada".to_owned(),
    }
}

fn draft(title: &str, text: &str) -> ContentDraft {
    ContentDraft {
        title: title.to_owned(),
        text: text.to_owned(),
        kind: "fact".to_owned(),
        source: None,
    }
}

fn at(time: i64) -> Timestamp {
    Timestamp::from_unix_millis(time)
}

fn shown(id: MemoryId, version: u32) -> EntryAtVersion {
    EntryAtVersion { id, version }
}

fn edited(title: &str, text: &str) -> Decision {
    Decision::ApproveEdited(draft(title, text))
}

#[test]
fn an_approved_entry_is_active_with_the_word_of_the_person_and_not_new() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::ForThePerson);
    assert_eq!(memory.news().waiting, 1);

    let approved = memory.decide(id, 1, &Decision::Approve);

    assert_eq!(approved, Ok((1, EntryState::Active)));
    let versions = [(1, "text".to_owned(), AuthorKind::Agent, true)];
    assert_eq!(memory.versions(id), versions);
    assert!(memory.news().is_quiet());
    let again = memory.decide(id, 1, &Decision::Reject);
    assert_eq!(again, Err(MemoryApplicationError::NotWaiting));
}

#[test]
fn an_entry_approved_after_an_edit_keeps_both_versions() {
    let memory = Memory::new();
    let taken = memory.add("Port", Author::person(), WriteWay::AtOnce);
    let id = memory.add("Branch", agent(), WriteWay::ForThePerson);
    // The title is taken only since the proposal.
    let renamed = ReplaceRequest {
        entry_id: taken,
        version: 1,
        draft: draft("Branch", "text"),
        author: Author::person(),
        way: WriteWay::AtOnce,
        at: at(2),
    };
    memory.save.replace(renamed).expect("renamed");
    assert_eq!(
        memory.decide(id, 1, &Decision::Approve),
        Err(MemoryApplicationError::TitleTaken { entry_id: taken })
    );

    let approved = memory.decide(id, 1, &edited("Branches", "better"));

    assert_eq!(approved, Ok((2, EntryState::Active)));
    let versions = [
        (2, "better".to_owned(), AuthorKind::Person, true),
        (1, "text".to_owned(), AuthorKind::Agent, false),
    ];
    assert_eq!(memory.versions(id), versions);
}

#[test]
fn a_change_is_approved_only_for_the_version_that_the_agent_read() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    let first = memory.propose(id, "Port", "4100");
    let second = memory.propose(id, "Port", "4200");

    assert_eq!(
        memory.decide(first, 1, &Decision::Approve),
        Ok((2, EntryState::Active))
    );
    assert_eq!(
        memory.decide(second, 1, &Decision::Approve),
        Err(MemoryApplicationError::VersionChanged { current: 2 })
    );
    assert_eq!(
        memory.decide(second, 2, &Decision::Approve),
        Err(MemoryApplicationError::ProposalOutdated)
    );
    assert_eq!(
        memory.decide(second, 2, &edited("Port", "4300")),
        Ok((4, EntryState::Active))
    );

    let versions = [
        (4, "4300".to_owned(), AuthorKind::Person, true),
        (3, "4200".to_owned(), AuthorKind::Agent, false),
        (2, "4100".to_owned(), AuthorKind::Agent, true),
        (1, "text".to_owned(), AuthorKind::Agent, false),
    ];
    assert_eq!(memory.versions(id), versions);
    assert_eq!(memory.entry(id).proposals, Vec::new());
    let gone = memory.decide(first, 4, &Decision::Approve);
    assert_eq!(gone, Err(MemoryApplicationError::NotWaiting));
}

/// The edit says that the person saw the entry of now, also with the words of
/// the agent.
#[test]
fn an_outdated_change_is_approved_with_its_own_words_as_an_edit() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    let proposal = memory.propose(id, "Port", "4100");
    memory.replace(id, "Port", "4000", WriteWay::AtOnce);

    assert_eq!(
        memory.decide(proposal, 2, &edited("Port", "4100")),
        Ok((4, EntryState::Active))
    );
    let newest = memory.versions(id).remove(0);
    assert_eq!(newest, (4, "4100".to_owned(), AuthorKind::Person, true));
}

/// Another active entry has the title that the agent proposed, and the person
/// gives the entry another one.
#[test]
fn a_proposed_title_that_is_taken_stays_in_the_history() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    let proposal = memory.propose(id, "Test port", "4100");
    let taken = memory.add("Test port", agent(), WriteWay::AtOnce);

    assert_eq!(
        memory.decide(proposal, 1, &Decision::Approve),
        Err(MemoryApplicationError::TitleTaken { entry_id: taken })
    );
    assert_eq!(
        memory.decide(proposal, 1, &edited("Port", "4100")),
        Ok((3, EntryState::Active))
    );
    assert_eq!(memory.entry(id).versions[1].content.title, "Test port");
}

#[test]
fn a_rejected_proposal_changes_no_entry_and_stays_as_rejected() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    let proposal = memory.propose(id, "Port", "4100");
    let whole = memory.add("Rule", agent(), WriteWay::ForThePerson);

    assert_eq!(
        memory.decide(proposal, 1, &Decision::Reject),
        Ok((1, EntryState::Active))
    );
    assert_eq!(
        memory.decide(whole, 1, &Decision::Reject),
        Ok((1, EntryState::Rejected))
    );

    assert_eq!(memory.entry(id).entry.content.text, "text");
    assert!(memory.entry(id).proposals[0].is_rejected);
    assert_eq!(memory.news().waiting, 0);
    let again = memory.decide(proposal, 1, &Decision::Approve);
    assert_eq!(again, Err(MemoryApplicationError::NotWaiting));
}

#[test]
fn an_archive_ends_the_pin_and_rejects_what_waits_and_a_restore_brings_the_entry_back() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    memory.propose(id, "Port", "4100");
    memory.changes.pin(shown(id, 1), at(5)).expect("pinned");
    // A second pin keeps the first time.
    memory.changes.pin(shown(id, 1), at(9)).expect("pinned");
    assert_eq!(memory.entry(id).entry.pinned_at, Some(at(5)));

    memory
        .changes
        .archive(shown(id, 1), at(6))
        .expect("archived");

    let archived = memory.entry(id);
    assert_eq!(archived.entry.state, EntryState::Archived);
    assert_eq!(archived.entry.pinned_at, None);
    assert!(archived.proposals[0].is_rejected);
    for refused in [
        memory.changes.pin(shown(id, 1), at(7)),
        memory.changes.confirm(shown(id, 1), at(7)),
        memory.changes.archive(shown(id, 1), at(7)),
    ] {
        assert_eq!(refused, Err(MemoryApplicationError::NotActive));
    }

    memory.changes.restore(shown(id, 1), at(8)).expect("active");
    assert_eq!(memory.entry(id).entry.state, EntryState::Active);
    assert!(memory.news().is_quiet(), "the person brought it back");
    let again = memory.changes.restore(shown(id, 1), at(9));
    assert_eq!(again, Err(MemoryApplicationError::NotRestorable));
}

#[test]
fn a_full_memory_takes_no_entry_back() {
    let memory = Memory::new();
    let archived = memory.add("Port", agent(), WriteWay::AtOnce);
    memory
        .changes
        .archive(shown(archived, 1), at(2))
        .expect("archived");
    let proposed = memory.add("Rule", agent(), WriteWay::ForThePerson);
    for number in 0..ACTIVE_ENTRY_CAP {
        memory.add(&format!("{number}"), Author::person(), WriteWay::AtOnce);
    }

    let full = || Err(MemoryCap::ActiveEntries.into());
    assert_eq!(memory.changes.restore(shown(archived, 1), at(3)), full());
    assert_eq!(
        memory.decide(proposed, 1, &Decision::Approve),
        Err(MemoryCap::ActiveEntries.into())
    );
}

#[test]
fn a_deleted_entry_takes_its_history_along_and_moves_the_revision() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    memory.propose(id, "Port", "4100");
    let before = memory.news().revision;

    let old = memory.changes.delete(shown(id, 2));
    assert_eq!(
        old,
        Err(MemoryApplicationError::VersionChanged { current: 1 })
    );
    memory.changes.delete(shown(id, 1)).expect("deleted");

    assert_eq!(memory.view.entry(id), Err(MemoryApplicationError::NotFound));
    assert_eq!(memory.store.versions(id), Ok(Vec::new()));
    assert_eq!(memory.store.proposals(id), Ok(Vec::new()));
    assert!(memory.news().revision > before);
}

/// An open question about a delete keeps only the agents out, and a running
/// delete keeps the person out too.
#[test]
fn a_running_delete_of_the_scope_refuses_the_person() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    memory.deletes.ask(vec![team()]).expect("question");
    memory.changes.pin(shown(id, 1), at(2)).expect("pinned");

    memory.deletes.begin(&[team()], 1).expect("begun");

    let closed = MemoryApplicationError::ScopeClosed(ScopeKind::Team);
    let refused = memory.changes.archive(shown(id, 1), at(3));
    assert_eq!(refused, Err(closed));
}

/// US2/S4: also in the own team of the agent the entry stays until the person
/// approves, and is archived then.
#[test]
fn an_approved_removal_archives_the_entry_and_a_rejected_one_changes_nothing() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    let first = memory.propose_removal(id, " It is wrong. ");
    let shown_removal = &memory.entry(id).proposals[0];
    assert_eq!(
        shown_removal.removal_reason.as_deref(),
        Some("It is wrong.")
    );
    assert_eq!(shown_removal.content.title, "Port");
    assert_eq!(memory.entry(id).entry.state, EntryState::Active);
    assert_eq!(memory.news().waiting, 1);

    assert_eq!(
        memory.decide(first, 1, &edited("Port", "x")),
        Err(MemoryApplicationError::NothingToEdit)
    );
    assert_eq!(
        memory.decide(first, 1, &Decision::Reject),
        Ok((1, EntryState::Active))
    );
    // Only a waiting one keeps a second one out.
    let second = memory.propose_removal(id, "Still wrong.");
    let change = memory.propose(id, "Port", "4100");
    assert_eq!(
        memory.decide(second, 1, &Decision::Approve),
        Ok((1, EntryState::Archived))
    );
    assert_eq!(memory.news().waiting, 0);
    let late = memory.decide(change, 1, &Decision::Approve);
    assert_eq!(late, Err(MemoryApplicationError::NotWaiting));
}

#[test]
fn a_removal_keeps_the_rules_of_a_write() {
    let memory = Memory::new();
    let id = memory.add("Port", agent(), WriteWay::AtOnce);
    let long = "r".repeat(REASON_MAX_CHARS + 1);
    let field = MemoryField::Reason;
    for (reason, rule) in [
        (" ", MemoryRule::Empty(field)),
        ("a\nb", MemoryRule::ControlCharacter(field)),
        ("a\u{200b}b", MemoryRule::InvisibleCharacter(field)),
        (
            long.as_str(),
            MemoryRule::TooLong {
                field,
                max: REASON_MAX_CHARS,
            },
        ),
    ] {
        assert_eq!(memory.try_removal(id, 1, reason), Err(rule.into()));
    }
    let changed = MemoryApplicationError::VersionChanged { current: 1 };
    assert_eq!(memory.try_removal(id, 2, "old"), Err(changed));
    assert_eq!(memory.entry(id).proposals, Vec::new());

    let removal = memory.propose_removal(id, "old");
    let again = memory.try_removal(id, 1, "old");
    assert_eq!(again, Err(MemoryApplicationError::RemovalWaits));
    memory.replace(id, "Port", "4100", WriteWay::AtOnce);
    assert_eq!(
        memory.decide(removal, 2, &Decision::Approve),
        Err(MemoryApplicationError::ProposalOutdated)
    );
}
