// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The office structure read of an agent (0074/FR-001, FR-006, FR-008)
//! through a real server, real agent sessions, and the real helper: a CEO
//! reads the whole office with the definitions of its own subtree only, a
//! team lead reads its own team, and a member, an agent with no role, the
//! switch, and an actor field refuse with the reason and a record.

mod support;

use std::collections::HashSet;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{mark_archived, ok, running_placed};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{
    Caller, FIRST_VALUE, actions_of, call, grant, kind_entries, running_agent, save,
};

const SWITCH: &str = "agents_change_structure";
const PERSON_ONLY_REASON: &str = "only the person does this";
const SWITCH_OFF_REASON: &str = "the person switched off agent changes of the office structure";
const SECRET_NAME: &str = "API_KEY";
const PLACEHOLDER: &str = "[secret API_KEY]";

/// A CEO over two teams with their projects: `Web` (lead `Lead`, members
/// `Member` that runs, `Vault` that holds a grant, `Coder` whose command
/// holds a secret value) and `Ops` (lead `Other`, member `Outsider`), an
/// archived member `Gone` of `Web`, and `Loner` that runs with no place.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
    lead_id: String,
    lead: Caller,
    member: Caller,
    loner_id: String,
    loner: Caller,
    ids: Ids,
}

struct Ids {
    alpha: String,
    web: String,
    member: String,
    vault: String,
    coder: String,
    outsider: String,
    gone: String,
}

async fn project(client: &mut Client, office: &Office, name: &str) -> String {
    let created = ok(
        client,
        "project.create",
        json!({"name": name, "folder": office.work_path()}),
    )
    .await;
    created["id"].as_str().expect("project id").to_owned()
}

async fn team(client: &mut Client, name: &str, lead: &str, project: &str) -> String {
    let created = ok(
        client,
        "team.create",
        json!({"name": name, "lead_agent_id": lead, "project_id": project}),
    )
    .await;
    created["id"].as_str().expect("team id").to_owned()
}

async fn stopped_member(office: &Office, client: &mut Client, name: &str, lead: &str) -> String {
    let command = name.to_lowercase();
    office.clis.add(&command, "sleep 60\n");
    let id = client.create_agent(office, name, &command, None).await;
    support::archive_office::place(office, &id, Role::Member, Some(lead));
    id
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let alpha = project(&mut client, &office, "Alpha").await;
    let beta = project(&mut client, &office, "Beta").await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) = running_agent(&office, &mut client, "lead").await;
    let web = team(&mut client, "Web", &lead_id, &alpha).await;
    let (member_id, member) = running_placed(
        &office,
        &mut client,
        "member",
        (Role::Member, Some(&lead_id)),
        "",
    )
    .await;
    let vault = stopped_member(&office, &mut client, "Vault", &lead_id).await;
    save(&mut client, SECRET_NAME, FIRST_VALUE).await;
    assert_eq!(grant(&mut client, SECRET_NAME, &vault).await["ok"], true);
    office.clis.add("coder", "sleep 60\n");
    let coder = client
        .create_agent(&office, "Coder", &format!("coder {FIRST_VALUE}"), None)
        .await;
    support::archive_office::place(&office, &coder, Role::Member, Some(&lead_id));
    let gone = stopped_member(&office, &mut client, "Gone", &lead_id).await;
    mark_archived(&office, &gone);
    office.clis.add("other", "sleep 60\n");
    let other = client.create_agent(&office, "Other", "other", None).await;
    team(&mut client, "Ops", &other, &beta).await;
    let outsider = stopped_member(&office, &mut client, "Outsider", &other).await;
    let (loner_id, loner) = running_agent(&office, &mut client, "loner").await;
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
        lead_id,
        lead,
        member,
        loner_id,
        loner,
        ids: Ids {
            alpha,
            web,
            member: member_id,
            vault,
            coder,
            outsider,
            gone,
        },
    }
}

