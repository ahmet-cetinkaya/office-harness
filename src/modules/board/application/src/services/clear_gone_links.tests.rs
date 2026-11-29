// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{CardId, CardStatus, Changer};

use super::*;
use crate::services::{CreateCard, CreateCardInput};
use crate::test_support::{MemoryDirectory, MemoryStore};

struct Board {
    store: Arc<MemoryStore>,
    directory: Arc<MemoryDirectory>,
    create: CreateCard,
    clear: ClearGoneLinks,
}

fn board() -> Board {
    let store = MemoryStore::shared();
    let directory = MemoryDirectory::shared();
    directory.add_agent("agent-1");
    directory.add_agent("agent-2");
    directory.add_project("project-1");
    let lock = BoardLock::default();
    Board {
        create: CreateCard::new(store.clone(), directory.clone(), lock.clone()),
        clear: ClearGoneLinks::new(store.clone(), directory.clone(), lock),
        store,
        directory,
    }
}

impl Board {
    fn card(&self, title: &str, project: Option<&str>, agent: Option<&str>) -> CardSummary {
        self.create
            .run(&CreateCardInput {
                title: title.to_owned(),
                note: String::new(),
                status: CardStatus::Doing,
                project_id: project.map(str::to_owned),
                assignee_id: agent.map(str::to_owned),
                changer: Changer::Person,
                request_key: format!("key-{title}"),
            })
            .expect("create")
            .card
    }

    fn stored(&self, id: CardId) -> board_domain::Card {
        self.store.get(id).expect("get").expect("card")
    }
}

#[test]
fn clears_the_assignee_of_every_card_of_a_gone_agent_and_keeps_the_rest() {
    let board = board();
    let cards: Vec<_> = (0..3)
        .map(|number| {
            board.card(
                &format!("task {number}"),
                Some("project-1"),
                Some("agent-1"),
            )
        })
        .collect();
    let other = board.card("other", Some("project-1"), Some("agent-2"));
    board.directory.remove_agent("agent-1");

    let cleared = board.clear.run().expect("clear");
    assert_eq!(cleared.len(), 3);
    for before in &cards {
        let after = board.stored(before.id);
        assert_eq!(after.assignee_id, None);
        assert_eq!(after.project_id.as_deref(), Some("project-1"));
        assert_eq!(after.status, CardStatus::Doing);
        assert_eq!(after.seq, before.seq);
        assert_eq!(after.version, before.version);
        assert_eq!(after.revision, before.revision + 1);
        assert_eq!(after.changer, Changer::Office);
    }
    let untouched = board.stored(other.id);
    assert_eq!(untouched.assignee_id.as_deref(), Some("agent-2"));
    assert_eq!(untouched.revision, other.revision);
}

#[test]
fn clears_the_project_of_a_gone_project() {
    let board = board();
    let card = board.card("task", Some("project-1"), None);
    board.directory.remove_project("project-1");
    board.clear.run().expect("clear");
    assert_eq!(board.stored(card.id).project_id, None);
}

#[test]
fn clears_both_links_of_one_card_in_one_change() {
    let board = board();
    let card = board.card("task", Some("project-1"), Some("agent-1"));
    board.directory.remove_project("project-1");
    board.directory.remove_agent("agent-1");
    let cleared = board.clear.run().expect("clear");
    assert_eq!(cleared.len(), 1);
    assert_eq!(board.stored(card.id).revision, card.revision + 1);
}

#[test]
fn clearing_nothing_returns_nothing_and_changes_nothing() {
    let board = board();
    let card = board.card("task", Some("project-1"), Some("agent-1"));
    assert_eq!(board.clear.run(), Ok(Vec::new()));
    assert_eq!(board.stored(card.id).revision, card.revision);
}

#[test]
fn an_unreadable_office_clears_nothing() {
    let board = board();
    let card = board.card("task", Some("project-1"), Some("agent-1"));
    board.directory.break_reads();
    assert!(matches!(
        board.clear.run(),
        Err(BoardApplicationError::Storage { .. })
    ));
    assert_eq!(
        board.stored(card.id).assignee_id.as_deref(),
        Some("agent-1")
    );
}
