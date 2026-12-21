// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_application::common::errors::BoardApplicationError;
use std::collections::HashSet;

use board_application::common::interfaces::{AttachmentFiles, BoardStore, OfficeDirectory};
use board_application::common::models::{
    AttachmentChange, BODY_START_CHARACTERS, CardSummary, NewAttachment, NewCard, NewComment,
};
use board_application::services::BoardLock;
use board_domain::{
    Activity, ActivityKind, Attachment, AttachmentId, Card, CardActivity, CardPatch, Changer,
    Comment, CommentId, CommentText,
};
use serde_json::{Map, Value, json};
use wire::ErrorCode;

use super::*;
use crate::contracts::refuse_unknown_fields;

const DISK_FULL_TEXT: &str = "database or disk is full";
const STORED_AT: i64 = 1_700_000_000_000;
const MISSING_CARD: &str = "00000000-0000-4000-8000-000000000001";

/// The handlers of this module do not move attachment bytes yet, so the files
/// of a card delete are an empty folder.
struct NoFiles;

impl AttachmentFiles for NoFiles {
    fn start(&self, _id: AttachmentId) -> Result<(), BoardApplicationError> {
        Ok(())
    }

    fn append(&self, _id: AttachmentId, bytes: &[u8]) -> Result<u64, BoardApplicationError> {
        Ok(bytes.len() as u64)
    }

    fn part_size(&self, _id: AttachmentId) -> Result<u64, BoardApplicationError> {
        Ok(0)
    }

    fn part_start(
        &self,
        _id: AttachmentId,
        _length: usize,
    ) -> Result<Vec<u8>, BoardApplicationError> {
        Ok(Vec::new())
    }

    fn commit(&self, _id: AttachmentId) -> Result<(), BoardApplicationError> {
        Ok(())
    }

    fn discard_part(&self, _id: AttachmentId) -> Result<(), BoardApplicationError> {
        Ok(())
    }

    fn read(
        &self,
        _id: AttachmentId,
        _offset: u64,
        _length: usize,
    ) -> Result<Option<Vec<u8>>, BoardApplicationError> {
        Ok(None)
    }

    fn remove(&self, _id: AttachmentId) -> Result<(), BoardApplicationError> {
        Ok(())
    }

    fn sweep(&self, _kept: &HashSet<AttachmentId>) -> Result<usize, BoardApplicationError> {
        Ok(0)
    }
}