async fn refusals(client: &mut Client, agent_id: &str) -> usize {
    kind_entries(&actions_of(client, agent_id).await, "refused").len()
}

fn read_result(answer: &Value) -> &Value {
    assert_eq!(answer["ok"], true, "{answer}");
    &answer["result"]
}

fn agent_entry<'answer>(result: &'answer Value, id: &str) -> Option<&'answer Value> {
    result["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["id"] == id)
}

fn ids_in(result: &Value, key: &str) -> HashSet<String> {
    result[key]
        .as_array()
        .expect(key)
        .iter()
        .map(|entry| entry["id"].as_str().expect("id").to_owned())
        .collect()
}

#[tokio::test]
async fn a_ceo_reads_the_office_with_definitions_of_its_subtree_only_and_a_lead_its_own_team() {
    let mut fixture = fixture().await;
    let ceo_refusals = refusals(&mut fixture.client, &fixture.ceo_id).await;

    let answer = call(&fixture.ceo, "structure.read", &json!({})).await;

    let result = read_result(&answer);
    let projects = result["projects"].as_array().expect("projects");
    assert_eq!(projects.len(), 2);
    for project in projects {
        assert_eq!(project["folder"], fixture.office.work_path(), "{project}");
    }
    assert_eq!(result["teams"].as_array().map(Vec::len), Some(2));
    let coder = agent_entry(result, &fixture.ids.coder).expect("coder");
    let command = coder["command"].as_str().expect("command");
    assert!(command.contains(PLACEHOLDER), "{command}");
    assert!(!answer.to_string().contains(FIRST_VALUE), "{answer}");
    let vault = agent_entry(result, &fixture.ids.vault).expect("vault");
    assert!(vault.get("command").is_none(), "{vault}");
    assert!(vault.get("working_folder").is_none(), "{vault}");
    assert_eq!(vault["status"], "stopped", "{vault}");
    let loner = agent_entry(result, &fixture.loner_id).expect("loner");
    assert!(loner.get("command").is_none(), "{loner}");
    assert!(loner.get("status").is_none(), "{loner}");
    assert_eq!(loner["role"], Value::Null, "{loner}");
    assert!(agent_entry(result, &fixture.ids.gone).is_none(), "{answer}");
    let outsider = agent_entry(result, &fixture.ids.outsider).expect("outsider");
    assert_eq!(outsider["role"], "member", "{outsider}");
    assert!(outsider.get("command").is_some(), "{outsider}");
    assert_eq!(
        refusals(&mut fixture.client, &fixture.ceo_id).await,
        ceo_refusals,
        "an answered read writes no record entry"
    );

    let answer = call(&fixture.lead, "structure.read", &json!({})).await;

    let result = read_result(&answer);
    assert_eq!(
        ids_in(result, "teams"),
        HashSet::from([fixture.ids.web.clone()])
    );
    assert_eq!(
        ids_in(result, "projects"),
        HashSet::from([fixture.ids.alpha.clone()])
    );
    assert!(
        result["projects"][0].get("folder").is_none(),
        "only a CEO reads the folder of a project"
    );
    assert_eq!(
        ids_in(result, "agents"),
        HashSet::from([
            fixture.lead_id.clone(),
            fixture.ids.member.clone(),
            fixture.ids.vault.clone(),
            fixture.ids.coder.clone(),
        ])
    );
    drop(fixture.office);
}

#[tokio::test]
async fn a_member_an_agent_with_no_role_an_actor_field_and_a_field_are_refused_and_recorded() {
    let mut fixture = fixture().await;
    let member_id = fixture.ids.member.clone();
    let cases = [
        (&fixture.member, member_id.clone(), json!({}), "member"),
        (
            &fixture.loner,
            fixture.loner_id.clone(),
            json!({}),
            "no role",
        ),
        (
            &fixture.ceo,
            fixture.ceo_id.clone(),
            json!({"actor": "person"}),
            "\"actor\"",
        ),
        (
            &fixture.ceo,
            fixture.ceo_id.clone(),
            json!({"depth": 1}),
            "\"depth\"",
        ),
    ];
    for (caller, caller_id, fields, words) in cases {
        let before = refusals(&mut fixture.client, &caller_id).await;

        let answer = call(caller, "structure.read", &fields).await;

        let (_, message) = error_text(&answer);
        assert!(message.contains(words), "{answer}");
        assert_eq!(
            refusals(&mut fixture.client, &caller_id).await,
            before + 1,
            "{answer}"
        );
    }
}

