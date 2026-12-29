// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The structure switch in full (0074/FR-006, SC-003) through a real server,
//! real agent sessions, and the real helper: with `agents_change_structure`
//! off, every request of the structure protocol is refused with the reason
//! that the person switched it off and is recorded, a change of a
//! descendant's command stays under the definitions switch alone (0037), and
//! members below a team lead can still be created (0002/FR-008).

mod support;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{place, running_placed};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, actions_of, call, kind_entries};

const SWITCH: &str = "agents_change_structure";
const SWITCH_OFF_REASON: &str = "the person switched off agent changes of the office structure";
const NEW_COMMAND: &str = "new-cli --distinct-flag";
/// The requests of the protocol: the read, the seven structure changes, the
/// seven confirmed requests, the own change, the continue, the session list
/// and the rename of a session, and the list of confirmations.
const PROTOCOL_REQUESTS: usize = 21;

/// A running CEO over a stopped lead, whose request names the agents of the
/// office.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
    lead: String,
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    office.clis.add("lead", "sleep 60\n");
    let lead = client.create_agent(&office, "Lead", "lead", None).await;
    place(&office, &lead, Role::Lead, Some(&ceo_id));
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
        lead,
    }
}

/// Every request of the protocol with fields that would pass the rules were
/// the switch on.
fn protocol_requests(fixture: &Fixture) -> Vec<(&'static str, Value)> {
    let lead = &fixture.lead;
    let id = "00000000-0000-4000-8000-000000000001";
    vec![
        ("structure.read", json!({})),
        ("project.create", json!({"name": "P", "folder": "."})),
        (
            "project.rename",
            json!({"project_id": id, "name": "Q", "expected_name": "P"}),
        ),
        (
            "team.create",
            json!({"name": "T", "lead": {"name": "L", "command": "lead"}}),
        ),
        (
            "team.rename",
            json!({"team_id": id, "name": "U", "expected_name": "T"}),
        ),
        (
            "team.move",
            json!({"team_id": id, "project_id": null, "expected_project_id": null}),
        ),
        (
            "team.change_lead",
            json!({"team_id": id, "new_lead_id": lead, "old_lead_stays": true, "expected_lead_id": id}),
        ),
        (
            "agent.move",
            json!({"agent_id": lead, "team_id": id, "expected_team_id": null, "expected_role": "lead"}),
        ),
        ("agent.archive", json!({"agent_id": lead})),
        (
            "agent.restore",
            json!({"agent_id": lead, "expected_agent_ids": [], "expected_team_id": null}),
        ),
        ("agent.delete", json!({"agent_id": lead})),
        ("team.delete", json!({"team_id": id})),
        ("project.delete", json!({"project_id": id})),
        (
            "project.set_folder",
            json!({"project_id": id, "folder": "/", "expected_folder": "/tmp"}),
        ),
        ("secret.grant", json!({"name": "KEY", "agent_id": lead})),
        ("secret.revoke", json!({"name": "KEY", "agent_id": lead})),
        (
            "agent.update",
            json!({"agent_id": fixture.ceo_id, "command": NEW_COMMAND}),
        ),
        ("agent.resume", json!({"agent_id": lead})),
        ("session.list", json!({"agent_id": lead})),
        (
            "session.rename",
            json!({"agent_id": lead, "name": "Fix login"}),
        ),
        ("confirmation.list", json!({})),
    ]
}

async fn refusals(client: &mut Client, agent_id: &str) -> usize {
    kind_entries(&actions_of(client, agent_id).await, "refused").len()
}

/// SC-003: every request is refused with the one reason and recorded.
#[tokio::test]
async fn with_the_switch_off_every_request_of_the_protocol_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    fixture.client.set_setting(SWITCH, "off").await;
    let requests = protocol_requests(&fixture);
    assert_eq!(requests.len(), PROTOCOL_REQUESTS);
    let ceo_id = fixture.ceo_id.clone();
    let before = refusals(&mut fixture.client, &ceo_id).await;

    for (kind, fields) in &requests {
        let answer = call(&fixture.ceo, kind, fields).await;
        let (code, message) = error_text(&answer);
        assert_eq!(code, "refused", "{kind}: {answer}");
        assert_eq!(message, SWITCH_OFF_REASON, "{kind}: {answer}");
    }

    let recorded = refusals(&mut fixture.client, &ceo_id).await;
    assert_eq!(recorded, before + PROTOCOL_REQUESTS);
    fixture.office.serving.stop().await;
}

/// SC-003: the change of a descendant's command is not a request of the
/// structure switch; it stays under the definitions switch.
#[tokio::test]
async fn with_the_switch_off_a_change_of_a_descendants_command_is_kept() {
    let mut fixture = fixture().await;
    fixture.client.set_setting(SWITCH, "off").await;

    let answer = call(
        &fixture.ceo,
        "agent.update",
        &json!({"agent_id": fixture.lead, "command": NEW_COMMAND}),
    )
    .await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["changed"], json!(["command"]));
    fixture.office.serving.stop().await;
}

/// The help of the switch says so: a team lead still creates a member of its
/// own team, and a CEO still creates one below a team lead (0002/FR-008).
#[tokio::test]
async fn with_the_switch_off_members_below_a_team_lead_can_still_be_created() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) = running_placed(
        &office,
        &mut client,
        "lead",
        (Role::Lead, Some(&ceo_id)),
        "",
    )
    .await;
    let team = client
        .ask(
            "team.create",
            json!({"name": "Web", "lead_agent_id": lead_id}),
        )
        .await;
    assert_eq!(team["ok"], true, "{team}");
    office.clis.add("member", "sleep 60\n");
    client.set_setting(SWITCH, "off").await;

    for (caller, name, role) in [
        (&lead, "Of the lead", json!({"kind": "member"})),
        (
            &ceo,
            "Of the CEO",
            json!({"kind": "member", "parent_agent_id": lead_id}),
        ),
    ] {
        let fields = json!({"name": name, "command": "member",
            "working_folder": office.work_path(), "role": role});
        let answer = call(caller, "agent.create", &fields).await;
        assert_eq!(answer["ok"], true, "{name}: {answer}");
    }
    office.serving.stop().await;
}
