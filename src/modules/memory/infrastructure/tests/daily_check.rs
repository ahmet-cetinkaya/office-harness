// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The daily check of a memory (0101/FR-008, SC-007) on a real database.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kernel::Timestamp;
use memory_application::common::interfaces::{CheckResult, EntryStep, MemoryStore};
use memory_application::services::{
    AddRequest, CheckScopes, MemoryLock, ReplaceRequest, SaveEntry, SourceFolder, SourceLook,
};
use memory_domain::{
    ACTIVE_ENTRY_CAP, Author, ContentDraft, EntryState, Flag, FlagReason, MemoryId,
    SIMILAR_TITLE_CAP, Scope, WriteWay,
};
use memory_infrastructure::persistence::{MemoryRepository, SCRIPTS};
use rusqlite::Connection;

const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

struct Memory {
    store: Arc<MemoryRepository>,
    save: SaveEntry,
    checks: CheckScopes,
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
            checks: CheckScopes::new(store.clone(), lock),
            store,
        }
    }

    fn add(&self, title: &str, source: Option<&str>, day: i64) -> MemoryId {
        let request = AddRequest {
            scope: team(),
            draft: draft(title, source),
            author: Author::person(),
            way: WriteWay::AtOnce,
            at: on(day),
        };
        self.save.add(request).expect("added").entry_id
    }

    fn replace(&self, id: MemoryId, title: &str, source: Option<&str>, day: i64) {
        let version = self.store.entry(id).expect("read").expect("entry").version;
        let request = ReplaceRequest {
            entry_id: id,
            version,
            draft: draft(title, source),
            author: Author::person(),
            way: WriteWay::AtOnce,
            at: on(day),
        };
        self.save.replace(request).expect("replaced");
    }

    /// A look at the saved sources and a check while these files are there.
    fn check(&self, files: &[&str], day: i64) -> Vec<(MemoryId, FlagReason)> {
        let look = |source: &str| {
            if files.contains(&source) {
                SourceLook::File
            } else {
                SourceLook::Missing
            }
        };
        for unseen in self.checks.unseen_sources().expect("unseen") {
            self.checks
                .keep_look(&unseen, look(&unseen.source))
                .expect("kept");
        }
        self.check_in(&SourceFolder::Present(&look), day)
    }

    fn check_in(&self, folder: &SourceFolder<'_>, day: i64) -> Vec<(MemoryId, FlagReason)> {
        let kept = self.checks.check(&team(), folder, on(day)).expect("check");
        assert!(kept);
        self.flags()
    }

    fn flags(&self) -> Vec<(MemoryId, FlagReason)> {
        let flags = self.store.flags_in(&team()).expect("flags");
        flags
            .into_iter()
            .map(|flag| (flag.entry_id, flag.reason))
            .collect()
    }
}

fn team() -> Scope {
    Scope::team("web")
}

fn draft(title: &str, source: Option<&str>) -> ContentDraft {
    ContentDraft {
        title: title.to_owned(),
        text: "text".to_owned(),
        kind: "fact".to_owned(),
        source: source.map(str::to_owned),
    }
}

fn on(day: i64) -> Timestamp {
    Timestamp::from_unix_millis(day * DAY_MS)
}

#[test]
fn similar_titles_are_flagged_until_one_of_them_changes() {
    let memory = Memory::new();
    let first = memory.add("The port of the tests", None, 1);
    let second = memory.add("The ports of the tests", None, 1);
    memory.add("The branch of a release", None, 1);
    let both = [
        (first, FlagReason::SimilarTitle),
        (second, FlagReason::SimilarTitle),
    ];

    let mut found = memory.check(&[], 2);
    found.sort_by_key(|(id, _)| *id != first);
    assert_eq!(found, both);
    memory.check(&[], 3);
    let flags = memory.store.flags_of(first).expect("flags");
    assert_eq!(flags[0].found_at, on(2), "it was there since then");
    assert_eq!(flags[0].other_entry_id, Some(second));

    memory.replace(second, "The PORTS of the tests", None, 3);
    assert_eq!(memory.flags().len(), 2, "still similar");
    memory.replace(second, "Where the server listens", None, 3);
    assert_eq!(memory.flags(), Vec::new());
}