#[derive(Default)]
struct MemoryCards {
    cards: Mutex<Vec<(Card, String)>>,
    comments: Mutex<Vec<Comment>>,
    comment_keys: Mutex<Vec<(CardId, String, CommentId)>>,
    removals: Mutex<Vec<Activity>>,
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
            project_id: new_card.project_id.clone(),
            assignee_id: new_card.assignee_id.clone(),
            changer: new_card.changer.clone(),
            seq: self.next_seq(),
            version: 1,
            revision: 1,
            created_at: Some(STORED_AT),
            changed_at: Some(STORED_AT),
            comment_count: 0,
        };
        self.rows()
            .push((card.clone(), new_card.request_key.clone()));
        Ok(card)
    }

    fn update(
        &self,
        id: CardId,
        patch: &CardPatch,
        changer: &Changer,
    ) -> Result<Option<Card>, BoardApplicationError> {
        self.disk_check()?;
        let seq = self.next_seq();
        let mut rows = self.rows();
        let Some((card, _)) = rows.iter_mut().find(|(card, _)| card.id == id) else {
            return Ok(None);
        };
        if let Some(title) = &patch.title {
            card.title = title.clone();
        }
        if let Some(note) = &patch.note {
            card.note = note.clone();
        }
        if let Some(status) = patch.status {
            card.status = status;
            card.seq = seq;
        }
        if let Some(project_id) = &patch.project_id {
            card.project_id = project_id.clone();
        }
        if let Some(assignee_id) = &patch.assignee_id {
            card.assignee_id = assignee_id.clone();
        }
        card.changer = changer.clone();
        card.version += 1;
        card.revision += 1;
        Ok(Some(card.clone()))
    }

    fn delete(&self, id: CardId) -> Result<bool, BoardApplicationError> {
        self.disk_check()?;
        let mut rows = self.rows();
        let before = rows.len();
        rows.retain(|(card, _)| card.id != id);
        Ok(rows.len() < before)
    }

    fn clear_gone_links(
        &self,
        live_agent_ids: &HashSet<String>,
        live_project_ids: &HashSet<String>,
    ) -> Result<Vec<Card>, BoardApplicationError> {
        let mut cleared = Vec::new();
        for (card, _) in &mut *self.rows() {
            let gone_agent = card
                .assignee_id
                .as_ref()
                .is_some_and(|id| !live_agent_ids.contains(id));
            let gone_project = card
                .project_id
                .as_ref()
                .is_some_and(|id| !live_project_ids.contains(id));
            if gone_agent || gone_project {
                card.assignee_id = card.assignee_id.take().filter(|_| !gone_agent);
                card.project_id = card.project_id.take().filter(|_| !gone_project);
                card.changer = Changer::Office;
                card.revision += 1;
                cleared.push(card.clone());
            }
        }
        Ok(cleared)
    }

    fn comments(&self, card_id: CardId) -> Result<Vec<Comment>, BoardApplicationError> {
        Ok(self
            .comments
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|comment| comment.card_id == card_id)
            .cloned()
            .collect())
    }

    fn comment(&self, id: CommentId) -> Result<Option<Comment>, BoardApplicationError> {
        Ok(self
            .comments
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|comment| comment.id == id)
            .cloned())
    }

    fn find_comment_by_key(
        &self,
        card_id: CardId,
        request_key: &str,
    ) -> Result<Option<Comment>, BoardApplicationError> {
        let keys = self
            .comment_keys
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let found = keys
            .iter()
            .find(|(card, key, _)| *card == card_id && key == request_key);
        Ok(found.and_then(|(_, _, id)| self.comment(*id).ok().flatten()))
    }

    fn add_comment(&self, comment: &NewComment) -> Result<Comment, BoardApplicationError> {
        if let Some(key) = &comment.request_key {
            self.comment_keys
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((comment.card_id, key.clone(), comment.id));
        }
        let kept = Comment {
            id: comment.id,
            card_id: comment.card_id,
            text: comment.text.clone(),
            author: comment.author.clone(),
            created_at: STORED_AT,
            edited_at: None,
            mention_ids: comment.mention_ids.clone(),
        };
        self.comments
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(kept.clone());
        Ok(kept)
    }

    fn edit_comment(
        &self,
        id: CommentId,
        text: &CommentText,
    ) -> Result<Option<Comment>, BoardApplicationError> {
        let mut comments = self.comments.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(comment) = comments.iter_mut().find(|comment| comment.id == id) else {
            return Ok(None);
        };
        comment.text = text.clone();
        comment.edited_at = Some(STORED_AT);
        Ok(Some(comment.clone()))
    }

    fn attachments(&self, _card_id: CardId) -> Result<Vec<Attachment>, BoardApplicationError> {
        Ok(Vec::new())
    }

    fn attachment_ids(&self) -> Result<HashSet<AttachmentId>, BoardApplicationError> {
        Ok(HashSet::new())
    }

    fn attachment_bytes(&self) -> Result<u64, BoardApplicationError> {
        Ok(0)
    }

    fn add_attachment(
        &self,
        _attachment: &NewAttachment,
    ) -> Result<AttachmentChange, BoardApplicationError> {
        Err(BoardApplicationError::AttachmentGone)
    }

    fn delete_attachment(
        &self,
        _id: AttachmentId,
        _remover: &Changer,
    ) -> Result<Option<AttachmentChange>, BoardApplicationError> {
        Ok(None)
    }

    fn delete_comment(
        &self,
        id: CommentId,
        remover: &Changer,
    ) -> Result<Option<Activity>, BoardApplicationError> {
        let mut comments = self.comments.lock().unwrap_or_else(PoisonError::into_inner);
        let before = comments.len();
        comments.retain(|comment| comment.id != id);
        if comments.len() == before {
            return Ok(None);
        }
        let entry = Activity {
            id: 1,
            kind: ActivityKind::CommentRemoved,
            old_value: Some("Lead".to_owned()),
            new_value: None,
            actor: remover.clone(),
            at: STORED_AT,
        };
        self.removals
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(entry.clone());
        Ok(Some(entry))
    }

    fn activity(&self, _card_id: CardId) -> Result<CardActivity, BoardApplicationError> {
        Ok(CardActivity {
            entries: self
                .removals
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
            trimmed: false,
        })
    }

    fn count(&self) -> Result<u32, BoardApplicationError> {
        Ok(u32::try_from(self.rows().len()).unwrap_or(u32::MAX))
    }
}

