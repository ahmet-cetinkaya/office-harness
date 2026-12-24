// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};
use notification_domain::{
    AttentionEvent, AttentionKind, ConfirmationAction, ConfirmationItem, ConfirmationTargetKind,
    DocumentFormat, ItemDocument, ItemReport, NeedsYouItem, Notification, NotificationEvent,
    NotificationId,
};
use serde_json::Value;

use super::*;

fn stored(event: NotificationEvent, read_at: Option<Timestamp>) -> Notification {
    Notification {
        id: NotificationId::from_uuid_text("00000000-0000-0000-0000-000000000001")
            .expect("fixed id"),
        agent_id: Some(AgentId::from_u128(2)),
        agent_name: "Ana".to_owned(),
        event,
        created_at: Timestamp::from_unix_millis(1_000),
        read_at,
        detail: None,
    }
}

#[test]
fn a_notification_is_listed_with_every_contract_field() {
    let body = notification_json(&stored(NotificationEvent::Exited, None));

    assert_eq!(body["id"], "00000000-0000-0000-0000-000000000001");
    assert_eq!(body["agent_id"], AgentId::from_u128(2).to_string());
    assert_eq!(body["agent_name"], "Ana");
    assert_eq!(body["event"], "exited");
    assert_eq!(body["created_at"], 1_000);
    assert_eq!(body["read_at"], Value::Null);
    assert_eq!(body["detail"], Value::Null);
}

#[test]
fn an_auto_hold_carries_its_detail() {
    let row = stored(NotificationEvent::AutoHold, None).with_detail("a limit".to_owned());

    let body = notification_json(&row);

    assert_eq!(body["event"], "auto_hold");
    assert_eq!(body["detail"], "a limit");
}

#[test]
fn a_read_notification_carries_its_read_time_and_a_bell_its_name() {
    let body = notification_json(&stored(
        NotificationEvent::Bell,
        Some(Timestamp::from_unix_millis(2_000)),
    ));

    assert_eq!(body["event"], "bell");
    assert_eq!(body["read_at"], 2_000);
}

#[test]
fn the_created_event_names_the_notification_object() {
    let event = notification_created_event(&stored(NotificationEvent::WaitingForInput, None));
    let body: Value = serde_json::from_str(&event.encode()).expect("event body");

    assert_eq!(body["type"], "notification.created");
    assert_eq!(body["notification"]["event"], "waiting_for_input");
    assert_eq!(body["notification"]["agent_name"], "Ana");
}

const LATEST_ID: &str = "00000000-0000-4000-8000-0000000000aa";
const REPORT_ID: &str = "00000000-0000-4000-8000-0000000000bb";

fn item_with_origin(origin: Option<NotificationId>) -> NeedsYouItem {
    let at = Timestamp::from_unix_millis(1_000);
    NeedsYouItem {
        agent_id: AgentId::from_u128(2),
        first_event_at: at,
        latest: AttentionEvent {
            kind: AttentionKind::Bell,
            detail: None,
            at,
        },
        origin,
        report: None,
        waits_only: false,
        latest_id: LATEST_ID.to_owned(),
        latest_session: None,
        answer: None,
    }
}

#[test]
fn an_item_names_its_origin_notification_or_sends_null() {
    let origin =
        NotificationId::from_uuid_text("00000000-0000-0000-0000-000000000001").expect("fixed id");

    let named = needs_you_item_json(&item_with_origin(Some(origin)));
    let coalesced = needs_you_item_json(&item_with_origin(None));

    assert_eq!(
        named["origin_notification_id"],
        "00000000-0000-0000-0000-000000000001"
    );
    assert_eq!(coalesced["origin_notification_id"], Value::Null);
    assert_eq!(coalesced["detail"], Value::Null);
    assert_eq!(coalesced["report"], Value::Null);
}

#[test]
fn an_item_with_a_report_sends_its_kind_text_and_time() {
    let mut item = item_with_origin(None);
    item.report = Some(ItemReport {
        id: REPORT_ID.to_owned(),
        kind: "question".to_owned(),
        text: "which branch?".to_owned(),
        at: Timestamp::from_unix_millis(2_000),
        session: None,
        choices: Vec::new(),
        document: None,
    });

    let json = needs_you_item_json(&item);

    assert_eq!(
        json["report"],
        serde_json::json!({
            "id": REPORT_ID,
            "kind": "question",
            "text": "which branch?",
            "at": 2_000,
            "choices": [],
            "document": null,
        })
    );
}

#[test]
fn a_notification_without_an_agent_has_a_null_agent_id_and_keeps_its_display_text() {
    let mut row = stored(NotificationEvent::Schedule, None).with_detail("missed 2 runs".to_owned());
    row.agent_id = None;
    row.agent_name = "Nightly report".to_owned();

    let body = notification_json(&row);

    assert_eq!(body["agent_id"], Value::Null);
    assert_eq!(body["agent_name"], "Nightly report");
    assert_eq!(body["event"], "schedule");
    assert_eq!(body["detail"], "missed 2 runs");
}

#[test]
fn an_item_sends_the_id_of_its_latest_event() {
    let json = needs_you_item_json(&item_with_origin(None));

    assert_eq!(json["event_id"], LATEST_ID);
}

