// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The keep-awake switch of a CEO at protocol level (0088 FR-001): the
//! person's request, the refusal for an agent that is no CEO, the record
//! entry of each change, and the refusal of every agent connection.

mod support;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{actions_named, office_with_team, ok, running_placed};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, call};

const REQUEST: &str = "agent.keep_awake.set";
const RECORD_KIND: &str = "keep_awake_change";
const NOT_A_CEO: &str = "only a CEO has the keep-awake switch";
const PERSON_ONLY: &str = "only the person changes the keep-awake switch";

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

/// A CEO, a team lead under it, and a member under the lead, each with a live
/// session whose credential the test holds.
struct Callers {
    client: Client,
    agents: Vec<(&'static str, String, Caller)>,
    _office: Office,
}

async fn callers() -> Callers {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo, ceo_caller) =
        running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead, lead_caller) =
        running_placed(&office, &mut client, "lead", (Role::Lead, Some(&ceo)), "").await;
    let (member, member_caller) = running_placed(
        &office,
        &mut client,
        "member",
        (Role::Member, Some(&lead)),
        "",
    )
    .await;
    Callers {
        client,
        agents: vec![
            ("ceo", ceo, ceo_caller),
            ("lead", lead, lead_caller),
            ("member", member, member_caller),
        ],
        _office: office,
    }
}

async fn assert_person_only(callers: &mut Callers, kind: &str, fields_of: impl Fn(&str) -> Value) {
    for (role, agent_id, caller) in &callers.agents {
        let answer = call(caller, kind, &fields_of(agent_id)).await;

        assert_eq!(answer["ok"], false, "{role}: {answer}");
        assert_eq!(error_text(&answer), ("refused", PERSON_ONLY), "{role}");
        assert!(switch_of(&mut callers.client, agent_id).await, "{role}");
        let refusals = actions_named(&mut callers.client, agent_id, "refused").await;
        assert_eq!(refusals.len(), 1, "{role}: {refusals:?}");
        assert_eq!(refusals[0]["actor"], format!("agent:{agent_id}"), "{role}");
        assert!(
            refusals[0]["result"]
                .as_str()
                .is_some_and(|reason| reason.contains(PERSON_ONLY)),
            "{role}: {}",
            refusals[0]
        );
        assert_eq!(
            actions_named(&mut callers.client, agent_id, RECORD_KIND)
                .await
                .len(),
            0,
            "{role}"
        );
    }
}

#[tokio::test]
async fn an_agent_of_any_role_asking_to_set_the_switch_is_refused_and_recorded() {
    let mut callers = callers().await;

    assert_person_only(
        &mut callers,
        REQUEST,
        |agent_id| json!({"agent_id": agent_id, "on": false}),
    )
    .await;
}

#[tokio::test]
async fn an_agent_of_any_role_putting_the_switch_in_an_update_is_refused_and_recorded() {
    let mut callers = callers().await;

    assert_person_only(
        &mut callers,
        "agent.update",
        |agent_id| json!({"agent_id": agent_id, "keep_awake": false}),
    )
    .await;
}

#[tokio::test]
async fn an_agent_putting_the_switch_in_a_persona_change_is_refused_and_recorded() {
    let mut callers = callers().await;

    assert_person_only(
        &mut callers,
        "agent.persona.set",
        |agent_id| json!({"agent_id": agent_id, "persona": "Calm.", "keep_awake": false}),
    )
    .await;
}