#[test]
fn an_unread_entry_is_flagged_until_somebody_reads_or_confirms_it() {
    let memory = Memory::new();
    let id = memory.add("Port", None, 0);
    let not_read = vec![(id, FlagReason::NotRead)];
    assert_eq!(memory.check(&[], 89), Vec::new());

    assert_eq!(memory.check(&[], 90), not_read);
    assert!(memory.store.mark_read(id, on(90)).expect("read"));
    assert_eq!(memory.flags(), Vec::new());
    assert!(!memory.store.mark_read(id, on(91)).expect("read"));
    assert_eq!(memory.check(&[], 180), Vec::new());

    assert_eq!(memory.check(&[], 181), not_read);
    let confirm = EntryStep::Confirm {
        entry_id: id,
        at: on(181),
    };
    memory.store.apply(&[confirm]).expect("confirmed");
    assert_eq!(memory.flags(), Vec::new());
    assert_eq!(memory.check(&[], 270), Vec::new());
}

#[test]
fn a_source_is_gone_only_when_it_was_a_file_before() {
    let memory = Memory::new();
    let file = memory.add("Port", Some("docs/port.md"), 1);
    memory.add("Commit", Some("945cbbd"), 1);
    memory.add("Address", Some("https://example.com/a"), 1);
    assert_eq!(memory.check(&["docs/port.md"], 2), Vec::new());

    let gone = vec![(file, FlagReason::SourceGone)];
    assert_eq!(memory.check(&[], 3), gone);
    // A check without the folder knows nothing new.
    assert_eq!(memory.check_in(&SourceFolder::Missing, 4), gone);
    let state = memory.store.check_state(&team()).expect("state");
    assert!(!state.has_checked_sources);
    assert_eq!(state.last_check_at, Some(on(4)));

    assert_eq!(memory.check(&["docs/port.md"], 5), Vec::new());
    memory.check(&[], 6);
    memory.replace(file, "Port", Some("docs/new.md"), 6);
    assert_eq!(memory.flags(), Vec::new());
    assert_eq!(memory.check(&[], 7), Vec::new(), "never seen");
    assert_eq!(memory.check(&["docs/new.md"], 8), Vec::new());
    assert_eq!(memory.check(&[], 9), gone, "a check saw it");
}

/// A value that becomes a secret changes the path, not the file.
#[test]
fn a_replaced_value_in_a_source_is_no_missing_file() {
    let memory = Memory::new();
    memory.add("Port", Some("docs/port.md"), 1);
    assert_eq!(memory.check(&["docs/port.md"], 2), Vec::new());
    memory
        .store
        .replace_values(&|text| text.replace("port.md", "[secret]"))
        .expect("replaced");
    assert_eq!(memory.check(&["docs/port.md"], 3), Vec::new());
}

#[test]
fn an_archive_and_a_delete_take_the_flags_along() {
    let memory = Memory::new();
    let first = memory.add("The port of the tests", None, 1);
    let second = memory.add("The ports of the tests", None, 1);
    memory.check(&[], 100);
    assert_eq!(memory.flags().len(), 4);

    let archive = EntryStep::SetState {
        entry_id: first,
        state: EntryState::Archived,
        at: on(100),
    };
    memory.store.apply(&[archive]).expect("archived");

    assert_eq!(memory.flags(), [(second, FlagReason::NotRead)]);
    memory.store.delete_scope(&team()).expect("deleted");
    assert_eq!(memory.flags(), Vec::new());
    let kept = memory.checks.check(&team(), &SourceFolder::None, on(101));
    assert_eq!(kept, Ok(false), "nothing to check");
}

