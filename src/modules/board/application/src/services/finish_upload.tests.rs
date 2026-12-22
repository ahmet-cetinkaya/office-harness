// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{ATTACHMENT_CAP, AttachmentKind, AttachmentRule};

use crate::attachment_board::{
    AttachmentBoard, JPEG_START, PDF_START, PNG_START, SCRIPT, ZIP_START,
};
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;
use crate::services::PendingUpload;

fn refused(rule: AttachmentRule) -> BoardApplicationError {
    BoardApplicationError::AttachmentRefused(rule)
}

#[test]
fn six_allowed_files_are_kept_and_listed() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let files: [(&str, &[u8], AttachmentKind); 6] = [
        ("shot.png", PNG_START, AttachmentKind::Png),
        ("photo.jpg", JPEG_START, AttachmentKind::Jpeg),
        ("spec.pdf", PDF_START, AttachmentKind::Pdf),
        ("notes.txt", b"plain text", AttachmentKind::Text),
        ("run.log", b"line 1\nline 2\n", AttachmentKind::Text),
        ("bundle.zip", ZIP_START, AttachmentKind::Zip),
    ];

    for (name, bytes, kind) in files {
        let kept = board.upload(card, name, bytes).expect(name);
        assert_eq!(kept.attachment.kind, kind, "{name}");
        assert_eq!(kept.attachment.size, bytes.len() as u64, "{name}");
    }

    let listed = board.store.attachments(card).expect("attachments");
    assert_eq!(listed.len(), 6);
    assert_eq!(board.files.kept_ids().len(), 6);
    assert_eq!(board.files.part_ids(), Vec::new());
}

#[test]
fn a_png_with_script_content_is_refused_by_its_bytes_and_leaves_no_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");

    let error = board.upload(card, "evil.png", SCRIPT).expect_err("script");

    assert_eq!(error, refused(AttachmentRule::ContentNotOfType));
    assert_eq!(board.files.file_count(), 0);
    assert_eq!(board.store.attachments(card), Ok(Vec::new()));
}

#[test]
fn fewer_bytes_than_announced_are_refused_and_leave_no_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let pending = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "a.txt", 10))
        .expect("begin");
    board.write.run(&pending, b"1234").expect("part");

    let error = board.finish.run(pending).expect_err("short");

    assert_eq!(error, refused(AttachmentRule::SizeMismatch));
    assert_eq!(board.files.file_count(), 0);
}

#[test]
fn a_name_with_path_parts_is_kept_as_a_name_and_the_file_under_its_id() {
    let board = AttachmentBoard::new();
    let card = board.card("card");

    let kept = board
        .upload(card, "../../x.png", PNG_START)
        .expect("kept")
        .attachment;

    assert_eq!(kept.name.as_str(), "../../x.png");
    assert_eq!(board.files.kept_ids(), [kept.id]);
}

#[test]
fn the_cap_is_checked_again_when_the_file_is_kept() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    for number in 0..ATTACHMENT_CAP - 1 {
        board
            .upload(card, &format!("file-{number}.png"), PNG_START)
            .expect("within the cap");
    }
    let size = PNG_START.len() as u64;
    let first = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "first.png", size))
        .expect("begin first");
    let second = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "second.png", size))
        .expect("begin second");
    for pending in [&first, &second] {
        board.write.run(pending, PNG_START).expect("bytes");
    }

    board.finish.run(first).expect("the 20th");
    let error = board.finish.run(second).expect_err("the 21st");

    assert_eq!(
        error,
        refused(AttachmentRule::CardFull {
            cap: ATTACHMENT_CAP
        })
    );
    assert_eq!(board.files.file_count(), ATTACHMENT_CAP as usize);
}

#[test]
fn a_card_deleted_during_the_upload_leaves_no_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let pending = board
        .begin
        .run(&AttachmentBoard::begin_input(
            card,
            "a.png",
            PNG_START.len() as u64,
        ))
        .expect("begin");
    board.write.run(&pending, PNG_START).expect("bytes");
    board.store.delete(card).expect("delete");

    let error = board.finish.run(pending).expect_err("gone");

    assert_eq!(error, BoardApplicationError::NotFound);
    assert_eq!(board.files.file_count(), 0);
}

/// A second handle on the same upload, as a late sender would still hold.
fn same_upload(pending: &PendingUpload) -> PendingUpload {
    PendingUpload {
        id: pending.id,
        card_id: pending.card_id,
        name: pending.name.clone(),
        kind: pending.kind,
        size: pending.size,
        author: pending.author.clone(),
    }
}

#[test]
fn a_failed_commit_leaves_no_file_and_no_row() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    board.files.fail_commit();

    let error = board
        .upload(card, "a.png", PNG_START)
        .expect_err("commit fails");

    assert!(matches!(error, BoardApplicationError::Storage { .. }));
    assert_eq!(board.files.file_count(), 0);
    assert_eq!(board.store.attachments(card), Ok(Vec::new()));
}

#[test]
fn a_row_that_fails_after_the_commit_removes_the_kept_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    board.store.fail_attachment_add();

    let error = board
        .upload(card, "a.png", PNG_START)
        .expect_err("row fails");

    assert!(matches!(error, BoardApplicationError::Storage { .. }));
    assert_eq!(board.files.file_count(), 0);
}

#[test]
fn a_second_finish_and_a_part_after_the_finish_leave_the_kept_file() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let size = PNG_START.len() as u64;
    let pending = board
        .begin
        .run(&AttachmentBoard::begin_input(card, "a.png", size))
        .expect("begin");
    board.write.run(&pending, PNG_START).expect("bytes");
    let late = same_upload(&pending);
    let kept = board.finish.run(pending).expect("finish").attachment;

    board.write.run(&late, b"late").expect_err("late part");
    board.finish.run(late).expect_err("second finish");

    assert_eq!(board.files.kept_ids(), [kept.id]);
    assert_eq!(board.files.part_ids(), Vec::new());
    assert_eq!(board.store.attachments(card), Ok(vec![kept]));
}

#[test]
fn a_text_file_is_kept_without_reading_its_bytes() {
    let board = AttachmentBoard::new();
    let card = board.card("card");

    board.upload(card, "notes.txt", b"plain").expect("kept");
    board.upload(card, "bundle.zip", ZIP_START).expect("kept");

    assert_eq!(board.files.start_reads(), 0);
}
