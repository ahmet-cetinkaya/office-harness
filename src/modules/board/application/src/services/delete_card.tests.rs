// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{CardStatus, Changer};

use super::*;
use crate::attachment_board::{AttachmentBoard, PNG_START};
use crate::services::{CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryFiles, MemoryStore};

fn board() -> (DeleteCard, CreateCard, Arc<MemoryStore>) {
    let store = MemoryStore::shared();
    let lock = BoardLock::default();
    let create = CreateCard::new(store.clone(), MemoryDirectory::shared(), lock.clone());
    let delete = DeleteCard::new(store.clone(), MemoryFiles::shared(), lock);
    (delete, create, store)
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
    assert_eq!(removed.card, doomed);
    assert_eq!(removed.unremoved_files, Vec::new());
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

#[test]
fn a_card_delete_leaves_none_of_its_files_and_keeps_the_files_of_other_cards() {
    let board = AttachmentBoard::new();
    let doomed = board.card("doomed");
    let kept = board.card("kept");
    for name in ["a.png", "b.png"] {
        board.upload(doomed, name, PNG_START).expect("upload");
    }
    let survivor = board
        .upload(kept, "c.png", PNG_START)
        .expect("upload")
        .attachment;
    let in_flight = board
        .begin
        .run(&AttachmentBoard::begin_input(kept, "d.png", 10))
        .expect("an upload in progress");

    board
        .delete_card
        .run(DeleteCardInput {
            id: doomed,
            expected_version: 1,
        })
        .expect("delete");

    assert_eq!(board.files.kept_ids(), [survivor.id]);
    assert_eq!(board.files.part_ids(), [in_flight.id]);
}

#[test]
fn files_that_cannot_be_removed_are_reported_and_do_not_stop_the_delete() {
    let board = AttachmentBoard::new();
    let doomed = board.card("doomed");
    let file = board
        .upload(doomed, "a.png", PNG_START)
        .expect("upload")
        .attachment;
    board.files.fail_remove();

    let removed = board
        .delete_card
        .run(DeleteCardInput {
            id: doomed,
            expected_version: 1,
        })
        .expect("delete");

    assert_eq!(removed.unremoved_files, [file.id]);
    assert_eq!(board.store.get(doomed), Ok(None));
}