const LIVE_AGENT: &str = "agent-1";
const LIVE_PROJECT: &str = "project-1";

/// An office with one agent and one project, which can be made to lose both.
#[derive(Default)]
struct Office {
    is_empty: Mutex<bool>,
}

impl Office {
    fn ids(&self, id: &str) -> HashSet<String> {
        let is_empty = *self.is_empty.lock().unwrap_or_else(PoisonError::into_inner);
        if is_empty {
            HashSet::new()
        } else {
            HashSet::from([id.to_owned()])
        }
    }

    fn lose_everyone(&self) {
        *self.is_empty.lock().unwrap_or_else(PoisonError::into_inner) = true;
    }
}

impl OfficeDirectory for Office {
    fn agent_exists(&self, id: &str) -> Result<bool, BoardApplicationError> {
        Ok(self.ids(LIVE_AGENT).contains(id))
    }

    fn project_exists(&self, id: &str) -> Result<bool, BoardApplicationError> {
        Ok(self.ids(LIVE_PROJECT).contains(id))
    }

    fn live_agent_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(self.ids(LIVE_AGENT))
    }

    fn live_project_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(self.ids(LIVE_PROJECT))
    }
}

fn handlers_over(store: MemoryCards) -> BoardHandlers {
    handlers_in(store, Arc::new(Office::default()))
}

fn handlers_in(store: MemoryCards, office: Arc<Office>) -> BoardHandlers {
    let store: Arc<dyn BoardStore> = Arc::new(store);
    let directory: Arc<dyn OfficeDirectory> = office;
    let lock = BoardLock::default();
    BoardHandlers::new(BoardUseCases {
        list: ListBoard::new(Arc::clone(&store)),
        get: GetCard::new(Arc::clone(&store)),
        create: CreateCard::new(Arc::clone(&store), Arc::clone(&directory), lock.clone()),
        update: UpdateCard::new(Arc::clone(&store), Arc::clone(&directory), lock.clone()),
        move_card: MoveCard::new(Arc::clone(&store), lock.clone()),
        delete: DeleteCard::new(Arc::clone(&store), Arc::new(NoFiles), lock.clone()),
        add_comment: AddComment::new(Arc::clone(&store), lock.clone()),
        edit_comment: EditComment::new(Arc::clone(&store), lock.clone()),
        delete_comment: DeleteComment::new(Arc::clone(&store), lock.clone()),
        clear: ClearGoneLinks::new(store, directory, lock),
    })
}

fn handle_window(handlers: &BoardHandlers, request: &Request) -> Handled {
    handlers.handle(request, &Requester::Window)
}

fn handle_agent(handlers: &BoardHandlers, request: &Request) -> Handled {
    handlers.handle(request, &lead())
}

fn lead() -> Requester {
    Requester::Agent {
        id: LIVE_AGENT.to_owned(),
        name: "Lead".to_owned(),
        is_assignee_only: false,
    }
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
    let handled = handle_window(handlers, &request(CREATE, &create_body(title, title)));
    answer(&handled)["result"]["card"]["id"]
        .as_str()
        .expect("id")
        .to_owned()
}

