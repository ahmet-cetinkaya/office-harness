// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use board_domain::{CARD_CAP, NOTE_MAX_CHARS, TITLE_MAX_CHARS};

use super::*;
use crate::persistence::{LEDGER_TABLE, SCRIPTS};

fn open(path: &Path) -> Connection {
    let connection = Connection::open(path).expect("open");
    let has_table: bool = connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'board_cards')",
            [],
            |row| row.get(0),
        )
        .expect("probe");
    if !has_table {
        for script in SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
    }
    connection
}

fn repository_at(path: &Path) -> BoardRepository {
    BoardRepository::new(Arc::new(Mutex::new(open(path))))
}

fn new_card(number: u128, status: CardStatus) -> NewCard {
    NewCard {
        id: CardId::from_u128(number),
        title: CardTitle::parse(&format!("card {number}")).expect("title"),
        note: CardNote::parse("a note\nwith\ttabs").expect("note"),
        status,
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
        request_key: format!("key-{number}"),
    }
}

fn status_patch(status: CardStatus) -> CardPatch {
    CardPatch {
        status: Some(status),
        ..CardPatch::default()
    }
}

fn memory_repository() -> BoardRepository {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    BoardRepository::new(Arc::new(Mutex::new(connection)))
}

#[test]
fn the_ledger_has_its_own_name_and_three_scripts() {
    assert_eq!(LEDGER_TABLE, "board_schema_version");
    assert_eq!(SCRIPTS.len(), 3);
}

#[test]
fn insert_keeps_version_one_and_the_next_seq() {
    let repository = memory_repository();
    let first = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    let second = repository
        .insert(&new_card(2, CardStatus::Done))
        .expect("second");
    assert_eq!((first.seq, first.version, first.revision), (1, 1, 1));
    assert_eq!(second.seq, 2);
    assert_eq!(first.note.as_str(), "a note\nwith\ttabs");
}

#[test]
fn a_status_change_takes_the_next_seq_and_raises_only_this_version() {
    let repository = memory_repository();
    let first = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    let second = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("second");
    let moved = repository
        .update(first.id, &status_patch(CardStatus::Doing), &Changer::Person)
        .expect("move")
        .expect("card");
    assert_eq!(moved.status, CardStatus::Doing);
    assert_eq!((moved.seq, moved.version, moved.revision), (3, 2, 2));
    let untouched = repository.get(second.id).expect("get").expect("card");
    assert_eq!((untouched.seq, untouched.version), (2, 1));
}

#[test]
fn an_update_of_a_missing_card_changes_nothing() {
    let repository = memory_repository();
    let moved = repository
        .update(
            CardId::from_u128(9),
            &status_patch(CardStatus::Done),
            &Changer::Person,
        )
        .expect("move");
    assert_eq!(moved, None);
    assert_eq!(repository.count(), Ok(0));
}

#[test]
fn a_repeated_request_key_is_refused_and_keeps_one_card() {
    let repository = memory_repository();
    repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    let repeat = NewCard {
        id: CardId::from_u128(2),
        ..new_card(1, CardStatus::Todo)
    };
    let error = repository.insert(&repeat).expect_err("unique key");
    assert!(matches!(
        error,
        BoardApplicationError::Storage {
            is_disk_failure: false,
            ..
        }
    ));
    assert_eq!(repository.count(), Ok(1));
    let found = repository.find_by_key("key-1").expect("find");
    assert_eq!(found.map(|card| card.id), Some(CardId::from_u128(1)));
}

#[test]
fn a_status_outside_the_four_is_refused_by_the_table() {
    let repository = memory_repository();
    let result = repository.connection().execute(
        "INSERT INTO board_cards (id, title, note, status, seq, version) \
         VALUES ('x', 't', '', 'later', 1, 1)",
        [],
    );
    assert!(result.is_err());
}

/// A long note of characters of one, two, three, and four bytes keeps its
/// first `BODY_START_CHARACTERS` characters, whole, in the list.
#[test]
fn the_list_carries_the_start_of_a_long_multi_byte_note() {
    let repository = memory_repository();
    let note: String = "a\u{e9}\u{20ac}\u{1f600}".repeat(NOTE_MAX_CHARS / 4);
    let card = NewCard {
        note: CardNote::parse(&note).expect("note"),
        ..new_card(1, CardStatus::Todo)
    };
    repository.insert(&card).expect("insert");

    let listed = repository.list().expect("list");

    let expected: String = note.chars().take(BODY_START_CHARACTERS).collect();
    assert_eq!(listed[0].body_start, expected);
    assert_eq!(listed[0].body_start.chars().count(), BODY_START_CHARACTERS);
}

