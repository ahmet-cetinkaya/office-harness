// SPDX-License-Identifier: AGPL-3.0-or-later

use notification_domain::{ConfirmationItem, ItemDocument, NeedsYouItem, Notification};
use serde_json::{Map, Value, json};
use wire::Event;

/// The wire form of one notification (contract `notification.list`).
#[must_use]
pub fn notification_json(notification: &Notification) -> Value {
    json!({
        "id": notification.id.as_uuid_text(),
        "agent_id": notification.agent_id.map(|agent_id| agent_id.to_string()),
        "agent_name": notification.agent_name,
        "event": notification.event.as_str(),
        "created_at": notification.created_at.as_unix_millis(),
        "read_at": notification
            .read_at
            .map(|at| json!(at.as_unix_millis())),
        "detail": notification.detail,
    })
}

/// `notification.created`, sent after a row is created (D4, D5).
#[must_use]
pub fn notification_created_event(notification: &Notification) -> Event {
    let mut fields = Map::new();
    fields.insert("notification".to_owned(), notification_json(notification));
    Event::new("notification.created", fields)
}

/// `notification.created` of a row that only joins the list: the client sends
/// no system notification for it (0003/FR-006 exception d).
#[must_use]
pub fn notification_created_quietly_event(notification: &Notification) -> Event {
    let mut fields = Map::new();
    fields.insert("notification".to_owned(), notification_json(notification));
    fields.insert("is_quiet".to_owned(), Value::Bool(true));
    Event::new("notification.created", fields)
}

/// The wire form of one needs-you item (contract `needs_you.list`).
#[must_use]
pub fn needs_you_item_json(item: &NeedsYouItem) -> Value {
    json!({
        "agent_id": item.agent_id.to_string(),
        "kind": item.latest.kind.as_str(),
        "detail": item.latest.detail,
        "first_event_at": item.first_event_at.as_unix_millis(),
        "latest_at": item.latest.at.as_unix_millis(),
        "origin_notification_id": item.origin.map(|origin| origin.as_uuid_text()),
        "event_id": item.latest_id,
        "report": item.report.as_ref().map(|report| json!({
            "id": report.id,
            "kind": report.kind,
            "text": report.text,
            "at": report.at.as_unix_millis(),
            "choices": report.choices,
            "document": document_json(report.document.as_ref()),
        })),
    })
}

/// The wire form of a document, or `null` (0107 protocol). The fingerprint
/// stays in the action record.
fn document_json(document: Option<&ItemDocument>) -> Value {
    document.map_or(Value::Null, |document| {
        json!({
            "id": document.id,
            "name": document.name,
            "format": document.format.as_str(),
            "size": document.size,
            "copied_at": document.copied_at.as_unix_millis(),
        })
    })
}

/// The entry kind of a confirmation item (0074 contract).
const CONFIRMATION_KIND: &str = "confirmation";
/// The entry kinds that keep their place at the ends of the queue: failed
/// agents first, exited agents last.
const FAILED_KIND: &str = "failed";
const EXITED_KIND: &str = "exited";

/// The wire form of one confirmation item. It never carries the raw new
/// command or folder of an own change, nor the target fingerprint.
#[must_use]
pub fn confirmation_json(item: &ConfirmationItem) -> Value {
    json!({
        "kind": CONFIRMATION_KIND,
        "item_id": item.id,
        "asker_id": item.asker_id.to_string(),
        "asker_name": item.asker_name,
        "action": item.action.as_str(),
        "target_kind": item.target_kind.as_str(),
        "target_id": item.target_id,
        "target_name": item.target_name,
        "expected_agent_ids": item.expected_agent_ids,
        "expected_temp_ids": item.expected_temp_ids,
        "expected_team_ids": item.expected_team_ids,
        "expected_team_id": item.expected_team_id,
        "expected_memory_entries": item.expected_memory_entries,
        "secret_name": item.secret_name,
        "current_command": item.current_command,
        "new_command": item.new_command,
        "current_folder": item.current_folder,
        "new_folder": item.new_folder,
        "shown_command": item.shown_command,
        "shown_folder": item.shown_folder,
        "command_mark": item.command_mark,
        "folder_mark": item.folder_mark,
        "mark_detail": item.mark_detail,
        "document": document_json(item.document.as_ref()),
        "state": item.state.as_str(),
        "reason": item.reason,
        "created_at": item.created_at.as_unix_millis(),
    })
}

/// The entries with the confirmation items added, each by its wait time: it
/// goes before the first entry that is not a failed agent and that is an
/// exited agent or began to wait later. The entries keep their own order.
#[must_use]
pub fn with_confirmations(
    mut entries: Vec<Value>,
    confirmations: &[ConfirmationItem],
) -> Vec<Value> {
    for confirmation in confirmations {
        let waiting_since = confirmation.created_at.as_unix_millis();
        let place = entries
            .iter()
            .position(|entry| {
                let kind = entry["kind"].as_str();
                kind != Some(FAILED_KIND)
                    && (kind == Some(EXITED_KIND) || wait_start_of(entry) > waiting_since)
            })
            .unwrap_or(entries.len());
        entries.insert(place, confirmation_json(confirmation));
    }
    entries
}

fn wait_start_of(entry: &Value) -> i64 {
    entry["first_event_at"]
        .as_i64()
        .or_else(|| entry["created_at"].as_i64())
        .unwrap_or(i64::MAX)
}

/// `needs_you.changed`: the full ordered list after any change (contract).
/// The caller gives the items in their wire form, so the host can add what
/// only it knows (0055 D9).
#[must_use]
pub fn needs_you_changed_event(items: Vec<Value>) -> Event {
    let mut fields = Map::new();
    fields.insert("items".to_owned(), Value::Array(items));
    Event::new("needs_you.changed", fields)
}