#[test]
fn a_created_card_answers_without_its_note_and_publishes_one_event() {
    let handlers = handlers_over(MemoryCards::default());

    let handled = handle_window(&handlers, &request(CREATE, &create_body("Write", "k1")));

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
fn the_answer_and_the_event_carry_both_card_times() {
    let handlers = handlers_over(MemoryCards::default());

    let handled = handle_window(&handlers, &request(CREATE, &create_body("Write", "k1")));

    let event: Value = serde_json::from_str(&handled.events[0].encode()).expect("json");
    for card in [&answer(&handled)["result"]["card"], &event["card"]] {
        assert_eq!(card["created_at"], STORED_AT);
        assert_eq!(card["changed_at"], STORED_AT);
    }
}

#[test]
fn a_repeated_key_answers_the_stored_card_and_publishes_nothing() {
    let handlers = handlers_over(MemoryCards::default());
    drop(handle_window(
        &handlers,
        &request(CREATE, &create_body("Write", "k1")),
    ));

    let handled = handle_window(&handlers, &request(CREATE, &create_body("Other", "k1")));

    let body = answer(&handled);
    assert_eq!(body["result"]["repeated"], true);
    assert_eq!(body["result"]["card"]["title"], "Write");
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn the_list_has_no_notes_and_get_has_one() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let listed = answer(&handle_window(&handlers, &request(LIST, &json!({}))));
    let got = answer(&handle_window(
        &handlers,
        &request(GET, &json!({"card_id": id})),
    ));

    assert!(listed["result"]["cards"][0].get("note").is_none());
    assert_eq!(got["result"]["card"]["note"], "a note");
}

fn create_with_note(handlers: &BoardHandlers, note: &str) -> Handled {
    let body = json!({"title": "Write", "note": note, "status": "todo", "request_key": "k"});
    handle_window(handlers, &request(CREATE, &body))
}

fn listed_card(handled: &Handled) -> Value {
    answer(handled)["result"]["cards"][0].clone()
}

#[test]
fn a_window_list_carries_the_start_of_the_note_and_an_agent_list_none() {
    let handlers = handlers_over(MemoryCards::default());
    drop(create_with_note(&handlers, "a note"));

    let window = listed_card(&handle_window(&handlers, &request(LIST, &json!({}))));
    let agent = listed_card(&handle_agent(&handlers, &request(LIST, &json!({}))));

    assert_eq!(window["body_start"], "a note");
    assert!(window.get("note").is_none());
    assert!(agent.get("body_start").is_none());
    assert!(agent.get("note").is_none());
}

#[test]
fn the_start_of_a_long_note_is_exactly_the_first_characters() {
    let handlers = handlers_over(MemoryCards::default());
    drop(create_with_note(
        &handlers,
        &"x".repeat(BODY_START_CHARACTERS + 100),
    ));

    let window = listed_card(&handle_window(&handlers, &request(LIST, &json!({}))));

    assert_eq!(window["body_start"], "x".repeat(BODY_START_CHARACTERS));
}

#[test]
fn the_start_of_a_note_is_cut_on_a_character_not_inside_one() {
    let handlers = handlers_over(MemoryCards::default());
    let note = format!(
        "{}\u{e9}\u{1f600}tail",
        "a".repeat(BODY_START_CHARACTERS - 1)
    );
    drop(create_with_note(&handlers, &note));

    let window = listed_card(&handle_window(&handlers, &request(LIST, &json!({}))));

    let expected = format!("{}\u{e9}", "a".repeat(BODY_START_CHARACTERS - 1));
    assert_eq!(window["body_start"], expected);
}

#[test]
fn the_event_carries_the_start_of_the_note_and_a_create_answer_none() {
    let handlers = handlers_over(MemoryCards::default());

    let handled = create_with_note(&handlers, &"y".repeat(BODY_START_CHARACTERS + 1));

    let event: Value = serde_json::from_str(&handled.events[0].encode()).expect("json");
    assert_eq!(
        event["card"]["body_start"],
        "y".repeat(BODY_START_CHARACTERS)
    );
    assert!(event["card"].get("note").is_none());
    assert!(
        answer(&handled)["result"]["card"]
            .get("body_start")
            .is_none()
    );
}

#[test]
fn a_move_publishes_one_event_and_an_own_column_move_none() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let moved = handle_window(
        &handlers,
        &request(
            MOVE,
            &json!({"card_id": id, "status": "doing", "expected_version": 1}),
        ),
    );
    let same = handle_window(
        &handlers,
        &request(
            MOVE,
            &json!({"card_id": id, "status": "doing", "expected_version": 1}),
        ),
    );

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
    drop(handle_window(
        &handlers,
        &request(
            MOVE,
            &json!({"card_id": id, "status": "doing", "expected_version": 1}),
        ),
    ));

    let handled = handle_window(
        &handlers,
        &request(
            MOVE,
            &json!({"card_id": id, "status": "done", "expected_version": 1}),
        ),
    );

    let body = answer(&handled);
    assert_eq!(body["error"]["code"], "conflict");
    assert_eq!(body["error"]["fields"]["current"]["status"], "doing");
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_broken_rule_names_its_field_and_its_rule() {
    let handlers = handlers_over(MemoryCards::default());

    let blank = answer(&handle_window(
        &handlers,
        &request(CREATE, &create_body("  ", "k1")),
    ));

    assert_eq!(blank["error"]["code"], "invalid");
    assert_eq!(blank["error"]["fields"][0]["field"], "title");
    assert_eq!(blank["error"]["fields"][0]["rule"], "blank");
}

#[test]
fn bad_fields_are_invalid_and_a_missing_card_is_not_found() {
    let handlers = handlers_over(MemoryCards::default());
    let missing = "00000000-0000-0000-0000-000000000001";
    let code_of = |kind: &str, body: &Value| {
        answer(&handle_window(&handlers, &request(kind, body)))["error"]["code"].clone()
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

    let handled = handle_window(&handlers, &request(CREATE, &create_body("Write", "k1")));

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

    let handled = handle_window(&handlers, &request("board.archive", &json!({})));

    assert_eq!(
        answer(&handled)["error"]["code"],
        ErrorCode::NotFound.as_str()
    );
}

fn card_body(id: &str, version: i64) -> serde_json::Map<String, Value> {
    json!({"card_id": id, "expected_version": version})
        .as_object()
        .cloned()
        .unwrap_or_default()
}

fn update_request(id: &str, version: i64, changes: &Value) -> Request {
    let mut fields = card_body(id, version);
    fields.extend(changes.as_object().cloned().unwrap_or_default());
    Request {
        id: 7,
        kind: UPDATE.to_owned(),
        fields,
    }
}

fn event_of(handled: &Handled) -> Value {
    serde_json::from_str(&handled.events[0].encode()).expect("json")
}

#[test]
fn a_card_carries_its_links_its_changer_and_its_revision() {
    let handlers = handlers_over(MemoryCards::default());
    let body = json!({
        "title": "Write", "note": "", "status": "todo", "request_key": "k1",
        "project_id": LIVE_PROJECT, "assignee_id": LIVE_AGENT,
    });

    let handled = handle_agent(&handlers, &request(CREATE, &body));

    let card = &answer(&handled)["result"]["card"];
    assert_eq!(card["project_id"], LIVE_PROJECT);
    assert_eq!(card["assignee_id"], LIVE_AGENT);
    assert_eq!(card["changer"], json!({"kind": "agent", "name": "Lead"}));
    assert_eq!(card["revision"], 1);
}

#[test]
fn a_card_without_links_has_null_links_and_the_person_as_changer() {
    let handlers = handlers_over(MemoryCards::default());

    let handled = handle_window(&handlers, &request(CREATE, &create_body("Write", "k1")));

    let card = &answer(&handled)["result"]["card"];
    assert_eq!(card["project_id"], Value::Null);
    assert_eq!(card["assignee_id"], Value::Null);
    assert_eq!(card["changer"], json!({"kind": "person"}));
}

#[test]
fn an_update_keeps_the_fields_it_sends_and_publishes_one_event() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let handled = handle_window(
        &handlers,
        &update_request(
            &id,
            1,
            &json!({"title": "Rewrite", "assignee_id": LIVE_AGENT, "project_id": null}),
        ),
    );

    let body = answer(&handled);
    assert_eq!(body["result"]["changed"], true);
    assert_eq!(body["result"]["card"]["title"], "Rewrite");
    assert_eq!(body["result"]["card"]["assignee_id"], LIVE_AGENT);
    assert_eq!(body["result"]["card"]["version"], 2);
    assert_eq!(event_of(&handled)["type"], "board.card_changed");
}

#[test]
fn an_update_that_repeats_the_card_publishes_nothing() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let handled = handle_window(
        &handlers,
        &update_request(&id, 1, &json!({"title": "Write"})),
    );

    assert_eq!(answer(&handled)["result"]["changed"], false);
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn an_update_to_a_gone_project_names_the_field_and_the_rule() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let handled = handle_window(
        &handlers,
        &update_request(&id, 1, &json!({"project_id": "nowhere"})),
    );

    let body = answer(&handled);
    assert_eq!(body["error"]["code"], "invalid");
    assert_eq!(body["error"]["fields"][0]["field"], "project_id");
    assert_eq!(body["error"]["fields"][0]["rule"], "exists");
}

