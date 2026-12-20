// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The answer of "who am I" on the agent connection (0068/FR-008, SC-007)
//! through a real server and real agent sessions: every field for a CEO, a
//! team lead, a member, a temp, and an agent with no role, and nothing about
//! an agent outside the caller's lead, itself, and its own subtree.

mod support;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{credential_body, place, running_placed};
use support::office_client::{Client, Office};
use support::secret_agents::{Caller, FIRST_VALUE, call, caller_of, save};

const FIELDS: [&str; 10] = [
    "agent_id",
    "name",
    "role",
    "team",
    "project",
    "persona",
    "lead",
    "members",
    "may_direct",
    "briefing",
];

/// A CEO `Boss` with the leads `Ana` and `Zed`, `Ana` with the members `Bo`
/// and `Cy`, and `Zed` with the member `Yan`. All run.
struct Staff {
    office: Office,
    client: Client,
    boss: (String, Caller),
    ana: (String, Caller),
    zed: (String, Caller),
    bo: (String, Caller),
    cy: (String, Caller),
    yan: (String, Caller),
}

async fn staff() -> Staff {
    let office = Office::open().await;
    let mut client = office.client().await;
    let boss = running_placed(&office, &mut client, "boss", (Role::Ceo, None), "").await;
    let ana = running_placed(&office, &mut client, "ana", (Role::Lead, Some(&boss.0)), "").await;
    let zed = running_placed(&office, &mut client, "zed", (Role::Lead, Some(&boss.0)), "").await;
    let bo = running_placed(&office, &mut client, "bo", (Role::Member, Some(&ana.0)), "").await;
    let cy = running_placed(&office, &mut client, "cy", (Role::Member, Some(&ana.0)), "").await;
    let yan = running_placed(
        &office,
        &mut client,
        "yan",
        (Role::Member, Some(&zed.0)),
        "",
    )
    .await;
    Staff {
        office,
        client,
        boss,
        ana,
        zed,
        bo,
        cy,
        yan,
    }
}

