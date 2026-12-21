// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::AttachmentRule;

use crate::attachment_board::AttachmentBoard;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{AttachmentFiles, BoardStore};

const SIZE: u64 = 8;

#[test]
fn parts_add_up_to_the_bytes_written_so_far() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let pending = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "a.txt", SIZE))
        .expect("begin");

    assert_eq!(board.write.run(&pending, b"1234"), Ok(4));
    assert_eq!(board.write.run(&pending, b"5678"), Ok(SIZE));
}

#[test]
fn a_write_that_fails_after_the_first_part_leaves_0_bytes() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let pending = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "a.txt", SIZE))
        .expect("begin");
    board.files.fail_append_number(2);

    board.write.run(&pending, b"1234").expect("first part");
    let failure = board.write.run(&pending, b"5678").expect_err("second part");

    assert!(matches!(failure, BoardApplicationError::Storage { .. }));
    assert_eq!(board.files.file_count(), 0);
    assert_eq!(board.files.total_bytes(), 0);
    assert_eq!(board.store.attachments(card), Ok(Vec::new()));
}

#[test]
fn bytes_past_the_announced_size_remove_the_part_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let pending = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "a.txt", SIZE))
        .expect("begin");

    let failure = board
        .write
        .run(&pending, b"123456789")
        .expect_err("one byte too many");

    assert_eq!(
        failure,
        BoardApplicationError::AttachmentRefused(AttachmentRule::SizeMismatch)
    );
    assert_eq!(board.files.total_bytes(), 0);
}

#[test]
fn a_part_for_an_upload_without_a_part_file_fails_and_keeps_other_files() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.txt", b"12345678")
        .expect("kept")
        .attachment;
    let stray = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "b.txt", SIZE))
        .expect("begin");
    board.files.discard_part(stray.id).expect("discard");

    let failure = board.write.run(&stray, b"1234").expect_err("no part file");

    assert!(matches!(failure, BoardApplicationError::Storage { .. }));
    assert_eq!(board.files.kept_ids(), [kept.id]);
}