#[test]
fn a_check_that_is_off_keeps_nothing_and_is_never_due() {
    let memory = Memory::new();
    assert_eq!(memory.checks.due(on(0)), Ok(Vec::new()), "nothing to check");
    memory.add("Port", None, 0);
    assert_eq!(memory.checks.due(on(0)), Ok(vec![team()]));
    assert_eq!(memory.check(&[], 95).len(), 1);
    assert_eq!(memory.checks.due(on(95)), Ok(Vec::new()));
    assert_eq!(memory.checks.due(on(100)), Ok(vec![team()]));

    memory.checks.switch(&team(), false).expect("off");
    assert_eq!(memory.flags(), Vec::new());
    assert_eq!(memory.checks.due(on(100)), Ok(Vec::new()));
    let kept = memory.checks.check(&team(), &SourceFolder::None, on(100));
    assert_eq!(kept, Ok(false));
    memory.checks.switch(&team(), true).expect("on");
    assert_eq!(memory.checks.due(on(100)), Ok(vec![team()]));
}

#[test]
fn a_full_scope_is_checked_in_under_a_second() {
    let memory = Memory::new();
    for number in 1..=ACTIVE_ENTRY_CAP as u64 {
        let word = format!("{:016x} ", number.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        memory.add(&word.repeat(6), Some("docs/port.md"), 1);
    }
    let started = Instant::now();
    assert_eq!(memory.check(&["docs/port.md"], 2), Vec::new());
    let took = started.elapsed();
    assert!(took < Duration::from_secs(1), "{took:?}");
}

/// Titles that count up are all similar. An office from before the cap has a
/// flag for each two of them.
#[test]
fn an_entry_of_a_full_scope_keeps_the_same_few_similar_titles() {
    let memory = Memory::new();
    let ids: Vec<MemoryId> = (0..ACTIVE_ENTRY_CAP)
        .map(|number| {
            let title = format!("The finding of the tests of the week {number:03}");
            memory.add(&title, None, 1)
        })
        .collect();
    let every_pair = ids.iter().flat_map(|first| {
        let others = ids.iter().filter(move |second| *second != first);
        others.map(|second| Flag {
            entry_id: *first,
            reason: FlagReason::SimilarTitle,
            other_entry_id: Some(*second),
            found_at: on(1),
        })
    });
    let from_before = CheckResult {
        flags: every_pair.collect(),
        at: on(1),
        has_checked_sources: true,
    };
    memory
        .store
        .keep_check(&team(), &from_before)
        .expect("kept");
    let pairs = || {
        let flags = memory.store.flags_in(&team()).expect("flags");
        let pairs = flags
            .iter()
            .map(|flag| (flag.entry_id, flag.other_entry_id));
        pairs.collect::<BTreeSet<_>>()
    };
    assert_eq!(pairs().len(), ACTIVE_ENTRY_CAP * (ACTIVE_ENTRY_CAP - 1));

    memory.check(&[], 2);
    let kept = pairs();
    for id in &ids {
        let similar = kept.iter().filter(|(flagged, _)| flagged == id).count();
        assert_eq!(similar, SIMILAR_TITLE_CAP);
    }
    memory.check(&[], 3);
    assert_eq!(pairs(), kept);
}

/// More entries name the first one than it names itself.
#[test]
fn a_new_title_takes_the_flags_of_every_similar_entry() {
    let memory = Memory::new();
    let ids: Vec<MemoryId> = (0..4 * SIMILAR_TITLE_CAP)
        .map(|number| {
            let title = format!("The finding of the tests of the week {number:03}");
            memory.add(&title, None, 1)
        })
        .collect();
    let renamed = *ids.iter().min().expect("entry");
    let naming = || {
        let flags = memory.store.flags_in(&team()).expect("flags");
        let naming = flags
            .iter()
            .filter(|flag| flag.other_entry_id == Some(renamed));
        naming.count()
    };
    memory.check(&[], 2);
    assert_eq!(naming(), ids.len() - 1);

    memory.replace(renamed, "Where the server listens", None, 2);

    assert_eq!(naming(), 0);
    assert_eq!(memory.store.flags_of(renamed).expect("flags"), []);
}
