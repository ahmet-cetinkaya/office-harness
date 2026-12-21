// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::{CardId, Changer};

fn card() -> Card {
    Card {
        id: CardId::from_u128(1),
        title: CardTitle::parse("task").expect("title"),
        note: CardNote::parse("note").expect("note"),
        status: CardStatus::Todo,
        project_id: Some("project".to_owned()),
        assignee_id: None,
        changer: Changer::Person,
        seq: 1,
        version: 1,
        revision: 1,
        created_at: None,
        changed_at: None,
        comment_count: 0,
        attachment_count: 0,
    }
}

#[test]
fn a_patch_that_repeats_the_card_is_empty() {
    let card = card();
    let patch = CardPatch {
        title: Some(card.title.clone()),
        note: Some(card.note.clone()),
        status: Some(card.status),
        project_id: Some(card.project_id.clone()),
        assignee_id: Some(None),
    };
    assert!(patch.without_unchanged(&card).is_empty());
}

#[test]
fn a_patch_keeps_only_the_fields_that_differ() {
    let card = card();
    let patch = CardPatch {
        title: Some(CardTitle::parse("other").expect("title")),
        note: Some(card.note.clone()),
        status: Some(CardStatus::Done),
        project_id: Some(None),
        assignee_id: Some(Some("agent".to_owned())),
    };
    let kept = patch.without_unchanged(&card);
    assert!(kept.title.is_some());
    assert_eq!(kept.note, None);
    assert_eq!(kept.status, Some(CardStatus::Done));
    assert_eq!(kept.project_id, Some(None));
    assert_eq!(kept.assignee_id, Some(Some("agent".to_owned())));
}

#[test]
fn an_empty_patch_is_empty() {
    assert!(CardPatch::default().is_empty());
}
