// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! Editing the definition of an agent as the person (0037): the answer is
//! the agent, every client learns the change from `agent.definition.changed`
//! without a `last_line`, and each kept save writes one `definition_change`
//! record that names fields and never a command.

mod support;

use serde_json::{Value, json};
use support::archive_office::busy_until;
use support::office_client::{Client, Office};

const SECRET_FLAG: &str = "--token=hunter2";

async fn actions_named(client: &mut Client, agent_id: &str, action: &str) -> Vec<Value> {
    let answer = client
        .ask("agent.actions", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == action)
        .cloned()
        .collect()
}

#[tokio::test]
async fn a_kept_save_answers_the_agent_tells_every_client_and_writes_one_record() {
    let office = Office::open().await;
    office.clis.add("idle-cli", "sleep 60\n");
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let agent_id = client.create_agent(&office, "Ada", "idle-cli", None).await;

    let answer = client
        .ask(
            "agent.update",
            json!({"agent_id": agent_id, "name": "Grace", "command": format!("idle-cli {SECRET_FLAG}")}),
        )
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["name"], "Grace");
    let event = watcher.next_event("agent.definition.changed").await;
    assert_eq!(event["agent"]["id"], agent_id);
    assert_eq!(event["agent"]["name"], "Grace");
    assert_eq!(event["agent"].get("last_line"), None);
    let records = actions_named(&mut client, &agent_id, "definition_change").await;
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0]["actor"], "user");
    let detail = records[0]["detail"].as_str().expect("detail");
    assert_eq!(detail, "fields: name, command; name: Ada -> Grace");
    assert!(!detail.contains("hunter2"));
}

#[tokio::test]
async fn a_refused_or_unchanged_save_writes_no_record_and_a_running_agent_keeps_its_command() {
    let office = Office::open().await;
    // It writes all the time, so it stays `working` on a slow machine too.
    let busy = busy_until(office.records_path(), "never");
    office.clis.add("busy-cli", &busy);
    let mut client = office.client().await;
    let agent_id = client.create_agent(&office, "Ada", "busy-cli", None).await;
    client.start(&agent_id).await;
    client.wait_for_status(&agent_id, "working").await;

    let refused = client
        .ask(
            "agent.update",
            json!({"agent_id": agent_id, "command": "other-cli"}),
        )
        .await;
    let unchanged = client
        .ask("agent.update", json!({"agent_id": agent_id, "name": "Ada"}))
        .await;
    let renamed = client
        .ask(
            "agent.update",
            json!({"agent_id": agent_id, "name": "Grace"}),
        )
        .await;

    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(refused["error"]["code"], "refused");
    assert_eq!(refused["error"]["fields"][0]["field"], "command");
    assert_eq!(refused["error"]["fields"][0]["rule"], "locked");
    assert_eq!(unchanged["ok"], true, "{unchanged}");
    assert_eq!(renamed["ok"], true, "{renamed}");
    assert_eq!(renamed["result"]["status"], "working");
    assert_eq!(renamed["result"]["command"], "busy-cli");
    let records = actions_named(&mut client, &agent_id, "definition_change").await;
    assert_eq!(records.len(), 1, "{records:?}");
}
