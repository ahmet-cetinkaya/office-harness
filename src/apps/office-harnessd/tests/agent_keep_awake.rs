// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The keep-awake switch of a CEO at protocol level (0088 FR-001): the
//! person's request, the refusal for an agent that is no CEO, and the record
//! entry of each change.

mod support;

use serde_json::{Value, json};
use support::archive_office::{actions_named, office_with_team, ok};
use support::office_client::{Client, Office, error_text};

const REQUEST: &str = "agent.keep_awake.set";
const RECORD_KIND: &str = "keep_awake_change";
const NOT_A_CEO: &str = "only a CEO has the keep-awake switch";

async fn set(client: &mut Client, agent_id: &str, on: bool) -> Value {
    client
        .ask(REQUEST, json!({"agent_id": agent_id, "on": on}))
        .await
}

async fn switch_of(client: &mut Client, agent_id: &str) -> bool {
    let agents = ok(client, "agent.list", json!({})).await;
    agents
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["id"] == agent_id)
        .expect("agent")["keep_awake"]
        .as_bool()
        .expect("keep_awake is a bool")
}

#[tokio::test]
async fn every_agent_shows_the_switch_on_when_it_is_created() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo, team_agents, _team) = office_with_team(&mut client, &office).await;

    for agent_id in std::iter::once(&ceo).chain(&team_agents) {
        assert!(switch_of(&mut client, agent_id).await, "{agent_id}");
    }
}

#[tokio::test]
async fn the_person_turns_the_switch_of_a_ceo_off_and_on_with_one_entry_each() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo, _team_agents, _team) = office_with_team(&mut client, &office).await;
    let mut watcher = office.client().await;

    let off = set(&mut client, &ceo, false).await;

    assert_eq!(off["ok"], true, "{off}");
    assert_eq!(off["result"]["keep_awake"], false);
    let event = watcher.next_event("agent.definition.changed").await;
    assert_eq!(event["agent"]["keep_awake"], false, "{event}");
    assert!(!switch_of(&mut client, &ceo).await);
    let entries = actions_named(&mut client, &ceo, RECORD_KIND).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["actor"], "user");
    assert_eq!(entries[0]["detail"], "off");

    let on = set(&mut client, &ceo, true).await;

    assert_eq!(on["ok"], true, "{on}");
    assert!(switch_of(&mut client, &ceo).await);
    let entries = actions_named(&mut client, &ceo, RECORD_KIND).await;
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[1]["detail"], "on");
}

#[tokio::test]
async fn a_team_lead_and_a_member_are_refused_with_the_reason_and_nothing_is_recorded() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (_ceo, team_agents, _team) = office_with_team(&mut client, &office).await;
    let (lead, member) = (&team_agents[0], &team_agents[1]);

    for agent_id in [lead, member] {
        let answer = set(&mut client, agent_id, false).await;

        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(error_text(&answer), ("invalid", NOT_A_CEO));
        assert!(switch_of(&mut client, agent_id).await, "{agent_id}");
        assert_eq!(
            actions_named(&mut client, agent_id, RECORD_KIND)
                .await
                .len(),
            0
        );
    }
}

#[tokio::test]
async fn an_unknown_field_is_refused_and_changes_nothing() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo, _team_agents, _team) = office_with_team(&mut client, &office).await;

    let answer = client
        .ask(
            REQUEST,
            json!({"agent_id": ceo, "on": false, "name": "Other"}),
        )
        .await;

    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(error_text(&answer).0, "invalid");
    assert!(switch_of(&mut client, &ceo).await);
}
