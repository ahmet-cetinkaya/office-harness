// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::{CardNote, CardStatus, CardTitle, Changer};

fn card(number: u128, status: CardStatus, seq: i64) -> Card {
    Card {
        id: CardId::from_u128(number),
        title: CardTitle::parse("task").expect("title"),
        note: CardNote::parse("").expect("note"),
        status,
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
        seq,
        version: 1,
        revision: 1,
        created_at: None,
        changed_at: None,
        comment_count: 0,
        attachment_count: 0,
    }
}

#[test]
fn ranks_by_seq_inside_the_column_whatever_the_list_order() {
    let cards = [
        card(1, CardStatus::Doing, 9),
        card(2, CardStatus::Todo, 2),
        card(3, CardStatus::Doing, 4),
        card(4, CardStatus::Doing, 7),
    ];
    let place = place_of(&cards, CardId::from_u128(4));
    assert_eq!(place, Some(Place { rank: 2, count: 3 }));
}

#[test]
fn the_last_moved_card_is_last_in_its_column() {
    let cards = [card(1, CardStatus::Done, 1), card(2, CardStatus::Done, 5)];
    let place = place_of(&cards, CardId::from_u128(2));
    assert_eq!(place, Some(Place { rank: 2, count: 2 }));
}

#[test]
fn a_missing_card_has_no_place() {
    assert_eq!(place_of(&[], CardId::from_u128(1)), None);
}
