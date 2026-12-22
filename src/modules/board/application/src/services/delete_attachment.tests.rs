// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{AttachmentId, Changer};

use super::*;
use crate::attachment_board::{AttachmentBoard, PNG_START};

fn removal(id: AttachmentId) -> DeleteAttachmentInput {
    DeleteAttachmentInput {
        id,
        remover: Changer::Person,
    }
}

#[test]
fn removes_the_row_and_the_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;

    let removed = board.delete.run(&removal(kept.id)).expect("delete");

    assert_eq!(removed.change.attachment, kept);
    assert!(!removed.is_file_unremoved);
    assert_eq!(board.store.attachments(card), Ok(Vec::new()));
    assert_eq!(board.files.file_count(), 0);
}

#[test]
fn a_removed_file_answers_missing_and_its_row_can_still_be_removed() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;
    board.files.remove(kept.id).expect("removed by hand");

    assert_eq!(board.files.read(kept.id, 0, 10), Ok(None));
    board.delete.run(&removal(kept.id)).expect("the row goes");

    assert_eq!(board.store.attachments(card), Ok(Vec::new()));
}

#[test]
fn an_unknown_attachment_is_gone() {
    let board = AttachmentBoard::new();

    let error = board
        .delete
        .run(&removal(AttachmentId::from_u128(7)))
        .expect_err("unknown");

    assert_eq!(error, BoardApplicationError::AttachmentGone);
}

#[test]
fn a_file_that_cannot_be_removed_does_not_stop_the_removal_and_is_reported() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;
    board.files.fail_remove();

    let removed = board.delete.run(&removal(kept.id)).expect("the row goes");

    assert!(removed.is_file_unremoved);
    assert_eq!(board.store.attachments(card), Ok(Vec::new()));
}
