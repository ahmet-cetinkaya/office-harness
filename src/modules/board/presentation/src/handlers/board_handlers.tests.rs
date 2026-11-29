// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_application::common::errors::BoardApplicationError;
use board_application::common::interfaces::BoardStore;
use board_application::common::models::{CardSummary, NewCard};
use board_application::services::BoardLock;
use board_domain::Card;
use serde_json::{Map, Value, json};
use wire::ErrorCode;

use super::*;
use crate::contracts::refuse_unknown_fields;

const DISK_FULL_TEXT: &str = "database or disk is full";

#[derive(Default)]
struct MemoryCards {
    cards: Mutex<Vec<(Card, String)>>,
    disk_is_full: bool,
}

impl MemoryCards {
    fn rows(&self) -> MutexGuard<'_, Vec<(Card, String)>> {
        self.cards.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn next_seq(&self) -> i64 {
        self.rows()
            .iter()
            .map(|(card, _)| card.seq)
            .max()
            .unwrap_or(0)
            + 1
    }

    fn disk_check(&self) -> Result<(), BoardApplicationError> {
        if self.disk_is_full {
            return Err(BoardApplicationError::Storage {
                message: DISK_FULL_TEXT.to_owned(),
                is_disk_failure: true,
            });
        }
        Ok(())
    }
}

impl BoardStore for MemoryCards {
    fn list(&self) -> Result<Vec<CardSummary>, BoardApplicationError> {
        Ok(self
            .rows()
            .iter()
            .map(|(card, _)| card.clone().into())
            .collect())
    }

    fn get(&self, id: CardId) -> Result<Option<Card>, BoardApplicationError> {
        Ok(self
            .rows()
            .iter()
            .find(|(card, _)| card.id == id)
            .map(|(card, _)| card.clone()))
    }

    fn find_by_key(&self, request_key: &str) -> Result<Option<Card>, BoardApplicationError> {
        Ok(self
            .rows()
            .iter()
            .find(|(_, key)| key == request_key)
            .map(|(card, _)| card.clone()))
    }

    fn insert(&self, new_card: &NewCard) -> Result<Card, BoardApplicationError> {
        self.disk_check()?;
        let card = Card {
            id: new_card.id,
            title: new_card.title.clone(),
            note: new_card.note.clone(),
            status: new_card.status,
            seq: self.next_seq(),
            version: 1,
        };
        self.rows()
            .push((card.clone(), new_card.request_key.clone()));
        Ok(card)
    }

    fn update_status(
        &self,
        id: CardId,
        status: CardStatus,
    ) -> Result<Option<Card>, BoardApplicationError> {
        self.disk_check()?;
        let seq = self.next_seq();
        let mut rows = self.rows();
        let Some((card, _)) = rows.iter_mut().find(|(card, _)| card.id == id) else {
            return Ok(None);
        };
        card.status = status;
        card.seq = seq;
        card.version += 1;
        Ok(Some(card.clone()))
    }

    fn count(&self) -> Result<u32, BoardApplicationError> {
        Ok(u32::try_from(self.rows().len()).unwrap_or(u32::MAX))
    }
}

fn handlers_over(store: MemoryCards) -> BoardHandlers {
    let store: Arc<dyn BoardStore> = Arc::new(store);
    let lock = BoardLock::default();
    BoardHandlers::new(
        ListBoard::new(Arc::clone(&store)),
        GetCard::new(Arc::clone(&store)),
        CreateCard::new(Arc::clone(&store), lock.clone()),
        MoveCard::new(store, lock),
    )
}

fn request(kind: &str, fields: &Value) -> Request {
    Request {
        id: 7,
        kind: kind.to_owned(),
        fields: fields.as_object().cloned().unwrap_or_else(Map::new),
    }
}

fn create_body(title: &str, key: &str) -> Value {
    json!({"title": title, "note": "a note", "status": "todo", "request_key": key})
}

fn answer(handled: &Handled) -> Value {
    serde_json::from_str(&handled.response.encode()).expect("json")
}

