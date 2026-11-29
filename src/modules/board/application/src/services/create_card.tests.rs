// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{NOTE_FIELD, TITLE_FIELD};

use super::*;
use crate::test_support::MemoryStore;

fn input(title: &str, key: &str) -> CreateCardInput {
    CreateCardInput {
        title: title.to_owned(),
        note: String::new(),
        status: CardStatus::Todo,
        request_key: key.to_owned(),
    }
}

fn service() -> (CreateCard, Arc<MemoryStore>) {
    let store = MemoryStore::shared();
    (CreateCard::new(store.clone(), BoardLock::default()), store)
}

#[test]
fn creates_a_card_at_version_one_at_the_end_of_its_column() {
    let (create, store) = service();
    let first = create.run(&input("first", "key-1")).expect("first");
    let second = create.run(&input("second", "key-2")).expect("second");
    assert!(!first.repeated);
    assert_eq!((first.card.version, first.card.seq), (1, 1));
    assert_eq!(second.card.seq, 2);
    assert_eq!(store.count(), Ok(2));
}

#[test]
fn a_repeated_key_returns_the_stored_card_and_keeps_one_card() {
    let (create, store) = service();
    let first = create.run(&input("first", "key-1")).expect("first");
    let again = create.run(&input("first", "key-1")).expect("again");
    assert!(again.repeated);
    assert_eq!(again.card, first.card);
    assert_eq!(store.count(), Ok(1));
}

#[test]
fn a_repeated_key_with_another_payload_returns_the_stored_card() {
    let (create, store) = service();
    let first = create.run(&input("first", "key-1")).expect("first");
    let different = CreateCardInput {
        title: String::new(),
        note: "other".to_owned(),
        status: CardStatus::Done,
        request_key: "key-1".to_owned(),
    };
    let again = create.run(&different).expect("again");
    assert!(again.repeated);
    assert_eq!(again.card, first.card);
    assert_eq!(store.count(), Ok(1));
}

#[test]
fn refuses_the_card_after_the_cap_and_keeps_the_board() {
    let (create, store) = service();
    for number in 0..CARD_CAP {
        create
            .run(&input("task", &format!("key-{number}")))
            .expect("under the cap");
    }
    let error = create.run(&input("one more", "key-over")).expect_err("cap");
    assert_eq!(error, BoardApplicationError::CapReached { cap: CARD_CAP });
    assert_eq!(store.count(), Ok(CARD_CAP));
}

#[test]
fn the_cap_is_200_cards() {
    assert_eq!(CARD_CAP, 200);
}

#[test]
fn names_every_failing_field() {
    let (create, store) = service();
    let bad = CreateCardInput {
        title: " ".to_owned(),
        note: "a".repeat(board_domain::NOTE_MAX_CHARS + 1),
        status: CardStatus::Todo,
        request_key: "key-1".to_owned(),
    };
    let BoardApplicationError::Invalid(rules) = create.run(&bad).expect_err("invalid") else {
        panic!("expected Invalid");
    };
    let fields: Vec<_> = rules.iter().map(|rule| rule.field).collect();
    assert_eq!(fields, [TITLE_FIELD, NOTE_FIELD]);
    assert_eq!(store.count(), Ok(0));
}

#[test]
fn refuses_a_blank_or_long_request_key() {
    let (create, store) = service();
    let long_key = "k".repeat(REQUEST_KEY_MAX_CHARS + 1);
    for key in ["", "  ", long_key.as_str()] {
        let error = create.run(&input("task", key)).expect_err("key");
        let BoardApplicationError::Invalid(rules) = error else {
            panic!("expected Invalid");
        };
        assert_eq!(rules[0].field, REQUEST_KEY_FIELD);
    }
    assert_eq!(store.count(), Ok(0));
}
