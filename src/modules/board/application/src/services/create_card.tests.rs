// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{ASSIGNEE_FIELD, NOTE_FIELD, PROJECT_FIELD, TITLE_FIELD};

use super::*;
use crate::test_support::{MemoryDirectory, MemoryStore};

fn input(title: &str, key: &str) -> CreateCardInput {
    CreateCardInput {
        title: title.to_owned(),
        note: String::new(),
        status: CardStatus::Todo,
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
        request_key: key.to_owned(),
    }
}

fn service() -> (CreateCard, Arc<MemoryStore>) {
    let (create, store, _directory) = service_with_office();
    (create, store)
}

fn service_with_office() -> (CreateCard, Arc<MemoryStore>, Arc<MemoryDirectory>) {
    let store = MemoryStore::shared();
    let directory = MemoryDirectory::shared();
    let create = CreateCard::new(store.clone(), directory.clone(), BoardLock::default());
    (create, store, directory)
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
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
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
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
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

#[test]
fn keeps_the_project_the_assignee_and_the_changer_of_a_new_card() {
    let (create, store, directory) = service_with_office();
    directory.add_project("project-1");
    directory.add_agent("agent-1");
    let linked = CreateCardInput {
        project_id: Some("project-1".to_owned()),
        assignee_id: Some("agent-1".to_owned()),
        changer: Changer::Agent {
            name: "Lead".to_owned(),
        },
        ..input("task", "key-1")
    };
    let created = create.run(&linked).expect("create");
    assert_eq!(created.card.project_id.as_deref(), Some("project-1"));
    assert_eq!(created.card.assignee_id.as_deref(), Some("agent-1"));
    assert_eq!(created.card.changer.name(), Some("Lead"));
    assert_eq!(created.card.revision, 1);
    assert_eq!(store.count(), Ok(1));
}

#[test]
fn refuses_a_project_and_an_assignee_that_do_not_exist_and_names_both() {
    let (create, store) = service();
    let linked = CreateCardInput {
        project_id: Some("gone-project".to_owned()),
        assignee_id: Some("gone-agent".to_owned()),
        ..input("task", "key-1")
    };
    let BoardApplicationError::Invalid(rules) = create.run(&linked).expect_err("links") else {
        panic!("expected Invalid");
    };
    let fields: Vec<_> = rules.iter().map(|rule| rule.field).collect();
    assert_eq!(fields, [PROJECT_FIELD, ASSIGNEE_FIELD]);
    assert_eq!(store.count(), Ok(0));
}

#[test]
fn names_a_failing_text_and_a_missing_link_together() {
    let (create, _store) = service();
    let both = CreateCardInput {
        title: " ".to_owned(),
        assignee_id: Some("gone-agent".to_owned()),
        ..input("task", "key-1")
    };
    let BoardApplicationError::Invalid(rules) = create.run(&both).expect_err("invalid") else {
        panic!("expected Invalid");
    };
    let fields: Vec<_> = rules.iter().map(|rule| rule.field).collect();
    assert_eq!(fields, [TITLE_FIELD, ASSIGNEE_FIELD]);
}
