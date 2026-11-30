// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{ASSIGNEE_FIELD, NOTE_FIELD, PROJECT_FIELD, TITLE_FIELD};

use super::*;
use crate::services::{CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryStore};

struct Board {
    store: Arc<MemoryStore>,
    directory: Arc<MemoryDirectory>,
    create: CreateCard,
    update: UpdateCard,
}

fn board() -> Board {
    let store = MemoryStore::shared();
    let directory = MemoryDirectory::shared();
    directory.add_project("project-1");
    directory.add_project("project-2");
    directory.add_agent("agent-1");
    let lock = BoardLock::default();
    Board {
        create: CreateCard::new(store.clone(), directory.clone(), lock.clone()),
        update: UpdateCard::new(store.clone(), directory.clone(), lock),
        store,
        directory,
    }
}

impl Board {
    fn card(&self, title: &str) -> CardSummary {
        let input = CreateCardInput {
            title: title.to_owned(),
            note: "note".to_owned(),
            status: CardStatus::Todo,
            project_id: Some("project-1".to_owned()),
            assignee_id: Some("agent-1".to_owned()),
            changer: Changer::Person,
            request_key: format!("key-{title}"),
        };
        self.create.run(&input).expect("create").card
    }

    fn stored(&self, id: CardId) -> board_domain::Card {
        self.store.get(id).expect("get").expect("card")
    }
}

fn edit(card: &CardSummary) -> UpdateCardInput {
    UpdateCardInput {
        id: card.id,
        expected_version: card.version,
        title: None,
        note: None,
        status: None,
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
    }
}

#[test]
fn edits_every_field_and_raises_the_version_and_the_revision() {
    let board = board();
    let card = board.card("task");
    let updated = board
        .update
        .run(UpdateCardInput {
            title: Some("new title".to_owned()),
            note: Some("new note".to_owned()),
            status: Some(CardStatus::Blocked),
            project_id: Some(Some("project-2".to_owned())),
            assignee_id: Some(None),
            changer: Changer::Agent {
                name: "Lead".to_owned(),
            },
            ..edit(&card)
        })
        .expect("update");
    assert!(updated.changed);
    let stored = board.stored(card.id);
    assert_eq!(stored.title.as_str(), "new title");
    assert_eq!(stored.note.as_str(), "new note");
    assert_eq!(stored.status, CardStatus::Blocked);
    assert_eq!(stored.project_id.as_deref(), Some("project-2"));
    assert_eq!(stored.assignee_id, None);
    assert_eq!(stored.changer.name(), Some("Lead"));
    assert_eq!((stored.version, stored.revision), (2, 2));
}

#[test]
fn a_status_change_takes_the_last_place_and_a_title_edit_keeps_the_place() {
    let board = board();
    let first = board.card("first");
    let second = board.card("second");
    let titled = board
        .update
        .run(UpdateCardInput {
            title: Some("renamed".to_owned()),
            ..edit(&first)
        })
        .expect("title");
    assert_eq!(titled.card.seq, first.seq);
    let moved = board
        .update
        .run(UpdateCardInput {
            status: Some(CardStatus::Done),
            expected_version: titled.card.version,
            ..edit(&first)
        })
        .expect("status");
    assert!(moved.card.seq > second.seq);
}

#[test]
fn names_every_failing_field_and_keeps_nothing() {
    let board = board();
    let card = board.card("task");
    let error = board
        .update
        .run(UpdateCardInput {
            title: Some("  ".to_owned()),
            note: Some("\u{7}".to_owned()),
            project_id: Some(Some("gone".to_owned())),
            assignee_id: Some(Some("gone".to_owned())),
            ..edit(&card)
        })
        .expect_err("invalid");
    let BoardApplicationError::Invalid(rules) = error else {
        panic!("expected Invalid");
    };
    let fields: Vec<_> = rules.iter().map(|rule| rule.field).collect();
    assert_eq!(
        fields,
        [TITLE_FIELD, NOTE_FIELD, PROJECT_FIELD, ASSIGNEE_FIELD]
    );
    assert_eq!(board.stored(card.id).title.as_str(), "task");
    assert_eq!(board.stored(card.id).version, 1);
}

