// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{
    ATTACHMENT_CAP, ATTACHMENT_MAX_BYTES, AttachmentAuthor, AttachmentId, AttachmentKind,
    AttachmentName, AttachmentRule, CardId, OFFICE_ATTACHMENT_MAX_BYTES,
};

use super::*;
use crate::attachment_board::{AttachmentBoard, PNG_START};
use crate::common::models::NewAttachment;

fn refused_with(error: BoardApplicationError) -> AttachmentRule {
    match error {
        BoardApplicationError::AttachmentRefused(rule) => rule,
        other => panic!("expected a refused attachment, got {other:?}"),
    }
}

#[test]
fn makes_one_part_file_and_answers_the_checked_upload() {
    let board = AttachmentBoard::new();
    let card = board.card("card");

    let pending = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "shot.PNG", 10))
        .expect("begin");

    assert_eq!(pending.kind, AttachmentKind::Png);
    assert_eq!(pending.name.as_str(), "shot.PNG");
    assert_eq!(board.files.part_ids(), [pending.id]);
}

#[test]
fn a_file_of_10_mb_is_kept_and_one_byte_more_is_refused_with_no_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");

    board
        .begin
        .run(&AttachmentBoard::begin_input(
            card,
            "big.txt",
            ATTACHMENT_MAX_BYTES,
        ))
        .expect("10 MB");
    let error = board
        .begin
        .run(&AttachmentBoard::begin_input(
            card,
            "bigger.txt",
            ATTACHMENT_MAX_BYTES + 1,
        ))
        .expect_err("10 MB plus 1 byte");

    assert_eq!(
        refused_with(error),
        AttachmentRule::TooLarge {
            max: ATTACHMENT_MAX_BYTES
        }
    );
    assert_eq!(board.files.file_count(), 1);
}

#[test]
fn a_script_an_svg_and_a_name_with_no_type_are_refused_with_no_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");

    for name in ["run.sh", "logo.svg", "readme", "x.png.exe"] {
        let error = board
            .begin
            .run(&AttachmentBoard::begin_input(card, name, 10))
            .expect_err(name);
        assert_eq!(
            refused_with(error),
            AttachmentRule::TypeNotAllowed,
            "{name}"
        );
    }
    let blank = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "  ", 10))
        .expect_err("blank");
    assert_eq!(refused_with(blank), AttachmentRule::NameBlank);
    assert_eq!(board.files.file_count(), 0);
}

#[test]
fn the_21st_file_of_a_card_is_refused_with_no_new_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    for number in 0..ATTACHMENT_CAP {
        board
            .upload(card, &format!("file-{number}.png"), PNG_START)
            .expect("within the cap");
    }

    let error = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "one-more.png", 10))
        .expect_err("21st");

    assert_eq!(
        refused_with(error),
        AttachmentRule::CardFull {
            cap: ATTACHMENT_CAP
        }
    );
    assert_eq!(board.files.file_count(), ATTACHMENT_CAP as usize);
}

#[test]
fn a_file_past_the_office_total_is_refused_with_no_file() {
    let board = AttachmentBoard::new();
    let full_card = board.card("full");
    let other_card = board.card("other");
    board
        .store
        .add_attachment(&NewAttachment {
            id: AttachmentId::from_u128(1),
            card_id: full_card,
            name: AttachmentName::parse("everything.zip").expect("name"),
            kind: AttachmentKind::Zip,
            size: OFFICE_ATTACHMENT_MAX_BYTES - 5,
            author: AttachmentAuthor::Person,
        })
        .expect("fill the office");

    board
        .begin
        .run(&AttachmentBoard::begin_input(other_card, "fits.txt", 5))
        .expect("the last 5 bytes");
    let error = board
        .begin
        .run(&AttachmentBoard::begin_input(other_card, "over.txt", 6))
        .expect_err("past the total");

    assert_eq!(
        refused_with(error),
        AttachmentRule::OfficeFull {
            max: OFFICE_ATTACHMENT_MAX_BYTES
        }
    );
    assert_eq!(board.files.file_count(), 1);
}

#[test]
fn a_gone_card_answers_not_found_with_no_file() {
    let board = AttachmentBoard::new();

    let error = board
        .begin
        .run(&AttachmentBoard::begin_input(
            CardId::from_u128(9),
            "a.txt",
            1,
        ))
        .expect_err("gone");

    assert_eq!(error, BoardApplicationError::NotFound);
    assert_eq!(board.files.file_count(), 0);
}

#[test]
fn a_required_assignee_that_does_not_hold_the_card_is_refused_with_no_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let bound = BeginUploadInput {
        required_assignee: Some("agent-1".to_owned()),
        ..AttachmentBoard::begin_input(card, "a.png", 10)
    };

    let error = board.begin.run(&bound).expect_err("not the assignee");

    assert_eq!(error, BoardApplicationError::NotAssignee);
    assert_eq!(board.files.part_ids(), Vec::<AttachmentId>::new());
}
