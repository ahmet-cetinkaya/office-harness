// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::services::{BoardLock, CreateCard, CreateCardInput, ListBoard};
use crate::test_support::{MemoryDirectory, MemoryStore};
use board_domain::{CardStatus, Changer};

#[test]
fn the_list_has_no_notes_and_get_has_the_note() {
    let store = MemoryStore::shared();
    let create = CreateCard::new(
        store.clone(),
        MemoryDirectory::shared(),
        BoardLock::default(),
    );
    let created = create
        .run(&CreateCardInput {
            title: "task".to_owned(),
            note: "the full note".to_owned(),
            status: CardStatus::Blocked,
            project_id: None,
            assignee_id: None,
            changer: Changer::Person,
            request_key: "key-1".to_owned(),
        })
        .expect("create");

    let listed = ListBoard::new(store.clone()).run().expect("list");
    assert_eq!(listed, vec![created.card.clone()]);

    let card = GetCard::new(store).run(created.card.id).expect("get");
    assert_eq!(card.note.as_str(), "the full note");
}

#[test]
fn a_missing_card_is_not_found() {
    let error = GetCard::new(MemoryStore::shared())
        .run(CardId::from_u128(1))
        .expect_err("missing");
    assert_eq!(error, BoardApplicationError::NotFound);
}

#[test]
fn the_page_holds_the_card_and_its_comments_oldest_first() {
    use crate::services::{AddComment, AddCommentInput};
    use board_domain::CommentAuthor;

    let store = MemoryStore::shared();
    let created = CreateCard::new(
        store.clone(),
        MemoryDirectory::shared(),
        BoardLock::default(),
    )
    .run(&CreateCardInput {
        title: "task".to_owned(),
        note: "the full note".to_owned(),
        status: CardStatus::Todo,
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
        request_key: "key-1".to_owned(),
    })
    .expect("create");
    let add = AddComment::new(
        store.clone(),
        MemoryDirectory::shared(),
        BoardLock::default(),
    );
    for text in ["first", "second"] {
        add.run(&AddCommentInput {
            card_id: created.card.id,
            text: text.to_owned(),
            author: CommentAuthor::Person,
            required_assignee: None,
            request_key: None,
        })
        .expect("comment");
    }

    let page = GetCard::new(store).page(created.card.id).expect("page");

    assert_eq!(page.card.note.as_str(), "the full note");
    let texts: Vec<&str> = page.comments.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, ["first", "second"]);
}