#[test]
fn the_list_has_no_notes_and_follows_seq() {
    let repository = memory_repository();
    let first = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("second");
    repository
        .update(first.id, &status_patch(CardStatus::Done), &Changer::Person)
        .expect("move");
    let ids: Vec<_> = repository
        .list()
        .expect("list")
        .into_iter()
        .map(|card| card.id)
        .collect();
    assert_eq!(ids, [CardId::from_u128(2), CardId::from_u128(1)]);
}

#[test]
fn a_full_board_with_long_notes_reads_back_the_same_after_a_reopen() {
    let directory = tempfile::tempdir().expect("directory");
    let path = directory.path().join("office.db");
    let title = "t".repeat(TITLE_MAX_CHARS);
    let note = "n".repeat(NOTE_MAX_CHARS);
    let first = repository_at(&path);
    let mut kept = Vec::new();
    for number in 0..u128::from(CARD_CAP) {
        let card = NewCard {
            title: CardTitle::parse(&title).expect("title"),
            note: CardNote::parse(&note).expect("note"),
            ..new_card(
                number + 1,
                CardStatus::ALL[usize::try_from(number % 4).expect("column")],
            )
        };
        kept.push(first.insert(&card).expect("insert"));
    }
    first
        .update(
            kept[0].id,
            &status_patch(CardStatus::Done),
            &Changer::Person,
        )
        .expect("move");
    kept[0] = first.get(kept[0].id).expect("get").expect("card");
    let expected_order: Vec<_> = kept.iter().map(|card| card.seq).collect();
    drop(first);

    let reopened = repository_at(&path);
    assert_eq!(reopened.count(), Ok(CARD_CAP));
    for card in &kept {
        assert_eq!(reopened.get(card.id).expect("get").as_ref(), Some(card));
    }
    let listed: Vec<_> = reopened.list().expect("list");
    let listed_seqs: Vec<_> = listed.iter().map(|card| card.seq).collect();
    let mut sorted = expected_order;
    sorted.sort_unstable();
    assert_eq!(listed_seqs, sorted);
}

fn linked_card(number: u128, project: Option<&str>, agent: Option<&str>) -> NewCard {
    NewCard {
        project_id: project.map(str::to_owned),
        assignee_id: agent.map(str::to_owned),
        changer: Changer::Agent {
            name: "Lead".to_owned(),
        },
        ..new_card(number, CardStatus::Doing)
    }
}

fn ids(items: &[&str]) -> HashSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn links_and_the_changer_are_kept_and_read_back() {
    let repository = memory_repository();
    let kept = repository
        .insert(&linked_card(1, Some("project-1"), Some("agent-1")))
        .expect("insert");
    assert_eq!(kept.project_id.as_deref(), Some("project-1"));
    assert_eq!(kept.assignee_id.as_deref(), Some("agent-1"));
    assert_eq!(kept.changer.name(), Some("Lead"));
    let summary = repository.list().expect("list").remove(0);
    assert_eq!(summary.project_id, kept.project_id);
    assert_eq!(summary.changer, kept.changer);
}

#[test]
fn a_patch_changes_only_its_fields_and_sets_the_changer() {
    let repository = memory_repository();
    let kept = repository
        .insert(&linked_card(1, Some("project-1"), Some("agent-1")))
        .expect("insert");
    let patch = CardPatch {
        title: Some(CardTitle::parse("renamed").expect("title")),
        assignee_id: Some(None),
        ..CardPatch::default()
    };
    let changed = repository
        .update(kept.id, &patch, &Changer::Person)
        .expect("update")
        .expect("card");
    assert_eq!(changed.title.as_str(), "renamed");
    assert_eq!(changed.note, kept.note);
    assert_eq!(changed.project_id.as_deref(), Some("project-1"));
    assert_eq!(changed.assignee_id, None);
    assert_eq!(changed.status, kept.status);
    assert_eq!(changed.seq, kept.seq);
    assert_eq!(changed.changer, Changer::Person);
    assert_eq!((changed.version, changed.revision), (2, 2));
}

#[test]
fn a_delete_removes_the_card_and_a_second_delete_finds_nothing() {
    let repository = memory_repository();
    let kept = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    assert_eq!(repository.delete(kept.id), Ok(true));
    assert_eq!(repository.delete(kept.id), Ok(false));
    assert_eq!(repository.get(kept.id), Ok(None));
    assert_eq!(repository.find_by_key("key-1"), Ok(None));
}