fn confirmation(asked_at: i64) -> ConfirmationItem {
    let mut item = ConfirmationItem::request(
        AgentId::from_u128(2),
        "Ana".to_owned(),
        ConfirmationAction::OwnChange,
        ConfirmationTargetKind::Agent,
        AgentId::from_u128(2).to_string(),
        "Ana".to_owned(),
        Timestamp::from_unix_millis(asked_at),
    );
    item.current_command = Some("claude".to_owned());
    item.new_command = Some("claude --flag [secret]".to_owned());
    item.raw_new_command = Some("RAW-COMMAND-SECRET".to_owned());
    item.raw_new_folder = Some("/raw/folder/secret".to_owned());
    item.target_fingerprint = Some("FINGERPRINT".to_owned());
    item
}

#[test]
fn a_confirmation_names_its_kind_and_shown_fields() {
    let item = confirmation(7);

    let body = confirmation_json(&item);

    assert_eq!(body["kind"], "confirmation");
    assert_eq!(body["item_id"], item.id);
    assert_eq!(body["asker_name"], "Ana");
    assert_eq!(body["action"], "own_change");
    assert_eq!(body["target_kind"], "agent");
    assert_eq!(body["new_command"], "claude --flag [secret]");
    assert_eq!(body["state"], "open");
    assert_eq!(body["reason"], Value::Null);
    assert_eq!(body["created_at"], 7);
}

#[test]
fn a_confirmation_never_carries_a_raw_value_or_the_fingerprint() {
    let text = confirmation_json(&confirmation(7)).to_string();

    assert!(!text.contains("RAW-COMMAND-SECRET"));
    assert!(!text.contains("/raw/folder/secret"));
    assert!(!text.contains("FINGERPRINT"));
    assert!(!text.contains("raw_new"));
}

#[test]
fn confirmations_join_the_entries_by_wait_time_between_failed_and_exited() {
    let failed = needs_you_item_json(&NeedsYouItem {
        latest: AttentionEvent {
            kind: AttentionKind::Failed,
            ..item_with_origin(None).latest
        },
        first_event_at: Timestamp::from_unix_millis(9_000),
        ..item_with_origin(None)
    });
    let early = needs_you_item_json(&item_with_origin(None));
    let late = needs_you_item_json(&NeedsYouItem {
        first_event_at: Timestamp::from_unix_millis(5_000),
        ..item_with_origin(None)
    });
    let exited = needs_you_item_json(&NeedsYouItem {
        latest: AttentionEvent {
            kind: AttentionKind::Exited,
            ..item_with_origin(None).latest
        },
        first_event_at: Timestamp::from_unix_millis(8_000),
        ..item_with_origin(None)
    });
    let middle = confirmation(3_000);
    let last = confirmation(4_000);
    let entries = vec![failed, early, late, exited];

    let merged = with_confirmations(entries, &[middle.clone(), last.clone()]);

    let kinds: Vec<_> = merged
        .iter()
        .map(|entry| entry["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(
        kinds,
        [
            "failed",
            "bell",
            "confirmation",
            "confirmation",
            "bell",
            "exited"
        ]
    );
    assert_eq!(merged[2]["item_id"], middle.id);
    assert_eq!(merged[3]["item_id"], last.id);
}

#[test]
fn confirmations_with_no_entries_stand_alone() {
    let merged = with_confirmations(Vec::new(), &[confirmation(1)]);

    assert_eq!(merged.len(), 1);
}

fn document() -> ItemDocument {
    ItemDocument {
        id: REPORT_ID.to_owned(),
        name: "plan.md".to_owned(),
        format: DocumentFormat::Markdown,
        size: 12,
        copied_at: Timestamp::from_unix_millis(3_000),
        fingerprint: "a".repeat(64),
    }
}

fn document_fields() -> Value {
    serde_json::json!({
        "id": REPORT_ID, "name": "plan.md", "format": "markdown", "size": 12, "copied_at": 3_000
    })
}

#[test]
fn a_report_carries_its_choices_and_its_document_without_the_fingerprint() {
    let mut item = item_with_origin(None);
    let mut report = ItemReport::new(
        "question".to_owned(),
        "keep it?".to_owned(),
        Timestamp::from_unix_millis(2_000),
    );
    report.choices = vec!["Keep".to_owned(), "Remove".to_owned()];
    report.document = Some(document());
    item.report = Some(report);

    let body = needs_you_item_json(&item);

    assert_eq!(
        body["report"]["choices"],
        serde_json::json!(["Keep", "Remove"])
    );
    assert_eq!(body["report"]["document"], document_fields());
}

#[test]
fn a_report_without_them_names_no_choice_and_no_document() {
    let mut item = item_with_origin(None);
    item.report = Some(ItemReport::new(
        "done".to_owned(),
        "finished".to_owned(),
        Timestamp::from_unix_millis(2_000),
    ));

    let body = needs_you_item_json(&item);

    assert_eq!(body["report"]["choices"], serde_json::json!([]));
    assert_eq!(body["report"]["document"], Value::Null);
}

#[test]
fn a_confirmation_item_carries_its_document() {
    let mut item = ConfirmationItem::request(
        AgentId::from_u128(2),
        "Ana".to_owned(),
        ConfirmationAction::ArchiveAgent,
        ConfirmationTargetKind::Agent,
        "target".to_owned(),
        "Bo".to_owned(),
        Timestamp::from_unix_millis(1_000),
    );
    assert_eq!(confirmation_json(&item)["document"], Value::Null);

    item.document = Some(document());

    assert_eq!(confirmation_json(&item)["document"], document_fields());
}