#[test]
fn a_stale_version_is_refused_with_the_current_card() {
    let board = board();
    let card = board.card("task");
    board
        .update
        .run(UpdateCardInput {
            title: Some("first edit".to_owned()),
            ..edit(&card)
        })
        .expect("first");
    let error = board
        .update
        .run(UpdateCardInput {
            title: Some("second edit".to_owned()),
            ..edit(&card)
        })
        .expect_err("stale");
    let BoardApplicationError::Conflict { current } = error else {
        panic!("expected Conflict");
    };
    assert_eq!(current.title.as_str(), "first edit");
    assert_eq!(board.stored(card.id).title.as_str(), "first edit");
}

#[test]
fn a_stale_edit_that_changes_nothing_is_still_refused() {
    let board = board();
    let card = board.card("task");
    board
        .update
        .run(UpdateCardInput {
            note: Some("other".to_owned()),
            ..edit(&card)
        })
        .expect("first");
    let error = board
        .update
        .run(UpdateCardInput {
            title: Some("task".to_owned()),
            ..edit(&card)
        })
        .expect_err("stale");
    assert!(matches!(error, BoardApplicationError::Conflict { .. }));
}

#[test]
fn an_edit_that_repeats_the_card_answers_no_change_and_keeps_the_version() {
    let board = board();
    let card = board.card("task");
    let updated = board
        .update
        .run(UpdateCardInput {
            title: Some("task".to_owned()),
            note: Some("note".to_owned()),
            status: Some(CardStatus::Todo),
            project_id: Some(Some("project-1".to_owned())),
            assignee_id: Some(Some("agent-1".to_owned())),
            ..edit(&card)
        })
        .expect("update");
    assert!(!updated.changed);
    assert_eq!(board.stored(card.id).version, 1);
}

#[test]
fn a_link_that_the_save_does_not_send_never_blocks_it() {
    let board = board();
    let card = board.card("task");
    board.directory.remove_agent("agent-1");
    board.directory.remove_project("project-1");
    let updated = board
        .update
        .run(UpdateCardInput {
            title: Some("renamed".to_owned()),
            ..edit(&card)
        })
        .expect("update");
    assert!(updated.changed);
}

#[test]
fn a_link_that_the_save_sets_to_something_gone_is_refused_but_a_clear_is_kept() {
    let board = board();
    let card = board.card("task");
    board.directory.remove_agent("agent-1");
    let error = board
        .update
        .run(UpdateCardInput {
            assignee_id: Some(Some("agent-2".to_owned())),
            ..edit(&card)
        })
        .expect_err("gone");
    assert!(matches!(error, BoardApplicationError::Invalid(_)));
    let cleared = board
        .update
        .run(UpdateCardInput {
            assignee_id: Some(None),
            ..edit(&card)
        })
        .expect("clear");
    assert_eq!(cleared.card.assignee_id, None);
}

#[test]
fn a_missing_card_is_not_found() {
    let board = board();
    let card = board.card("task");
    let error = board
        .update
        .run(UpdateCardInput {
            id: CardId::from_u128(9),
            ..edit(&card)
        })
        .expect_err("missing");
    assert_eq!(error, BoardApplicationError::NotFound);
}

#[test]
fn an_unreadable_office_is_a_storage_failure_not_a_pass() {
    let board = board();
    let card = board.card("task");
    board.directory.break_reads();
    let error = board
        .update
        .run(UpdateCardInput {
            project_id: Some(Some("project-2".to_owned())),
            ..edit(&card)
        })
        .expect_err("unreadable");
    assert!(matches!(error, BoardApplicationError::Storage { .. }));
    assert_eq!(board.stored(card.id).version, 1);
}

#[test]
fn a_version_that_the_card_never_had_is_refused_like_a_stale_one() {
    let board = board();
    let card = board.card("task");
    let error = board
        .update
        .run(UpdateCardInput {
            expected_version: card.version + 1000,
            title: Some("ahead".to_owned()),
            ..edit(&card)
        })
        .expect_err("ahead");
    assert!(matches!(error, BoardApplicationError::Conflict { .. }));
    assert_eq!(board.stored(card.id).title.as_str(), "task");
}