/// SC-008, FR-008: what stays the person's is refused for a CEO with the
/// reason that only the person does it, and recorded.
#[tokio::test]
async fn person_only_requests_stay_refused_for_a_ceo_and_are_recorded() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    let requests = [
        ("settings.set", json!({"key": SWITCH, "value": "off"})),
        ("hold.set", json!({})),
        ("hold.release", json!({})),
        ("needs_you.confirm", json!({"item_id": "x", "accept": true})),
        (
            "secret.set",
            json!({"name": SECRET_NAME, "value": FIRST_VALUE}),
        ),
        ("secret.delete", json!({"name": SECRET_NAME})),
    ];
    for (kind, fields) in requests {
        let before = refusals(&mut fixture.client, &ceo_id).await;

        let answer = call(&fixture.ceo, kind, &fields).await;

        let (code, message) = error_text(&answer);
        assert_eq!(code, "refused", "{kind}: {answer}");
        assert_eq!(message, PERSON_ONLY_REASON, "{kind}: {answer}");
        assert_eq!(
            refusals(&mut fixture.client, &ceo_id).await,
            before + 1,
            "{kind}: {answer}"
        );
    }
}

/// FR-008: an agent that asks to create a CEO is refused and recorded.
#[tokio::test]
async fn a_create_of_a_ceo_by_a_ceo_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    let before = refusals(&mut fixture.client, &ceo_id).await;

    let answer = call(
        &fixture.ceo,
        "agent.create",
        &json!({"name": "Boss", "command": "ceo", "role": {"kind": "ceo"}}),
    )
    .await;

    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(
        refusals(&mut fixture.client, &ceo_id).await,
        before + 1,
        "{answer}"
    );
}

#[tokio::test]
async fn with_the_switch_off_the_read_is_refused_with_the_reason_and_recorded() {
    let mut fixture = fixture().await;
    fixture.client.set_setting(SWITCH, "off").await;
    let ceo_id = fixture.ceo_id.clone();
    let before = refusals(&mut fixture.client, &ceo_id).await;

    let answer = call(&fixture.ceo, "structure.read", &json!({})).await;

    let (code, message) = error_text(&answer);
    assert_eq!(code, "refused", "{answer}");
    assert_eq!(message, SWITCH_OFF_REASON, "{answer}");
    assert_eq!(
        refusals(&mut fixture.client, &ceo_id).await,
        before + 1,
        "{answer}"
    );
    fixture.client.set_setting(SWITCH, "on").await;
    let answer = call(&fixture.ceo, "structure.read", &json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
}

/// L1 of the security gate: the structure read is refused under the office
/// hold and under a hold on the caller, as the board and schedule reads are.
#[tokio::test]
async fn a_read_under_the_office_hold_or_a_hold_on_the_caller_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();

    for hold in [json!({}), json!({"agent_id": ceo_id})] {
        ok(&mut fixture.client, "hold.set", hold.clone()).await;
        let before = refusals(&mut fixture.client, &ceo_id).await;

        let answer = call(&fixture.ceo, "structure.read", &json!({})).await;

        let (code, message) = error_text(&answer);
        assert_eq!(code, "refused", "{hold}: {answer}");
        assert!(message.contains("on hold"), "{hold}: {message}");
        assert_eq!(refusals(&mut fixture.client, &ceo_id).await, before + 1);
        ok(&mut fixture.client, "hold.release", hold).await;
    }
    let answer = call(&fixture.ceo, "structure.read", &json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
}
