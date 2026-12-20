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
        required_assignee: None,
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

#[test]
fn keeps_the_comment_only_while_the_required_agent_holds_the_card() {
    let store = MemoryStore::shared();
    let directory = MemoryDirectory::shared();
    directory.add_agent("agent-1");
    let lock = BoardLock::default();
    let create = CreateCard::new(store.clone(), directory, lock.clone());
    let add = AddComment::new(store.clone(), lock);
    let card = create
        .run(&CreateCardInput {
            title: "card".to_owned(),
            note: String::new(),
            status: CardStatus::Todo,
            project_id: None,
            assignee_id: Some("agent-1".to_owned()),
            changer: Changer::Person,
            request_key: "key".to_owned(),
        })
        .expect("create")
        .card;
    let bound_to = |agent: &str| AddCommentInput {
        required_assignee: Some(agent.to_owned()),
        ..person_comment(card.id, "hello")
    };

    assert_eq!(
        add.run(&bound_to("agent-2")).expect_err("not the assignee"),
        BoardApplicationError::NotAssignee
    );
    assert_eq!(store.comments(card.id), Ok(Vec::new()));
    add.run(&bound_to("agent-1")).expect("the assignee");
    assert_eq!(store.comments(card.id).expect("comments").len(), 1);
}

#[test]
fn a_card_with_no_assignee_refuses_a_required_agent() {
    let (add, create, _store) = board();
    let id = card_id(&create);
    let input = AddCommentInput {
        required_assignee: Some("agent-1".to_owned()),
        ..person_comment(id, "hello")
    };
    assert_eq!(
        add.run(&input).expect_err("no assignee"),
        BoardApplicationError::NotAssignee
    );
}