#[test]
fn the_clear_drops_only_gone_links_and_keeps_version_and_seq() {
    let repository = memory_repository();
    let both = repository
        .insert(&linked_card(1, Some("project-1"), Some("agent-1")))
        .expect("both");
    let live = repository
        .insert(&linked_card(2, Some("project-1"), Some("agent-2")))
        .expect("live");
    let cleared = repository
        .clear_gone_links(&ids(&["agent-2"]), &ids(&["project-1"]))
        .expect("clear");
    assert_eq!(cleared.len(), 1);
    let after = repository.get(both.id).expect("get").expect("card");
    assert_eq!(after.assignee_id, None);
    assert_eq!(after.project_id.as_deref(), Some("project-1"));
    assert_eq!(after.changer, Changer::Office);
    assert_eq!((after.seq, after.version), (both.seq, both.version));
    assert_eq!(after.revision, both.revision + 1);
    assert_eq!(repository.get(live.id), Ok(Some(live)));
    assert_eq!(
        repository.clear_gone_links(&ids(&["agent-2"]), &ids(&["project-1"])),
        Ok(Vec::new())
    );
}

#[test]
fn a_database_at_script_one_upgrades_with_the_person_as_changer() {
    let connection = Connection::open_in_memory().expect("open");
    connection.execute_batch(SCRIPTS[0]).expect("script one");
    connection
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key) \
             VALUES ('00000000-0000-0000-0000-000000000001', 'old', 'n', 'doing', 1, 3, 'k')",
            [],
        )
        .expect("old card");
    connection.execute_batch(SCRIPTS[1]).expect("script two");
    connection.execute_batch(SCRIPTS[2]).expect("script three");
    let repository = BoardRepository::new(Arc::new(Mutex::new(connection)));
    let card = repository
        .get(CardId::from_u128(1))
        .expect("get")
        .expect("card");
    assert_eq!(card.changer, Changer::Person);
    assert_eq!((card.project_id, card.assignee_id), (None, None));
    assert_eq!((card.version, card.revision), (3, 3));
}

#[test]
fn a_changer_kind_outside_the_three_is_refused_by_the_table() {
    let repository = memory_repository();
    let result = repository.connection().execute(
        "INSERT INTO board_cards (id, title, note, status, seq, version, changed_by) \
         VALUES ('x', 't', '', 'todo', 1, 1, 'robot')",
        [],
    );
    assert!(result.is_err());
}

const EARLIER_THAN_ANY_WRITE: i64 = 1;

fn stamp_created_at(repository: &BoardRepository, id: CardId) {
    repository
        .connection()
        .execute(
            "UPDATE board_cards SET created_at = ?1, changed_at = ?1 WHERE id = ?2",
            params![EARLIER_THAN_ANY_WRITE, id.to_string()],
        )
        .expect("stamp");
}

fn assert_changed_and_kept_creation(card: &Card) {
    assert_eq!(card.created_at, Some(EARLIER_THAN_ANY_WRITE));
    assert!(card.changed_at > Some(EARLIER_THAN_ANY_WRITE), "{card:?}");
}

#[test]
fn insert_sets_both_times_to_one_moment() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    assert!(card.created_at > Some(EARLIER_THAN_ANY_WRITE), "{card:?}");
    assert_eq!(card.changed_at, card.created_at);
    assert_eq!(repository.get(card.id), Ok(Some(card)));
}

#[test]
fn an_update_and_a_move_set_changed_at_and_keep_created_at() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    stamp_created_at(&repository, card.id);
    let renamed = CardPatch {
        title: Some(CardTitle::parse("renamed").expect("title")),
        ..CardPatch::default()
    };
    let updated = repository
        .update(card.id, &renamed, &Changer::Person)
        .expect("update")
        .expect("card");
    assert_changed_and_kept_creation(&updated);

    stamp_created_at(&repository, card.id);
    let moved = repository
        .update(card.id, &status_patch(CardStatus::Done), &Changer::Person)
        .expect("move")
        .expect("card");
    assert_changed_and_kept_creation(&moved);
}

#[test]
fn the_clear_of_a_gone_link_sets_changed_at_and_keeps_created_at() {
    let repository = memory_repository();
    let card = repository
        .insert(&linked_card(1, None, Some("agent-1")))
        .expect("insert");
    stamp_created_at(&repository, card.id);
    let cleared = repository
        .clear_gone_links(&ids(&[]), &ids(&[]))
        .expect("clear");
    assert_changed_and_kept_creation(&cleared[0]);
}

#[test]
fn a_card_stored_without_times_reads_both_as_none() {
    let repository = memory_repository();
    repository
        .connection()
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key) \
             VALUES (?1, 'old', '', 'todo', 1, 1, 'key-old')",
            params![CardId::from_u128(9).to_string()],
        )
        .expect("old row");
    let summary = repository.list().expect("list").remove(0);
    let card = repository
        .get(CardId::from_u128(9))
        .expect("get")
        .expect("card");
    assert_eq!((summary.created_at, summary.changed_at), (None, None));
    assert_eq!((card.created_at, card.changed_at), (None, None));
}