async fn whoami(caller: &Caller) -> Value {
    let answer = call(caller, "agent.whoami", &json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

/// The first line of the default CEO guide.
const GUIDE_TITLE: &str = "CEO guide to this office";

fn assert_every_field(who: &Value, agent_id: &str) {
    for field in FIELDS {
        assert!(who.get(field).is_some(), "{field} is missing: {who}");
    }
    assert_eq!(who["agent_id"], agent_id, "{who}");
    let briefing = who["briefing"].as_str().expect("briefing");
    assert!(briefing.contains("\n\nYou are "), "{briefing}");
    // Only a CEO carries the CEO guide (0073/FR-002), as its system prompt.
    assert_eq!(
        briefing.contains(GUIDE_TITLE),
        who["role"] == "ceo",
        "{briefing}"
    );
}

fn member_ids(who: &Value) -> Vec<String> {
    who["members"]
        .as_array()
        .expect("members")
        .iter()
        .map(|member| member["agent_id"].as_str().expect("id").to_owned())
        .collect()
}

#[tokio::test]
async fn a_ceo_answers_every_field_with_the_person_as_lead_and_its_direct_members() {
    let staff = staff().await;
    let (boss, ana, zed) = (&staff.boss.0, &staff.ana.0, &staff.zed.0);

    let who = whoami(&staff.boss.1).await;

    assert_every_field(&who, boss);
    assert_eq!(
        (who["name"].as_str(), who["role"].as_str()),
        (Some("boss"), Some("ceo"))
    );
    assert_eq!(who["lead"], "person");
    assert_eq!(member_ids(&who), vec![ana.clone(), zed.clone()]);
    assert_eq!(who["may_direct"], true);
    assert_eq!(who["project"], "no project");
}

#[tokio::test]
async fn a_team_lead_answers_its_lead_and_its_members_with_their_status_and_nothing_outside() {
    let mut staff = staff().await;
    let (ana, bo, cy) = (staff.ana.0.clone(), staff.bo.0.clone(), staff.cy.0.clone());
    let (zed, yan) = (staff.zed.0.clone(), staff.yan.0.clone());

    let who = whoami(&staff.ana.1).await;

    assert_every_field(&who, &ana);
    assert_eq!(who["role"], "lead");
    assert_eq!(who["lead"]["agent_id"], staff.boss.0);
    assert_eq!(who["lead"]["role"], "ceo");
    assert_eq!(member_ids(&who), vec![bo.clone(), cy.clone()]);
    let listed = staff.client.ask("agent.list", json!({})).await;
    for member in who["members"].as_array().expect("members") {
        let stored = listed["result"]
            .as_array()
            .expect("agents")
            .iter()
            .find(|agent| agent["id"] == member["agent_id"])
            .expect("listed");
        assert_eq!(member["status"], stored["status"], "{member}");
        assert_eq!(member["role"], "member");
    }
    let text = who.to_string();
    for outside in [&zed, &yan] {
        assert!(!text.contains(outside.as_str()), "{outside} in {text}");
    }
    assert!(!text.contains("zed") && !text.contains("yan"), "{text}");
}

#[tokio::test]
async fn a_member_has_no_members_and_may_not_direct() {
    let staff = staff().await;

    let who = whoami(&staff.bo.1).await;

    assert_every_field(&who, &staff.bo.0);
    assert_eq!(who["role"], "member");
    assert_eq!(who["lead"]["agent_id"], staff.ana.0);
    assert_eq!(who["members"], json!([]));
    assert_eq!(who["may_direct"], false);
}

#[tokio::test]
async fn an_agent_with_no_place_answers_every_field_with_no_role_and_the_person_as_lead() {
    let staff = staff().await;
    let loner = unplaced(&staff).await;

    let who = whoami(&loner.1).await;

    assert_every_field(&who, &loner.0);
    assert_eq!(who["role"], "none");
    assert_eq!(who["team"], Value::Null);
    assert_eq!(who["lead"], "person");
    assert_eq!(who["members"], json!([]));
}

/// An agent that no tree row places: it asks from a session with no role.
async fn unplaced(staff: &Staff) -> (String, Caller) {
    let mut client = staff.office.client().await;
    let records = staff.office.records_path().to_owned();
    staff
        .office
        .clis
        .add("free", &credential_body(&records, "free", ""));
    let agent_id = client
        .create_agent(&staff.office, "Free", "free", None)
        .await;
    client.start(&agent_id).await;
    (agent_id, caller_of(&records, "free").await)
}

#[tokio::test]
async fn a_temp_answers_as_a_temp() {
    let staff = staff().await;
    let records = staff.office.records_path().to_owned();
    staff
        .office
        .clis
        .add("tmp", &credential_body(&records, "tmp", ""));
    let mut client = staff.office.client().await;
    let created = client
        .ask(
            "agent.create",
            json!({"name": "Tmp", "command": "tmp", "temp": true, "objective": "Fix the build",
                   "working_folder": staff.office.work_path()}),
        )
        .await;
    assert_eq!(created["ok"], true, "{created}");
    let temp_id = created["result"]["id"].as_str().expect("id").to_owned();
    let caller = caller_of(&records, "tmp").await;

    let who = whoami(&caller).await;

    assert_every_field(&who, &temp_id);
    assert_eq!(who["role"], "temp");
}

#[tokio::test]
async fn a_request_that_names_another_agent_still_answers_about_the_caller() {
    let staff = staff().await;

    let answer = call(
        &staff.bo.1,
        "agent.whoami",
        &json!({"agent_id": staff.zed.0}),
    )
    .await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["agent_id"], staff.bo.0);
    assert!(!answer.to_string().contains(&staff.zed.0), "{answer}");
}

#[tokio::test]
async fn the_persona_and_a_stored_secret_value_show_as_the_office_keeps_them() {
    let mut staff = staff().await;
    let bo = staff.bo.0.clone();
    let persona = format!("Careful.\nKey {FIRST_VALUE} stays.");
    let saved = staff
        .client
        .ask(
            "agent.persona.set",
            json!({"agent_id": bo, "persona": persona}),
        )
        .await;
    assert_eq!(saved["ok"], true, "{saved}");
    save(&mut staff.client, "API_KEY", FIRST_VALUE).await;

    let who = whoami(&staff.bo.1).await;

    assert!(!who.to_string().contains(FIRST_VALUE), "{who}");
    assert_eq!(who["persona"], "Careful.\nKey [secret API_KEY] stays.");
    let briefing = who["briefing"].as_str().expect("briefing");
    assert!(briefing.contains("[secret API_KEY]"), "{briefing}");
}

#[tokio::test]
async fn a_lead_that_loses_a_member_to_another_lead_no_longer_names_it() {
    let staff = staff().await;
    place(&staff.office, &staff.cy.0, Role::Member, Some(&staff.zed.0));

    let who = whoami(&staff.ana.1).await;

    assert_eq!(member_ids(&who), vec![staff.bo.0.clone()]);
    assert!(!who.to_string().contains(&staff.cy.0));
}
