// SPDX-License-Identifier: AGPL-3.0-or-later

use board_application::common::models::CardSummary;
use board_domain::{BoardRule, Card, Changer, TextRule};
use serde_json::{Map, Value, json};
use wire::Event;

const CARD_CHANGED_EVENT: &str = "board.card_changed";
const CARD_DELETED_EVENT: &str = "board.card_deleted";

/// The wire form of a card without its note: what the list, an answer, and an
/// event carry.
#[must_use]
pub fn card_summary_json(card: &CardSummary) -> Value {
    json!({
        "id": card.id.to_string(),
        "title": card.title.as_str(),
        "status": card.status.as_text(),
        "project_id": card.project_id,
        "assignee_id": card.assignee_id,
        "changer": changer_json(&card.changer),
        "seq": card.seq,
        "version": card.version,
        "revision": card.revision,
        "created_at": card.created_at,
        "changed_at": card.changed_at,
    })
}

/// The wire form of a card summary for the person's windows: the same fields
/// and `body_start`, the start of the note. An agent never gets `body_start`,
/// so its answers keep their fields.
#[must_use]
pub fn card_summary_for_window_json(card: &CardSummary) -> Value {
    let mut summary = card_summary_json(card);
    summary["body_start"] = json!(card.body_start);
    summary
}

/// Who changed a card last: its kind, and the agent's name for an agent.
#[must_use]
pub fn changer_json(changer: &Changer) -> Value {
    match changer.name() {
        Some(name) => json!({"kind": changer.kind_text(), "name": name}),
        None => json!({"kind": changer.kind_text()}),
    }
}

/// The wire form of a card with its note, for `board.get` only.
#[must_use]
pub fn card_json(card: &Card) -> Value {
    json!({
        "id": card.id.to_string(),
        "title": card.title.as_str(),
        "note": card.note.as_str(),
        "status": card.status.as_text(),
        "project_id": card.project_id,
        "assignee_id": card.assignee_id,
        "changer": changer_json(&card.changer),
        "seq": card.seq,
        "version": card.version,
        "revision": card.revision,
        "created_at": card.created_at,
        "changed_at": card.changed_at,
    })
}

fn rule_code(rule: TextRule) -> &'static str {
    match rule {
        TextRule::Blank => "blank",
        TextRule::TooLong { .. } => "too_long",
        TextRule::ControlCharacter => "control_character",
        TextRule::FormatCharacter => "format_character",
        TextRule::DoesNotExist => "exists",
    }
}

/// The `fields` array of an `invalid` answer: each failing field with its
/// rule as a code and as a sentence.
#[must_use]
pub fn rules_json(rules: &[BoardRule]) -> Value {
    Value::Array(
        rules
            .iter()
            .map(|entry| {
                json!({
                    "field": entry.field,
                    "rule": rule_code(entry.rule),
                    "message": entry.rule.to_string(),
                })
            })
            .collect(),
    )
}

/// `board.card_changed`: the card after a kept change, with the start of its
/// note and without the note. Only the person's windows get events.
#[must_use]
pub fn card_changed_event(card: &CardSummary) -> Event {
    let mut fields = Map::new();
    fields.insert("card".to_owned(), card_summary_for_window_json(card));
    Event::new(CARD_CHANGED_EVENT, fields)
}

/// `board.card_deleted`: the card that a kept delete removed, by id and title,
/// and who deleted it.
#[must_use]
pub fn card_deleted_event(card: &CardSummary, changer: &Changer) -> Event {
    let mut fields = Map::new();
    fields.insert("card_id".to_owned(), json!(card.id.to_string()));
    fields.insert("title".to_owned(), json!(card.title.as_str()));
    fields.insert("changer".to_owned(), changer_json(changer));
    Event::new(CARD_DELETED_EVENT, fields)
}