fn created_id(handlers: &BoardHandlers, title: &str) -> String {
    let handled = handlers.handle(&request(CREATE, &create_body(title, title)));
    answer(&handled)["result"]["card"]["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

#[test]
fn a_created_card_answers_without_its_note_and_publishes_one_event() {
    let handlers = handlers_over(MemoryCards::default());

    let handled = handlers.handle(&request(CREATE, &create_body("Write", "k1")));

    let body = answer(&handled);
    assert_eq!(body["ok"], true);
    assert_eq!(body["result"]["repeated"], false);
    assert_eq!(body["result"]["card"]["title"], "Write");
    assert_eq!(body["result"]["card"]["version"], 1);
    assert!(body["result"]["card"].get("note").is_none());
    assert_eq!(handled.events.len(), 1);
    let event: Value = serde_json::from_str(&handled.events[0].encode()).expect("json");
    assert_eq!(event["type"], "board.card_changed");
    assert!(event["card"].get("note").is_none());
}

#[test]
fn a_repeated_key_answers_the_stored_card_and_publishes_nothing() {
    let handlers = handlers_over(MemoryCards::default());
    drop(handlers.handle(&request(CREATE, &create_body("Write", "k1"))));

    let handled = handlers.handle(&request(CREATE, &create_body("Other", "k1")));

    let body = answer(&handled);
    assert_eq!(body["result"]["repeated"], true);
    assert_eq!(body["result"]["card"]["title"], "Write");
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn the_list_has_no_notes_and_get_has_one() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let listed = answer(&handlers.handle(&request(LIST, &json!({}))));
    let got = answer(&handlers.handle(&request(GET, &json!({"card_id": id}))));

    assert!(listed["result"]["cards"][0].get("note").is_none());
    assert_eq!(got["result"]["card"]["note"], "a note");
}

#[test]
fn a_move_publishes_one_event_and_an_own_column_move_none() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let moved = handlers.handle(&request(
        MOVE,
        &json!({"card_id": id, "status": "doing", "expected_version": 1}),
    ));
    let same = handlers.handle(&request(
        MOVE,
        &json!({"card_id": id, "status": "doing", "expected_version": 1}),
    ));

    assert_eq!(answer(&moved)["result"]["changed"], true);
    assert_eq!(answer(&moved)["result"]["card"]["version"], 2);
    assert_eq!(moved.events.len(), 1);
    assert_eq!(answer(&same)["result"]["changed"], false);
    assert_eq!(same.events.len(), 0);
}

#[test]
fn a_stale_move_is_a_conflict_that_carries_the_current_card() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");
    drop(handlers.handle(&request(
        MOVE,
        &json!({"card_id": id, "status": "doing", "expected_version": 1}),
    )));

    let handled = handlers.handle(&request(
        MOVE,
        &json!({"card_id": id, "status": "done", "expected_version": 1}),
    ));

    let body = answer(&handled);
    assert_eq!(body["error"]["code"], "conflict");
    assert_eq!(body["error"]["fields"]["current"]["status"], "doing");
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_broken_rule_names_its_field_and_its_rule() {
    let handlers = handlers_over(MemoryCards::default());

    let blank = answer(&handlers.handle(&request(CREATE, &create_body("  ", "k1"))));

    assert_eq!(blank["error"]["code"], "invalid");
    assert_eq!(blank["error"]["fields"][0]["field"], "title");
    assert_eq!(blank["error"]["fields"][0]["rule"], "blank");
}

#[test]
fn bad_fields_are_invalid_and_a_missing_card_is_not_found() {
    let handlers = handlers_over(MemoryCards::default());
    let missing = "00000000-0000-0000-0000-000000000001";
    let code_of = |kind: &str, body: &Value| {
        answer(&handlers.handle(&request(kind, body)))["error"]["code"].clone()
    };

    assert_eq!(code_of(GET, &json!({"card_id": "nope"})), "invalid");
    assert_eq!(code_of(GET, &json!({"card_id": missing})), "not_found");
    assert_eq!(
        code_of(
            MOVE,
            &json!({"card_id": missing, "status": "later", "expected_version": 1})
        ),
        "invalid"
    );
    assert_eq!(
        code_of(MOVE, &json!({"card_id": missing, "status": "done"})),
        "invalid"
    );
    assert_eq!(
        code_of(
            MOVE,
            &json!({"card_id": missing, "status": "done", "expected_version": 1})
        ),
        "not_found"
    );
}

#[test]
fn a_disk_failure_answers_internal_and_carries_the_alert_text() {
    let handlers = handlers_over(MemoryCards {
        disk_is_full: true,
        ..MemoryCards::default()
    });

    let handled = handlers.handle(&request(CREATE, &create_body("Write", "k1")));

    assert_eq!(answer(&handled)["error"]["code"], "internal");
    assert!(
        handled
            .disk_failure
            .as_deref()
            .is_some_and(|text| text.contains(DISK_FULL_TEXT))
    );
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_field_that_the_request_does_not_take_is_refused() {
    let list = request(LIST, &json!({"limit": 5}));
    let moving = request(MOVE, &json!({"card_id": "x", "expected_versoin": 1}));
    let create = request(CREATE, &create_body("Write", "k1"));

    assert_eq!(
        refuse_unknown_fields(&list),
        Err("limit is not a field of board.list".to_owned())
    );
    assert!(refuse_unknown_fields(&moving).is_err());
    assert_eq!(refuse_unknown_fields(&create), Ok(()));
}

#[test]
fn an_unknown_board_request_is_not_found() {
    let handlers = handlers_over(MemoryCards::default());

    let handled = handlers.handle(&request("board.delete", &json!({})));

    assert_eq!(
        answer(&handled)["error"]["code"],
        ErrorCode::NotFound.as_str()
    );
}