#[test]
fn a_stale_update_words_the_conflict_for_a_window_and_for_an_agent() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");
    drop(handle_window(
        &handlers,
        &update_request(&id, 1, &json!({"note": "x"})),
    ));
    let stale = update_request(&id, 1, &json!({"title": "late"}));

    let window = answer(&handle_window(&handlers, &stale));
    let agent = answer(&handle_agent(&handlers, &stale));

    assert_eq!(window["error"]["code"], "conflict");
    assert_eq!(
        window["error"]["message"],
        "the card changed in another window"
    );
    assert_eq!(
        agent["error"]["message"],
        "the card changed after you read it"
    );
    assert_eq!(agent["error"]["fields"]["current"]["note"], Value::Null);
    assert_eq!(agent["error"]["fields"]["current"]["version"], 2);
}

#[test]
fn a_delete_publishes_the_card_deleted_event_with_the_title_and_the_changer() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let handled = handle_agent(
        &handlers,
        &Request {
            id: 7,
            kind: DELETE.to_owned(),
            fields: card_body(&id, 1),
        },
    );

    assert_eq!(answer(&handled)["result"]["card_id"], id);
    let event = event_of(&handled);
    assert_eq!(event["type"], "board.card_deleted");
    assert_eq!(event["card_id"], id);
    assert_eq!(event["title"], "Write");
    assert_eq!(event["changer"], json!({"kind": "agent", "name": "Lead"}));
}

