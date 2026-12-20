// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{
    BoardRule, COMMENT_CAP, COMMENT_MAX_CHARS, COMMENT_TEXT_FIELD, CardId, CardStatus, Changer,
    TextRule,
};

use super::*;
use crate::services::{CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryStore};

fn board() -> (AddComment, CreateCard, Arc<MemoryStore>) {
    let store = MemoryStore::shared();
    let lock = BoardLock::default();
    let create = CreateCard::new(store.clone(), MemoryDirectory::shared(), lock.clone());
    (AddComment::new(store.clone(), lock), create, store)
}

fn card_id(create: &CreateCard) -> CardId {
    create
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
        .id
}

fn person_comment(card_id: CardId, text: &str) -> AddCommentInput {
    AddCommentInput {
        card_id,
        text: text.to_owned(),
        author: CommentAuthor::Person,
        mention_ids: Vec::new(),
    }
}

fn invalid(rule: TextRule) -> BoardApplicationError {
    BoardApplicationError::Invalid(vec![BoardRule {
        field: COMMENT_TEXT_FIELD,
        rule,
    }])
}

#[test]
fn keeps_the_comment_and_leaves_the_version_and_revision() {
    let (add, create, store) = board();
    let id = card_id(&create);
    let before = store.get(id).expect("get").expect("card");
    let comment = add.run(&person_comment(id, "looks good")).expect("add");
    assert_eq!(comment.text.as_str(), "looks good");
    assert_eq!(comment.author, CommentAuthor::Person);
    let after = store.get(id).expect("get").expect("card");
    assert_eq!(
        (after.version, after.revision),
        (before.version, before.revision)
    );
    assert_eq!(after.comment_count, 1);
}

#[test]
fn keeps_4000_characters_and_refuses_4001_naming_the_rule() {
    let (add, create, _store) = board();
    let id = card_id(&create);
    add.run(&person_comment(id, &"a".repeat(COMMENT_MAX_CHARS)))
        .expect("4000");
    assert_eq!(
        add.run(&person_comment(id, &"a".repeat(COMMENT_MAX_CHARS + 1)))
            .expect_err("4001"),
        invalid(TextRule::TooLong {
            max: COMMENT_MAX_CHARS
        })
    );
}

#[test]
fn refuses_blank_text() {
    let (add, create, store) = board();
    let id = card_id(&create);
    assert_eq!(
        add.run(&person_comment(id, " \n ")).expect_err("blank"),
        invalid(TextRule::Blank)
    );
    assert_eq!(store.comments(id), Ok(Vec::new()));
}

#[test]
fn refuses_the_501st_comment() {
    let (add, create, store) = board();
    let id = card_id(&create);
    for number in 0..COMMENT_CAP {
        add.run(&person_comment(id, &format!("comment {number}")))
            .expect("within the cap");
    }
    assert_eq!(
        add.run(&person_comment(id, "one too many"))
            .expect_err("501st"),
        BoardApplicationError::CommentCapReached { cap: COMMENT_CAP }
    );
    assert_eq!(store.comments(id).expect("comments").len(), 500);
}

#[test]
fn a_gone_card_answers_not_found() {
    let (add, _create, _store) = board();
    assert_eq!(
        add.run(&person_comment(CardId::from_u128(9), "hello"))
            .expect_err("gone"),
        BoardApplicationError::NotFound
    );
}
