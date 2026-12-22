// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The four system prompt requests on the person connection (0079 D9)
//! through a real server: the answer shape, the Expert mode gate, the event
//! that each kept change sends, and the record of each change.

mod support;

use serde_json::{Value, json};
use support::office_client::{Client, Office, error_text};

async fn view(client: &mut Client, agent_id: &str) -> Value {
    let answer = client
        .ask("agent.system_prompt.get", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

/// Sends a request that a kept change answers, and reads the answer and the
/// one event that the change sends to every window.
async fn ask_and_hear(client: &mut Client, kind: &str, fields: Value) -> (Value, Value) {
    let id = client.send(kind, fields).await;
    let event = client.next_event("agent.system_prompt.changed").await;
    (client.answer_of(id).await, event)
}

async fn actions(client: &mut Client, agent_id: &str, kind: &str) -> Vec<Value> {
    let answer = client
        .ask("agent.actions", json!({"agent_id": agent_id}))
        .await;
    answer["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == kind)
        .cloned()
        .collect()
}

#[tokio::test]
async fn an_agent_starts_on_the_default_text_with_expert_mode_off() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;

    let shown = view(&mut client, &agent_id).await;

    assert_eq!(shown["agent_id"], agent_id);
    assert_eq!(shown["source"], "default");
    assert_eq!(shown["max_length"], 4_000);
    assert_eq!(shown["is_expert_mode"], false);
    assert_eq!(shown["can_restore"], false);
    let text = shown["text"].as_str().expect("text");
    assert_eq!(shown["length"], text.chars().count());
    assert!(text.contains("## Where you stand in the office"));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_save_needs_expert_mode_and_each_kept_change_sends_one_event_and_one_record() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;

    let refused = client
        .ask(
            "agent.system_prompt.set",
            json!({"agent_id": agent_id, "text": "Be brief."}),
        )
        .await;
    assert_eq!(
        error_text(&refused),
        ("refused", "Expert mode is off for this agent")
    );
    assert_eq!(view(&mut client, &agent_id).await["source"], "default");

    let (on, event) = ask_and_hear(
        &mut client,
        "agent.expert_mode.set",
        json!({"agent_id": agent_id, "is_on": true}),
    )
    .await;
    assert_eq!(on["result"]["is_expert_mode"], true, "{on}");
    assert_eq!(event["agent_id"], agent_id);
    let (saved, event) = ask_and_hear(
        &mut client,
        "agent.system_prompt.set",
        json!({"agent_id": agent_id, "text": "Be brief.\r\nAsk first."}),
    )
    .await;
    assert_eq!(saved["result"]["text"], "Be brief.\nAsk first.", "{saved}");
    assert_eq!(saved["result"]["source"], "custom");
    assert_eq!(saved["result"]["can_restore"], true);
    assert_eq!(event["agent_id"], agent_id);

    let off = client
        .ask(
            "agent.expert_mode.set",
            json!({"agent_id": agent_id, "is_on": false}),
        )
        .await;
    assert_eq!(
        off["result"]["can_restore"], true,
        "restore needs no Expert mode"
    );
    let restored = client
        .ask("agent.system_prompt.restore", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(restored["result"]["source"], "default", "{restored}");
    assert_eq!(restored["result"]["can_restore"], false);

    assert_eq!(
        actions(&mut client, &agent_id, "expert_mode_on")
            .await
            .len(),
        1
    );
    assert_eq!(
        actions(&mut client, &agent_id, "expert_mode_off")
            .await
            .len(),
        1
    );
    let changes = actions(&mut client, &agent_id, "system_prompt_change").await;
    assert_eq!(changes.len(), 1);
    assert!(
        changes[0]["detail"]
            .as_str()
            .expect("detail")
            .ends_with("to \"Be brief.\u{240a}Ask first.\"")
    );
    assert_eq!(
        actions(&mut client, &agent_id, "system_prompt_restore")
            .await
            .len(),
        1
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_text_that_breaks_a_rule_is_invalid_and_the_earlier_text_stays() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;
    client
        .ask(
            "agent.expert_mode.set",
            json!({"agent_id": agent_id, "is_on": true}),
        )
        .await;
    client
        .ask(
            "agent.system_prompt.set",
            json!({"agent_id": agent_id, "text": "Earlier."}),
        )
        .await;

    for text in ["a".repeat(4_001), "bell\u{7}".to_owned(), " \n".to_owned()] {
        let answer = client
            .ask(
                "agent.system_prompt.set",
                json!({"agent_id": agent_id, "text": text}),
            )
            .await;
        assert_eq!(answer["error"]["code"], "invalid", "{answer}");
    }

    assert_eq!(view(&mut client, &agent_id).await["text"], "Earlier.");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_unknown_agent_is_not_found_and_a_stray_field_is_invalid() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let unknown = "00000000-0000-4000-8000-0000000000aa";

    for (kind, fields, code) in [
        (
            "agent.system_prompt.get",
            json!({"agent_id": unknown}),
            "not_found",
        ),
        (
            "agent.expert_mode.set",
            json!({"agent_id": unknown, "is_on": true}),
            "not_found",
        ),
        ("agent.system_prompt.get", json!({}), "invalid"),
        (
            "agent.system_prompt.set",
            json!({"agent_id": unknown, "text": "x", "is_expert_mode": true}),
            "invalid",
        ),
    ] {
        let answer = client.ask(kind, fields).await;
        assert_eq!(answer["error"]["code"], code, "{kind} {answer}");
    }
    office.serving.stop().await;
}
