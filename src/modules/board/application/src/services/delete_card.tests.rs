// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{CardStatus, Changer};

use super::*;
use crate::services::{CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryStore};

fn board() -> (DeleteCard, CreateCard, Arc<MemoryStore>) {
    let store = MemoryStore::shared();
    let lock = BoardLock::default();
    let create = CreateCard::new(store.clone(), MemoryDirectory::shared(), lock.clone());
    (DeleteCard::new(store.clone(), lock), create, store)
}

fn card(create: &CreateCard, title: &str) -> CardSummary {
    create
        .run(&CreateCardInput {
            title: title.to_owned(),
            note: String::new(),
            status: CardStatus::Todo,
            project_id: None,
            assignee_id: None,
            changer: Changer::Person,
            request_key: format!("key-{title}"),
        })
        .expect("create")
        .card
}

#[test]
fn removes_the_card_and_returns_it_as_it_was() {
    let (delete, create, store) = board();
    let kept = card(&create, "keep");
    let doomed = card(&create, "doomed");
    let removed = delete
        .run(DeleteCardInput {
            id: doomed.id,
            expected_version: doomed.version,
        })
        .expect("delete");
    assert_eq!(removed, doomed);
    assert_eq!(store.get(doomed.id), Ok(None));
    assert_eq!(store.count(), Ok(1));
    assert!(store.get(kept.id).expect("get").is_some());
}

#[test]
fn a_second_delete_answers_not_found() {
    let (delete, create, _store) = board();
    let doomed = card(&create, "doomed");
    let input = DeleteCardInput {
        id: doomed.id,
        expected_version: doomed.version,
    };
    delete.run(input).expect("first");
    assert_eq!(
        delete.run(input).expect_err("second"),
        BoardApplicationError::NotFound
    );
}

#[test]
fn a_stale_delete_is_refused_with_the_current_card_and_keeps_the_card() {
    let (delete, create, store) = board();
    let doomed = card(&create, "doomed");
    let stale = DeleteCardInput {
        id: doomed.id,
        expected_version: doomed.version - 1,
    };
    let error = delete.run(stale).expect_err("stale");
    assert!(matches!(
        error,
        BoardApplicationError::Conflict { current } if current.id == doomed.id
    ));
    assert_eq!(store.count(), Ok(1));
}
