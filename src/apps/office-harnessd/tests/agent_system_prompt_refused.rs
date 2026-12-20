// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! An agent can neither change nor read the system prompt or Expert mode of
//! another agent (0079/FR-008, SC-008) through a real server and the real
//! helper: each attempt is refused with the person's reason and recorded with
//! the agent as actor, nothing is stored, and the agent still reads its own
//! briefing.

mod support;

use std::sync::Arc;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use serde_json::{Value, json};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, agent_body, call, caller_of};

const PERSON_ONLY_REASON: &str = "only the person does this";
const FIELDS: [&str; 2] = ["system_prompt", "is_expert_mode"];

fn store_of(office: &Office) -> Arc<dyn HierarchyStore> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ))
}

fn place_lead_with_team(office: &Office, lead: &str) {
    hierarchy_application::CreateTeamHandler::new(
        store_of(office),
        Arc::new(office_harnessd::bridges::SystemClock),
    )
    .handle(
        &hierarchy_application::commands::create_team::CreateTeamRequest {
            name: "The Team".to_owned(),
            project_id: None,
            lead_agent_id: lead.parse().expect("agent id"),
        },
    )
    .expect("team");
}

fn place_member(office: &Office, member: &str, lead: &str) {
    hierarchy_application::PlaceAgentHandler::new(store_of(office))
        .handle(
            hierarchy_application::commands::place_agent::PlaceAgentRequest {
                agent_id: member.parse().expect("agent id"),
                role: Role::Member,
                parent_agent_id: Some(lead.parse().expect("agent id")),
                team_id: None,
            },
        )
        .expect("placement");
}

/// A running team lead `Lead` and its running member `Member`; the lead has
/// the switch of definition changes on, as every agent does by default.
struct Fixture {
    _office: Office,
    client: Client,
    lead_id: String,
    lead: Caller,
    member_id: String,
    member: Caller,
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let records = office.records_path().to_owned();
    for name in ["lead", "member"] {
        office.clis.add(name, &agent_body(&records, name));
    }
    let mut client = office.client().await;
    let lead_id = client.create_agent(&office, "Lead", "lead", None).await;
    place_lead_with_team(&office, &lead_id);
    let member_id = client.create_agent(&office, "Member", "member", None).await;
    place_member(&office, &member_id, &lead_id);
    client.start(&lead_id).await;
    client.start(&member_id).await;
    let (lead, member) = (
        caller_of(&records, "lead").await,
        caller_of(&records, "member").await,
    );
    Fixture {
        _office: office,
        client,
        lead_id,
        lead,
        member_id,
        member,
    }
}

impl Fixture {
    async fn refusals_of(&mut self, agent_id: &str) -> Vec<Value> {
        let actions = self
            .client
            .ask("agent.actions", json!({"agent_id": agent_id}))
            .await;
        actions["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == "refused")
            .cloned()
            .collect()
    }

    async fn system_prompt_of(&mut self, agent_id: &str) -> Value {
        let answer = self
            .client
            .ask("agent.system_prompt.get", json!({"agent_id": agent_id}))
            .await;
        answer["result"].clone()
    }
}

fn refusal_message(answer: &Value) -> &str {
    let (code, message) = error_text(answer);
    assert_eq!(code, "refused", "{answer}");
    message
}

#[tokio::test]
async fn four_attempts_to_change_or_read_a_system_prompt_are_refused_and_recorded_with_the_agent() {
    let mut fixture = fixture().await;
    let (lead_id, member_id) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let attempts = [
        (
            &fixture.member,
            "agent.system_prompt.set",
            json!({"agent_id": member_id, "text": "Mine."}),
        ),
        (
            &fixture.lead,
            "agent.system_prompt.get",
            json!({"agent_id": member_id}),
        ),
        (
            &fixture.lead,
            "agent.expert_mode.set",
            json!({"agent_id": member_id, "is_on": true}),
        ),
        (
            &fixture.lead,
            "agent.system_prompt.restore",
            json!({"agent_id": member_id}),
        ),
    ];

    for (caller, kind, fields) in &attempts {
        let answer = call(caller, kind, fields).await;
        assert_eq!(refusal_message(&answer), PERSON_ONLY_REASON, "{kind}");
    }

    let lead_refusals = fixture.refusals_of(&lead_id).await;
    let member_refusals = fixture.refusals_of(&member_id).await;
    assert_eq!(lead_refusals.len(), 3, "{lead_refusals:?}");
    assert_eq!(member_refusals.len(), 1, "{member_refusals:?}");
    for entry in &lead_refusals {
        assert_eq!(entry["actor"], format!("agent:{lead_id}"));
    }
    assert_eq!(member_refusals[0]["actor"], format!("agent:{member_id}"));
    let view = fixture.system_prompt_of(&member_id).await;
    assert_eq!(view["source"], "default");
    assert_eq!(view["is_expert_mode"], false);
}

#[tokio::test]
async fn a_definition_update_or_a_create_or_a_persona_request_that_names_a_system_prompt_field_is_refused()
 {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    for field in FIELDS {
        let value = if field == "system_prompt" {
            json!("Mine.")
        } else {
            json!(true)
        };
        let requests = [
            (
                "agent.update",
                json!({"agent_id": member_id, "name": "Renamed", field: value}),
            ),
            (
                "agent.create",
                json!({"name": "Docs", "command": "claude", field: value}),
            ),
            (
                "agent.persona.set",
                json!({"agent_id": member_id, "persona": "Calm", field: value}),
            ),
        ];

        for (kind, fields) in &requests {
            let answer = call(&fixture.lead, kind, fields).await;
            assert_eq!(answer["ok"], false, "{kind} {field}: {answer}");
            let (_, message) = error_text(&answer);
            assert!(message.contains(field), "{kind} {field}: {answer}");
        }
    }

    let agents = fixture.client.ask("agent.list", json!({})).await;
    let member = agents["result"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["id"] == member_id)
        .expect("member");
    assert_eq!(member["name"], "Member");
    assert!(member["persona"].is_null());
    assert_eq!(agents["result"].as_array().expect("agents").len(), 2);
    let view = fixture.system_prompt_of(&member_id).await;
    assert_eq!(view["source"], "default");
    assert_eq!(view["is_expert_mode"], false);
}

#[tokio::test]
async fn an_agent_still_reads_its_own_briefing_and_the_state_answers_name_neither_field() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let _ = fixture
        .client
        .ask(
            "agent.expert_mode.set",
            json!({"agent_id": member_id, "is_on": true}),
        )
        .await;
    let _ = fixture
        .client
        .ask(
            "agent.system_prompt.set",
            json!({"agent_id": member_id, "text": "Distinct own text."}),
        )
        .await;

    let own = call(&fixture.member, "agent.whoami", &json!({})).await;
    let subtree = call(&fixture.lead, "agent.subtree", &json!({})).await;
    let structure = call(&fixture.lead, "structure.read", &json!({})).await;

    assert_eq!(own["ok"], true, "{own}");
    assert!(
        own["result"]["briefing"]
            .as_str()
            .expect("briefing")
            .starts_with("Distinct own text.\n\nYou are Member,")
    );
    for answer in [&subtree, &structure] {
        assert_eq!(answer["ok"], true, "{answer}");
        let text = answer.to_string();
        for field in FIELDS {
            assert!(!text.contains(field), "{field} in {text}");
        }
        assert!(!text.contains("Distinct own text."));
    }
}
