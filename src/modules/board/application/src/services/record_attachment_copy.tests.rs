// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{ActivityKind, AttachmentId, Changer};

use super::*;
use crate::attachment_board::{AttachmentBoard, PNG_START};

fn copy_of(id: AttachmentId) -> AttachmentCopyInput {
    AttachmentCopyInput {
        id,
        copier: Changer::Agent {
            name: "Worker".to_owned(),
        },
        copy_name: format!("{id}-a.png"),
        required_assignee: None,
    }
}

#[test]
fn keeps_one_entry_with_the_copy_name_and_leaves_the_row() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;
    let record = RecordAttachmentCopy::new(board.store.clone(), BoardLock::default());

    let copied = record.run(&copy_of(kept.id)).expect("recorded");

    assert_eq!(copied.entry.kind, ActivityKind::AttachmentCopied);
    assert_eq!(copied.entry.new_value, Some(format!("{}-a.png", kept.id)));
    assert_eq!(copied.attachment, kept);
    assert_eq!(board.store.attachments(card), Ok(vec![kept]));
}

#[test]
fn an_attachment_that_is_gone_is_gone() {
    let board = AttachmentBoard::new();
    let record = RecordAttachmentCopy::new(board.store.clone(), BoardLock::default());

    let error = record
        .run(&copy_of(AttachmentId::from_u128(7)))
        .expect_err("unknown");

    assert_eq!(error, BoardApplicationError::AttachmentGone);
}

#[test]
fn a_card_that_the_required_agent_no_longer_holds_refuses_the_check_and_the_record() {
    let board = AttachmentBoard::new();
    let card = board.card("card");
    let kept = board
        .upload(card, "a.png", PNG_START)
        .expect("kept")
        .attachment;
    let record = RecordAttachmentCopy::new(board.store.clone(), BoardLock::default());
    let bound = AttachmentCopyInput {
        required_assignee: Some("agent-1".to_owned()),
        ..copy_of(kept.id)
    };

    assert_eq!(
        record.check(kept.id, Some("agent-1")),
        Err(BoardApplicationError::NotAssignee)
    );
    assert_eq!(record.run(&bound), Err(BoardApplicationError::NotAssignee));
    assert_eq!(record.check(kept.id, None), Ok(()));
}
