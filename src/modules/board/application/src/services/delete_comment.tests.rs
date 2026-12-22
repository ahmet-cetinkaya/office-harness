// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{ActivityKind, CardId, CardStatus, CommentAuthor};

use super::*;
use crate::services::{AddComment, AddCommentInput, CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryStore};

fn board() -> (DeleteComment, AddComment, CardId, Arc<MemoryStore>) {
    let store = MemoryStore::shared();
    let lock = BoardLock::default();
    let create = CreateCard::new(store.clone(), MemoryDirectory::shared(), lock.clone());
    let card_id = create
        .run(&CreateCardInput {
            title: "card".to_owned(),
            note: String::new(),
            status: CardStatus::Todo,
            project_id: None,
            assignee_id: None,
            changer: Changer::Person,
            request_key: "key".to_owned(),
        })
        .expect("create")
        .card
        .id;
    (
        DeleteComment::new(store.clone(), lock.clone()),
        AddComment::new(store.clone(), lock),
        card_id,
        store,
    )
}

#[test]
fn removes_the_comment_and_returns_it_as_it_was() {
    let (delete, add, card_id, store) = board();
    let added = add
        .run(&AddCommentInput {
            card_id,
            text: "remove me".to_owned(),
            author: CommentAuthor::Person,
            mention_ids: Vec::new(),
            required_assignee: None,
            request_key: None,
        })
        .expect("add")
        .comment;
    let removed = delete
        .run(&DeleteCommentInput {
            id: added.id,
            remover: Changer::Person,
        })
        .expect("delete");
    assert_eq!(removed.comment, added);
    assert_eq!(removed.activity.kind, ActivityKind::CommentRemoved);
    assert_eq!(removed.activity.actor, Changer::Person);
    assert_eq!(store.comment(added.id), Ok(None));
}

#[test]
fn a_second_delete_answers_comment_gone() {
    let (delete, add, card_id, _store) = board();
    let added = add
        .run(&AddCommentInput {
            card_id,
            text: "remove me".to_owned(),
            author: CommentAuthor::Person,
            mention_ids: Vec::new(),
            required_assignee: None,
            request_key: None,
        })
        .expect("add")
        .comment;
    let input = DeleteCommentInput {
        id: added.id,
        remover: Changer::Person,
    };
    delete.run(&input).expect("first");
    assert_eq!(
        delete.run(&input).expect_err("second"),
        BoardApplicationError::CommentGone
    );
}
