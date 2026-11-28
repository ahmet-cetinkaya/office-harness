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
        request_key: format!("key-{number}"),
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
fn the_ledger_has_its_own_name_and_one_script() {
    assert_eq!(LEDGER_TABLE, "board_schema_version");
    assert_eq!(SCRIPTS.len(), 1);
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
    assert_eq!((first.seq, first.version), (1, 1));
    assert_eq!(second.seq, 2);
    assert_eq!(first.note.as_str(), "a note\nwith\ttabs");
}

#[test]
fn update_status_takes_the_next_seq_and_raises_only_this_version() {
    let repository = memory_repository();
    let first = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    let second = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("second");
    let moved = repository
        .update_status(first.id, CardStatus::Doing)
        .expect("move")
        .expect("card");
    assert_eq!(moved.status, CardStatus::Doing);
    assert_eq!((moved.seq, moved.version), (3, 2));
    let untouched = repository.get(second.id).expect("get").expect("card");
    assert_eq!((untouched.seq, untouched.version), (2, 1));
}

#[test]
fn update_status_of_a_missing_card_changes_nothing() {
    let repository = memory_repository();
    let moved = repository
        .update_status(CardId::from_u128(9), CardStatus::Done)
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
        .update_status(first.id, CardStatus::Done)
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
        .update_status(kept[0].id, CardStatus::Done)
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
