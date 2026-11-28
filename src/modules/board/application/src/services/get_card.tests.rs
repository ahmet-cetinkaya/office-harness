// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::services::{BoardLock, CreateCard, CreateCardInput, ListBoard};
use crate::test_support::MemoryStore;
use board_domain::CardStatus;

#[test]
fn the_list_has_no_notes_and_get_has_the_note() {
    let store = MemoryStore::shared();
    let create = CreateCard::new(store.clone(), BoardLock::default());
    let created = create
        .run(&CreateCardInput {
            title: "task".to_owned(),
            note: "the full note".to_owned(),
            status: CardStatus::Blocked,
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
