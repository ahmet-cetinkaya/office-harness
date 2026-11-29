// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::services::{CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryStore};

struct Board {
    store: Arc<MemoryStore>,
    create: CreateCard,
    movement: MoveCard,
}

fn board() -> Board {
    let store = MemoryStore::shared();
    let lock = BoardLock::default();
    Board {
        create: CreateCard::new(store.clone(), MemoryDirectory::shared(), lock.clone()),
        movement: MoveCard::new(store.clone(), lock),
        store,
    }
}

impl Board {
    fn card(&self, title: &str) -> CardSummary {
        let input = CreateCardInput {
            title: title.to_owned(),
            note: String::new(),
            status: CardStatus::Todo,
            project_id: None,
            assignee_id: None,
            changer: Changer::Person,
            request_key: format!("key-{title}"),
        };
        self.create.run(&input).expect("create").card
    }

    fn version_of(&self, id: CardId) -> i64 {
        self.store.get(id).expect("get").expect("card").version
    }
}

fn move_to(id: CardId, status: CardStatus, expected_version: i64) -> MoveCardInput {
    MoveCardInput {
        id,
        status,
        expected_version,
        changer: Changer::Person,
    }
}

#[test]
fn a_move_changes_the_status_raises_the_version_and_takes_the_last_place() {
    let board = board();
    let first = board.card("first");
    let second = board.card("second");
    let moved = board
        .movement
        .run(&move_to(first.id, CardStatus::Doing, first.version))
        .expect("move");
    assert!(moved.changed);
    assert_eq!(moved.card.status, CardStatus::Doing);
    assert_eq!(moved.card.version, first.version + 1);
    assert!(moved.card.seq > second.seq);
}

#[test]
fn a_stale_version_is_refused_with_the_current_card() {
    let board = board();
    let card = board.card("task");
    board
        .movement
        .run(&move_to(card.id, CardStatus::Doing, card.version))
        .expect("first move");
    let error = board
        .movement
        .run(&move_to(card.id, CardStatus::Blocked, card.version))
        .expect_err("stale");
    let BoardApplicationError::Conflict { current } = error else {
        panic!("expected Conflict");
    };
    assert_eq!(current.status, CardStatus::Doing);
    assert_eq!(current.version, card.version + 1);
    assert_eq!(board.version_of(card.id), card.version + 1);
}

#[test]
fn a_move_of_another_card_leaves_this_version_unchanged() {
    let board = board();
    let card = board.card("task");
    let other = board.card("other");
    board
        .movement
        .run(&move_to(other.id, CardStatus::Done, other.version))
        .expect("move other");
    assert_eq!(board.version_of(card.id), card.version);
}

#[test]
fn an_own_column_move_with_an_old_version_answers_no_change() {
    let board = board();
    let card = board.card("task");
    board
        .movement
        .run(&move_to(card.id, CardStatus::Doing, card.version))
        .expect("move");
    let moved = board
        .movement
        .run(&move_to(card.id, CardStatus::Doing, card.version))
        .expect("own column");
    assert!(!moved.changed);
    assert_eq!(moved.card.version, card.version + 1);
    assert_eq!(board.version_of(card.id), card.version + 1);
}

#[test]
fn two_moves_into_one_column_keep_the_order_they_arrived_in() {
    let board = board();
    let first = board.card("first");
    let second = board.card("second");
    let after_second = board
        .movement
        .run(&move_to(second.id, CardStatus::Done, second.version))
        .expect("second");
    let after_first = board
        .movement
        .run(&move_to(first.id, CardStatus::Done, first.version))
        .expect("first");
    assert!(after_second.card.seq < after_first.card.seq);
}

#[test]
fn a_missing_card_is_not_found() {
    let board = board();
    let error = board
        .movement
        .run(&move_to(CardId::from_u128(9), CardStatus::Done, 1))
        .expect_err("missing");
    assert_eq!(error, BoardApplicationError::NotFound);
}