#[test]
fn a_second_delete_is_not_found_in_the_words_of_the_requester() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");
    let delete = Request {
        id: 7,
        kind: DELETE.to_owned(),
        fields: card_body(&id, 1),
    };
    drop(handle_window(&handlers, &delete));

    let window = answer(&handle_window(&handlers, &delete));
    let agent = answer(&handle_agent(&handlers, &delete));

    assert_eq!(window["error"]["code"], "not_found");
    assert_eq!(
        window["error"]["message"],
        "the card was deleted in another window"
    );
    assert_eq!(agent["error"]["message"], "the card was deleted");
}

#[test]
fn clearing_gone_links_publishes_one_event_per_cleared_card() {
    let office = Arc::new(Office::default());
    let handlers = handlers_in(MemoryCards::default(), Arc::clone(&office));
    let body = json!({
        "title": "Write", "note": "", "status": "todo", "request_key": "k1",
        "assignee_id": LIVE_AGENT,
    });
    drop(handle_window(&handlers, &request(CREATE, &body)));
    assert_eq!(handlers.clear_gone_links().events.len(), 0);

    office.lose_everyone();
    let cleared = handlers.clear_gone_links();

    assert_eq!(cleared.events.len(), 1);
    let event: Value = serde_json::from_str(&cleared.events[0].encode()).expect("json");
    assert_eq!(event["card"]["assignee_id"], Value::Null);
    assert_eq!(event["card"]["changer"], json!({"kind": "office"}));
    assert_eq!(event["card"]["version"], 1);
    assert_eq!(event["card"]["revision"], 2);
}

#[test]
fn the_new_requests_take_their_own_fields_and_no_others() {
    let update = update_request("x", 1, &json!({"title": "t", "project_id": null}));
    let bad_update = update_request("x", 1, &json!({"titel": "t"}));
    let delete = request(DELETE, &json!({"card_id": "x", "expected_version": 1}));
    let bad_delete = request(DELETE, &json!({"card_id": "x", "status": "done"}));

    assert_eq!(refuse_unknown_fields(&update), Ok(()));
    assert!(refuse_unknown_fields(&bad_update).is_err());
    assert_eq!(refuse_unknown_fields(&delete), Ok(()));
    assert!(refuse_unknown_fields(&bad_delete).is_err());
}

#[test]
fn a_card_id_in_a_non_standard_form_is_refused() {
    let handlers = handlers_over(MemoryCards::default());
    let id = created_id(&handlers, "Write");

    let upper = answer(&handle_window(
        &handlers,
        &request(GET, &json!({"card_id": id.to_uppercase()})),
    ));
    let braced = answer(&handle_window(
        &handlers,
        &request(GET, &json!({"card_id": format!("{{{id}}}")})),
    ));
    let standard = answer(&handle_window(
        &handlers,
        &request(GET, &json!({"card_id": id})),
    ));

    assert_eq!(upper["error"]["code"], "invalid");
    assert_eq!(braced["error"]["code"], "invalid");
    assert_eq!(standard["ok"], true);
}

fn comment_request(card_id: &str, text: &str) -> Request {
    request(COMMENT_ADD, &json!({"card_id": card_id, "text": text}))
}

fn posted_comment_id(handlers: &BoardHandlers, card_id: &str, text: &str) -> String {
    let handled = handle_window(handlers, &comment_request(card_id, text));
    event_of_kind(&handled, "board.comment_changed")["comment"]["id"]
        .as_str()
        .expect("comment id")
        .to_owned()
}

