// SPDX-License-Identifier: AGPL-3.0-or-later

use board_application::common::models::CardSummary;
use board_domain::{
    Activity, Attachment, AttachmentId, BoardRule, Card, CardId, Changer, Comment, CommentAuthor,
    CommentId, TextRule,
};
use serde_json::{Map, Value, json};
use wire::Event;

const CARD_CHANGED_EVENT: &str = "board.card_changed";
const CARD_DELETED_EVENT: &str = "board.card_deleted";
const COMMENT_CHANGED_EVENT: &str = "board.comment_changed";
const COMMENT_DELETED_EVENT: &str = "board.comment_deleted";
const ATTACHMENT_CHANGED_EVENT: &str = "board.attachment_changed";
const ATTACHMENT_REMOVED_EVENT: &str = "board.attachment_removed";
const ACTIVITY_ADDED_EVENT: &str = "board.activity_added";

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
        "comment_count": card.comment_count,
        "attachment_count": card.attachment_count,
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

fn author_json(author: &CommentAuthor) -> Value {
    match (author.agent_id(), author.name()) {
        (Some(id), Some(name)) => json!({"kind": author.kind_text(), "id": id, "name": name}),
        _ => json!({"kind": author.kind_text()}),
    }
}

/// The wire form of a comment. The author is a field of its own and never
/// part of the text, so no text can pass as an author.
#[must_use]
pub fn comment_json(comment: &Comment) -> Value {
    json!({
        "id": comment.id.to_string(),
        "card_id": comment.card_id.to_string(),
        "text": comment.text.as_str(),
        "author": author_json(&comment.author),
        "created_at": comment.created_at,
        "edited_at": comment.edited_at,
        "mention_ids": comment.mention_ids,
    })
}

/// The wire form of one activity entry.
#[must_use]
pub fn activity_json(entry: &Activity) -> Value {
    json!({
        "id": entry.id,
        "kind": entry.kind.as_text(),
        "old_value": entry.old_value,
        "new_value": entry.new_value,
        "actor": changer_json(&entry.actor),
        "at": entry.at,
    })
}

/// `board.comment_changed`: a comment after it was kept or edited.
#[must_use]
pub fn comment_changed_event(comment: &Comment) -> Event {
    let mut fields = Map::new();
    fields.insert("card_id".to_owned(), json!(comment.card_id.to_string()));
    fields.insert("comment".to_owned(), comment_json(comment));
    Event::new(COMMENT_CHANGED_EVENT, fields)
}

/// `board.comment_deleted`: the comment that a kept delete removed.
#[must_use]
pub fn comment_deleted_event(card_id: CardId, comment_id: CommentId) -> Event {
    let mut fields = Map::new();
    fields.insert("card_id".to_owned(), json!(card_id.to_string()));
    fields.insert("comment_id".to_owned(), json!(comment_id.to_string()));
    Event::new(COMMENT_DELETED_EVENT, fields)
}

/// `board.activity_added`: an entry that a kept change added to a card.
#[must_use]
pub fn activity_added_event(card_id: CardId, entry: &Activity) -> Event {
    let mut fields = Map::new();
    fields.insert("card_id".to_owned(), json!(card_id.to_string()));
    fields.insert("entry".to_owned(), activity_json(entry));
    Event::new(ACTIVITY_ADDED_EVENT, fields)
}

/// The wire form of an attachment. `is_missing` says that its file is gone
/// from the disk; it goes out as `missing`. The name is a field of its own and
/// never a path.
#[must_use]
pub fn attachment_json(attachment: &Attachment, is_missing: bool) -> Value {
    json!({
        "id": attachment.id.to_string(),
        "card_id": attachment.card_id.to_string(),
        "name": attachment.name.as_str(),
        "kind": attachment.kind.as_text(),
        "size": attachment.size,
        "author": author_json(&attachment.author),
        "created_at": attachment.created_at,
        "missing": is_missing,
    })
}

/// `board.attachment_changed`: an attachment that was kept.
#[must_use]
pub fn attachment_changed_event(attachment: &Attachment) -> Event {
    let mut fields = Map::new();
    fields.insert("card_id".to_owned(), json!(attachment.card_id.to_string()));
    fields.insert("attachment".to_owned(), attachment_json(attachment, false));
    Event::new(ATTACHMENT_CHANGED_EVENT, fields)
}

/// `board.attachment_removed`: the attachment that a kept delete removed.
#[must_use]
pub fn attachment_removed_event(card_id: CardId, attachment_id: AttachmentId) -> Event {
    let mut fields = Map::new();
    fields.insert("card_id".to_owned(), json!(card_id.to_string()));
    fields.insert("attachment_id".to_owned(), json!(attachment_id.to_string()));
    Event::new(ATTACHMENT_REMOVED_EVENT, fields)
}
