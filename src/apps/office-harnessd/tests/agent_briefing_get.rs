// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! `agent.briefing.get` on the person connection (0068 D14) through a real
//! server: an agent the office never briefed shows the text it will get, a
//! persona saved later shows in that text, and an unknown agent is not found.

mod support;

use serde_json::json;
use support::office_client::{Office, error_text};

const PERSONA: &str = "Answer in short lines.";

#[tokio::test]
async fn an_agent_never_briefed_shows_the_text_it_will_get_with_its_persona() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;

    let before = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await;
    let saved = client
        .ask(
            "agent.persona.set",
            json!({"agent_id": agent_id, "persona": PERSONA}),
        )
        .await;
    let after = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await;

    assert_eq!(before["ok"], true, "{before}");
    let view = &before["result"];
    assert_eq!(view["state"], "never_briefed");
    assert!(view["text"].as_str().expect("text").contains("Ana"));
    assert!(!view["text"].as_str().expect("text").contains(PERSONA));
    assert!(view["way"].is_null() && view["given_at"].is_null());
    assert_eq!(view["cut_parts"], json!([]));
    assert_eq!(saved["ok"], true, "{saved}");
    assert!(
        after["result"]["text"]
            .as_str()
            .expect("text")
            .contains(PERSONA)
    );
}

#[tokio::test]
async fn an_unknown_agent_is_not_found_and_a_request_without_an_agent_is_invalid() {
    let office = Office::open().await;
    let mut client = office.client().await;

    let unknown = client
        .ask(
            "agent.briefing.get",
            json!({"agent_id": "00000000-0000-4000-8000-0000000000aa"}),
        )
        .await;
    let missing = client.ask("agent.briefing.get", json!({})).await;

    assert_eq!(error_text(&unknown).0, "not_found", "{unknown}");
    assert_eq!(error_text(&missing).0, "invalid", "{missing}");
}