fn event_of_kind(handled: &Handled, kind: &str) -> Value {
    handled
        .events
        .iter()
        .filter_map(|event| serde_json::from_str::<Value>(&event.encode()).ok())
        .find(|frame| frame["type"] == kind)
        .unwrap_or_else(|| panic!("no event {kind}"))
}

#[test]
fn a_comment_of_the_person_is_kept_and_published_with_its_author() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");

    let handled = handle_window(&handlers, &comment_request(&card_id, "First note"));

    let answered = answer(&handled);
    assert_eq!(answered["ok"], true, "{answered}");
    assert!(handled.kept);
    let comment = &event_of_kind(&handled, "board.comment_changed")["comment"];
    assert_eq!(comment["text"], "First note");
    assert_eq!(comment["author"], json!({"kind": "person"}));
    assert_eq!(comment["edited_at"], Value::Null);
    assert_eq!(comment["mention_ids"], json!([]));
    assert_eq!(answered["result"]["comment"], *comment);
}

#[test]
fn a_comment_of_an_agent_carries_the_agent_id_and_name() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");

    let handled = handle_agent(&handlers, &comment_request(&card_id, "Done"));

    let comment = &event_of_kind(&handled, "board.comment_changed")["comment"];
    assert_eq!(
        comment["author"],
        json!({"kind": "agent", "id": LIVE_AGENT, "name": "Lead"})
    );
}

#[test]
fn a_blank_comment_and_one_of_4001_characters_are_refused_with_the_rule() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");

    let blank = handle_window(&handlers, &comment_request(&card_id, "   "));
    let long = handle_window(&handlers, &comment_request(&card_id, &"a".repeat(4001)));
    let longest = handle_window(&handlers, &comment_request(&card_id, &"a".repeat(4000)));

    assert_eq!(answer(&blank)["error"]["fields"][0]["rule"], "blank");
    assert_eq!(answer(&blank)["error"]["fields"][0]["field"], "text");
    assert_eq!(answer(&long)["error"]["fields"][0]["rule"], "too_long");
    assert!(!blank.kept && !long.kept);
    assert_eq!(answer(&longest)["ok"], true);
}

fn keyed_comment_request(card_id: &str, text: &str, key: &str) -> Request {
    request(
        COMMENT_ADD,
        &json!({"card_id": card_id, "text": text, "request_key": key}),
    )
}

#[test]
fn a_repeated_comment_key_answers_the_earlier_comment_and_publishes_nothing() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");

    let first = handle_window(&handlers, &keyed_comment_request(&card_id, "Hi", "k1"));
    let again = handle_agent(&handlers, &keyed_comment_request(&card_id, "Hi", "k1"));

    assert_eq!(
        answer(&again)["result"]["comment"],
        answer(&first)["result"]["comment"]
    );
    assert_eq!(answer(&again)["result"]["repeated"], true);
    assert_eq!(answer(&first)["result"]["repeated"], false);
    assert!(first.kept);
    assert!(!again.kept && again.events.is_empty());
}

#[test]
fn a_comment_key_that_is_not_text_is_refused_naming_the_field() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");
    let fields = json!({"card_id": card_id, "text": "Hi", "request_key": 7});

    let handled = handle_window(&handlers, &request(COMMENT_ADD, &fields));

    assert_eq!(answer(&handled)["error"]["code"], "invalid");
    assert!(
        answer(&handled)["error"]["message"]
            .as_str()
            .is_some_and(|text| text.contains("request_key")),
        "{}",
        answer(&handled)
    );
}

#[test]
fn a_comment_on_a_missing_card_is_not_found() {
    let handlers = handlers_over(MemoryCards::default());

    let handled = handle_window(&handlers, &comment_request(MISSING_CARD, "Hello"));

    assert_eq!(answer(&handled)["error"]["code"], "not_found");
}

#[test]
fn the_person_edits_a_comment_and_every_window_gets_the_new_text() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");
    let comment_id = posted_comment_id(&handlers, &card_id, "Draft");

    let handled = handle_window(
        &handlers,
        &request(
            COMMENT_EDIT,
            &json!({"comment_id": comment_id, "text": "Final"}),
        ),
    );

    let comment = &event_of_kind(&handled, "board.comment_changed")["comment"];
    assert_eq!(comment["text"], "Final");
    assert_eq!(comment["edited_at"], STORED_AT);
}

