// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::AttachmentId;

use super::*;
use crate::attachment_board::{AttachmentBoard, PNG_START};

fn reader(board: &AttachmentBoard) -> ReadAttachment {
    ReadAttachment::new(board.store.clone(), board.files.clone())
}

#[test]
fn a_file_reads_in_parts_and_the_last_part_says_it_is_the_end() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;
    let size = PNG_START.len();

    let first = reader(&board).part(kept.id, 0, 10).expect("first");
    let last = reader(&board).part(kept.id, 10, 10).expect("last");

    assert_eq!(first.bytes, PNG_START[..10]);
    assert!(!first.is_end);
    assert_eq!(last.bytes, PNG_START[10..size]);
    assert!(last.is_end);
    assert_eq!(first.attachment.size, size as u64);
}

#[test]
fn a_read_past_the_end_answers_no_bytes_and_the_end() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;

    let part = reader(&board).part(kept.id, 1000, 10).expect("part");

    assert_eq!(part.bytes, Vec::<u8>::new());
    assert!(part.is_end);
    assert!(!part.is_missing);
}

#[test]
fn a_missing_file_answers_missing_in_the_list_and_in_a_read() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;
    board.files.remove(kept.id).expect("removed by hand");

    let listed = reader(&board).list(card).expect("list");
    let part = reader(&board).part(kept.id, 0, 10).expect("part");

    assert_eq!(listed.len(), 1);
    assert!(listed[0].is_missing);
    assert!(part.is_missing);
    assert!(part.is_end);
    assert_eq!(part.bytes, Vec::<u8>::new());
}

#[test]
fn a_file_that_is_there_is_not_missing_in_the_list() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    board.upload(card, "a.png", PNG_START).expect("kept");

    let listed = reader(&board).list(card).expect("list");

    assert!(!listed[0].is_missing);
}

#[test]
fn an_unknown_attachment_is_gone() {
    let board = AttachmentBoard::new();

    let error = reader(&board)
        .part(AttachmentId::from_u128(9), 0, 10)
        .expect_err("unknown");

    assert_eq!(error, BoardApplicationError::AttachmentGone);
}
