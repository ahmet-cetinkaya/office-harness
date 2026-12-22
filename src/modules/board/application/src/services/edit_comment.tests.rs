// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{BoardRule, COMMENT_TEXT_FIELD, CardId, CardStatus, Changer, TextRule};

use super::*;
use crate::services::{AddComment, AddCommentInput, CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryStore};

fn board() -> (EditComment, AddComment, CardId) {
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
        EditComment::new(store.clone(), MemoryDirectory::shared(), lock.clone()),
        AddComment::new(store, MemoryDirectory::shared(), lock),
        card_id,
    )
}

fn comment_by(add: &AddComment, card_id: CardId, author: CommentAuthor) -> CommentId {
    add.run(&AddCommentInput {
        card_id,
        text: "first".to_owned(),
        author,
        required_assignee: None,
        request_key: None,
    })
    .expect("add")
    .comment
    .id
}

#[test]
fn the_person_edits_their_own_comment_and_it_shows_an_edited_time() {
    let (edit, add, card_id) = board();
    let id = comment_by(&add, card_id, CommentAuthor::Person);
    let edited = edit
        .run(&EditCommentInput {
            id,
            text: "second".to_owned(),
        })
        .expect("edit");
    assert_eq!(edited.text.as_str(), "second");
    assert!(edited.edited_at.is_some());
}

#[test]
fn a_comment_of_an_agent_is_not_edited() {
    let (edit, add, card_id) = board();
    let id = comment_by(
        &add,
        card_id,
        CommentAuthor::Agent {
            agent_id: "agent-1".to_owned(),
            name: "Ada".to_owned(),
        },
    );
    assert_eq!(
        edit.run(&EditCommentInput {
            id,
            text: "second".to_owned()
        })
        .expect_err("not own"),
        BoardApplicationError::NotOwnComment
    );
}

#[test]
fn a_broken_rule_keeps_nothing() {
    let (edit, add, card_id) = board();
    let id = comment_by(&add, card_id, CommentAuthor::Person);
    assert_eq!(
        edit.run(&EditCommentInput {
            id,
            text: "  ".to_owned()
        })
        .expect_err("blank"),
        BoardApplicationError::Invalid(vec![BoardRule {
            field: COMMENT_TEXT_FIELD,
            rule: TextRule::Blank
        }])
    );
}

#[test]
fn a_gone_comment_answers_comment_gone() {
    let (edit, _add, _card_id) = board();
    assert_eq!(
        edit.run(&EditCommentInput {
            id: CommentId::from_u128(9),
            text: "text".to_owned()
        })
        .expect_err("gone"),
        BoardApplicationError::CommentGone
    );
}