#[test]
fn an_agent_cannot_edit_or_delete_a_comment_even_its_own() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");
    let handled = handle_agent(&handlers, &comment_request(&card_id, "Mine"));
    let comment_id = answer(&handled)["result"]["comment"]["id"]
        .as_str()
        .expect("id")
        .to_owned();

    let edit = handle_agent(
        &handlers,
        &request(
            COMMENT_EDIT,
            &json!({"comment_id": comment_id, "text": "Changed"}),
        ),
    );
    let delete = handle_agent(
        &handlers,
        &request(COMMENT_DELETE, &json!({"comment_id": comment_id})),
    );

    assert_eq!(answer(&edit)["error"]["code"], "refused");
    assert_eq!(answer(&delete)["error"]["code"], "refused");
    assert!(edit.events.is_empty() && delete.events.is_empty());
}

#[test]
fn a_delete_tells_the_windows_the_comment_and_the_activity_entry() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");
    let comment_id = posted_comment_id(&handlers, &card_id, "Remove me");

    let handled = handle_window(
        &handlers,
        &request(COMMENT_DELETE, &json!({"comment_id": comment_id})),
    );

    let deleted = event_of_kind(&handled, "board.comment_deleted");
    assert_eq!(deleted["card_id"], card_id);
    assert_eq!(deleted["comment_id"], comment_id);
    let added = event_of_kind(&handled, "board.activity_added");
    assert_eq!(added["card_id"], card_id);
    assert_eq!(added["entry"]["kind"], "comment_removed");
    assert_eq!(added["entry"]["actor"], json!({"kind": "person"}));
    let again = handle_window(
        &handlers,
        &request(COMMENT_DELETE, &json!({"comment_id": comment_id})),
    );
    assert_eq!(answer(&again)["error"]["code"], "not_found");
}

#[test]
fn a_window_reads_comments_and_activity_and_an_agent_reads_comments_only() {
    let handlers = handlers_over(MemoryCards::default());
    let card_id = created_id(&handlers, "Write");
    posted_comment_id(&handlers, &card_id, "One");
    let removed = posted_comment_id(&handlers, &card_id, "Two");
    handle_window(
        &handlers,
        &request(COMMENT_DELETE, &json!({"comment_id": removed})),
    );
    let get = request(GET, &json!({"card_id": card_id}));

    let window = answer(&handle_window(&handlers, &get));
    let agent = answer(&handle_agent(&handlers, &get));

    assert_eq!(window["result"]["comments"][0]["text"], "One");
    assert_eq!(window["result"]["activity"][0]["kind"], "comment_removed");
    assert_eq!(window["result"]["activity_trimmed"], false);
    assert_eq!(agent["result"]["comments"][0]["text"], "One");
    assert!(agent["result"].get("activity").is_none());
}

#[test]
fn mine_answers_only_the_cards_of_the_caller_without_notes() {
    let handlers = handlers_over(MemoryCards::default());
    let own = created_id(&handlers, "Own");
    created_id(&handlers, "Other");
    let assign = update_request(&own, 1, &json!({"assignee_id": LIVE_AGENT}));
    assert_eq!(answer(&handle_window(&handlers, &assign))["ok"], true);

    let handled = handle_agent(&handlers, &request(MINE, &json!({})));

    let cards = &answer(&handled)["result"]["cards"];
    assert_eq!(cards.as_array().expect("cards").len(), 1);
    assert_eq!(cards[0]["id"], own);
    assert!(cards[0].get("body_start").is_none());
}

#[test]
fn the_comment_requests_take_their_own_fields_and_no_others() {
    let add = request(COMMENT_ADD, &json!({"card_id": "x", "text": "t"}));
    let bad_add = request(
        COMMENT_ADD,
        &json!({"card_id": "x", "text": "t", "author": "a"}),
    );
    let edit = request(COMMENT_EDIT, &json!({"comment_id": "x", "text": "t"}));
    let delete = request(COMMENT_DELETE, &json!({"comment_id": "x", "card_id": "x"}));
    let mine = request(MINE, &json!({"card_id": "x"}));

    assert_eq!(refuse_unknown_fields(&add), Ok(()));
    assert!(refuse_unknown_fields(&bad_add).is_err());
    assert_eq!(refuse_unknown_fields(&edit), Ok(()));
    assert!(refuse_unknown_fields(&delete).is_err());
    assert!(refuse_unknown_fields(&mine).is_err());
}
