// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Schedule access for agents (0035) through a real server, real agent
//! sessions, and the real helper: a CEO or team lead reads and changes the
//! schedules of its own subtree; a member, an agent with no role, the agent
//! switch, a hold, the limits, the subtree rule, and the version rule refuse
//! with the reason and a record, and the person's open window sees each kept
//! change as an event.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use serde_json::{Value, json};
use support::office_client::{Client, Office, error_text, wait_for};
use tokio::time::timeout;

const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const DEFAULT_CHANGE_LIMIT: usize = 10;
const DEFAULT_PER_AGENT_CAP: usize = 10;
const STALE_TRIALS: usize = 20;
const OUT_OF_REACH_TRIALS: usize = 5;
const MEMBER_REQUESTS: usize = 5;
const NO_ROLE_REQUESTS: usize = 2;
const ROLE_REFUSAL: &str = "schedules are for CEO and team lead agents";
const FAR_LIMIT: &str = "1000";

/// What an agent's session needs to call the helper as that agent.
struct Sender {
    credential: String,
    server_file: String,
}

fn store_of(office: &Office) -> Arc<dyn HierarchyStore> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ))
}

fn place_lead_with_team(office: &Office, lead: &str, team: &str) {
    hierarchy_application::CreateTeamHandler::new(
        store_of(office),
        std::sync::Arc::new(office_harnessd::bridges::SystemClock),
    )
    .handle(
        &hierarchy_application::commands::create_team::CreateTeamRequest {
            name: team.to_owned(),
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

/// A CLI that writes its session's environment to `<records>/<name>.env`.
fn env_cli(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!("env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\nsleep 120\n")
}

async fn sender_of(records: &Path, name: &str) -> Sender {
    let path = records.join(format!("{name}.env"));
    let env = wait_for("the session's environment", || {
        fs::read_to_string(&path).ok()
    })
    .await;
    let value = |variable: &str| {
        env.lines()
            .find_map(|line| line.strip_prefix(&format!("{variable}=")))
            .expect(variable)
            .to_owned()
    };
    Sender {
        credential: value("OFFICE_HARNESS_AGENT_TOKEN"),
        server_file: value("OFFICE_HARNESS_SERVER_FILE"),
    }
}

/// One agent-call request from an agent's live session, on a blocking thread
/// (the server runs on this test's runtime).
async fn call(sender: &Sender, kind: &str, fields: &Value) -> Value {
    let (kind, fields) = (kind.to_owned(), fields.to_string());
    let (credential, server_file) = (sender.credential.clone(), sender.server_file.clone());
    let output = tokio::task::spawn_blocking(move || {
        Command::new(HELPER)
            .args(["agent-call", &kind, &fields])
            .env("OFFICE_HARNESS_AGENT_TOKEN", credential)
            .env("OFFICE_HARNESS_SERVER_FILE", server_file)
            .output()
            .expect("helper")
    })
    .await
    .expect("helper task");
    serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json")
}

struct Fixture {
    office: Office,
    client: Client,
    lead_id: String,
    lead: Sender,
    member_id: String,
    member: Sender,
    loner_id: String,
    loner: Sender,
    other_lead_id: String,
    other_lead: Sender,
    other_member_id: String,
}

/// A team lead `Lead` with its member `Member`, another team lead
/// with its own member, and an agent `Loner` with no role. Every one
/// but the other member is started.
async fn fixture() -> Fixture {
    let office = Office::open().await;
    for name in ["lead", "member", "loner", "other"] {
        office.clis.add(name, &env_cli(office.records_path(), name));
    }
    let mut client = office.client().await;
    let lead_id = client.create_agent(&office, "Lead", "lead", None).await;
    place_lead_with_team(&office, &lead_id, "The Team");
    let member_id = client.create_agent(&office, "Member", "member", None).await;
    place_member(&office, &member_id, &lead_id);
    let loner_id = client.create_agent(&office, "Loner", "loner", None).await;
    let other_lead_id = client
        .create_agent(&office, "Other Lead", "other", None)
        .await;
    place_lead_with_team(&office, &other_lead_id, "Another Team");
    let other_member_id = client
        .create_agent(&office, "Other Member", "member", None)
        .await;
    place_member(&office, &other_member_id, &other_lead_id);
    for id in [&lead_id, &member_id, &loner_id, &other_lead_id] {
        client.start(id).await;
    }
    let records = office.records_path().to_owned();
    let (lead, member, loner, other_lead) = (
        sender_of(&records, "lead").await,
        sender_of(&records, "member").await,
        sender_of(&records, "loner").await,
        sender_of(&records, "other").await,
    );
    Fixture {
        office,
        client,
        lead_id,
        lead,
        member_id,
        member,
        loner_id,
        loner,
        other_lead_id,
        other_lead,
        other_member_id,
    }
}

fn save_fields(name: &str, target: &str) -> Value {
    json!({"name": name, "text": "run the full test suite and report", "target_agent_id": target,
           "repeat": {"kind": "every_hours", "hours": 4}, "on": true})
}

fn temp_fields(name: &str, parent: &str, folder: &str) -> Value {
    json!({"name": name, "text": "check", "target_kind": "new_temp", "parent_agent_id": parent,
           "cli_command": "claude", "working_folder": folder,
           "repeat": {"kind": "every_hours", "hours": 4}, "on": true})
}

async fn made_by(sender: &Sender, name: &str, target: &str) -> Value {
    let answer = call(sender, "schedule.save", &save_fields(name, target)).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["schedule"].clone()
}

async fn schedules_of_person(client: &mut Client) -> Vec<Value> {
    let answer = client.ask("schedule.list", json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["schedules"]
        .as_array()
        .expect("schedules")
        .clone()
}

async fn listed_by(sender: &Sender) -> Vec<Value> {
    let answer = call(sender, "schedule.list", &json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["schedules"]
        .as_array()
        .expect("schedules")
        .clone()
}

async fn refusals_of(client: &mut Client, agent_id: &str) -> Vec<Value> {
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(actions["ok"], true, "{actions}");
    actions["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == "refused")
        .cloned()
        .collect()
}

async fn needs_you_count(client: &mut Client) -> usize {
    let answer = client.ask("needs_you.list", json!({})).await;
    answer["result"]["items"].as_array().expect("items").len()
}

fn refusal_of(answer: &Value) -> &str {
    let (code, message) = error_text(answer);
    assert_eq!(code, "refused", "{answer}");
    message
}

/// The next event of `kind` that satisfies `wanted`, within the 2 seconds the
/// person's window may wait.
async fn event_within_limit(
    watcher: &mut Client,
    kind: &str,
    wanted: impl Fn(&Value) -> bool,
) -> Value {
    timeout(LIVE_UPDATE_LIMIT, async {
        loop {
            let event = watcher.next_event(kind).await;
            if wanted(&event) {
                return event;
            }
        }
    })
    .await
    .expect("the window sees the change within 2 seconds")
}

#[tokio::test]
async fn a_team_lead_lists_makes_edits_switches_off_and_deletes_and_the_window_sees_each() {
    let mut fixture = fixture().await;
    let mut watcher = fixture.office.client().await;
    let items_before = needs_you_count(&mut fixture.client).await;
    let member_id = fixture.member_id.clone();

    let listed = listed_by(&fixture.lead).await;
    assert!(listed.is_empty(), "the lead lists no schedule: {listed:?}");
    let made = made_by(&fixture.lead, "nightly", &member_id).await;
    let id = made["id"].as_str().expect("id").to_owned();
    let seen_made = event_within_limit(&mut watcher, "schedule.changed", |event| {
        event["schedule"]["id"] == id
    })
    .await;
    let edited = call(
        &fixture.lead,
        "schedule.save",
        &json!({"schedule_id": id, "expected_version": made["version"],
                "name": "nightly", "text": "run the tests again", "target_agent_id": member_id,
                "repeat": {"kind": "every_hours", "hours": 6}, "on": true}),
    )
    .await;
    assert_eq!(edited["ok"], true, "{edited}");
    let seen_edit = event_within_limit(&mut watcher, "schedule.changed", |event| {
        event["schedule"]["text"] == "run the tests again"
    })
    .await;
    let switched = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": false,
                "expected_version": edited["result"]["schedule"]["version"]}),
    )
    .await;
    assert_eq!(switched["ok"], true, "{switched}");
    let seen_off = event_within_limit(&mut watcher, "schedule.changed", |event| {
        event["schedule"]["on"] == false
    })
    .await;
    let deleted = call(
        &fixture.lead,
        "schedule.delete",
        &json!({"schedule_id": id,
                "expected_version": switched["result"]["schedule"]["version"]}),
    )
    .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    let seen_removed =
        event_within_limit(&mut watcher, "schedule.removed", |event| event["id"] == id).await;

    let lead_maker = json!({"kind": "agent", "agent_id": fixture.lead_id, "name": "Lead"});
    assert_eq!(made["on"], true);
    assert_eq!(made["version"], 1);
    assert_eq!(made["maker"], lead_maker);
    assert_eq!(made["last_changer"], lead_maker);
    assert_eq!(seen_made["schedule"]["maker"], lead_maker);
    assert_eq!(seen_edit["schedule"]["last_changer"], lead_maker);
    assert_eq!(seen_edit["schedule"]["version"], 2);
    assert_eq!(seen_off["schedule"]["version"], 3);
    assert_eq!(seen_removed["id"], id);
    let kept = schedules_of_person(&mut fixture.client).await;
    assert!(kept.is_empty(), "no schedule is kept: {kept:?}");
    assert_eq!(needs_you_count(&mut fixture.client).await, items_before);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_lead_lists_only_the_schedules_it_reaches_with_their_fields() {
    let mut fixture = fixture().await;
    let (member_id, other_member_id) = (fixture.member_id.clone(), fixture.other_member_id.clone());
    let by_person = fixture
        .client
        .ask("schedule.save", save_fields("by the person", &member_id))
        .await;
    let outside = fixture
        .client
        .ask("schedule.save", save_fields("outside", &other_member_id))
        .await;
    assert_eq!(outside["ok"], true, "{outside}");
    made_by(&fixture.lead, "by the lead", &member_id).await;
    made_by(&fixture.other_lead, "by the other lead", &other_member_id).await;

    let listed = listed_by(&fixture.lead).await;

    let mut names: Vec<&str> = listed
        .iter()
        .map(|schedule| schedule["name"].as_str().expect("name"))
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["by the lead", "by the person"]);
    let person_made = listed
        .iter()
        .find(|schedule| schedule["id"] == by_person["result"]["schedule"]["id"])
        .expect("the person's schedule");
    assert_eq!(person_made["maker"], json!({"kind": "person"}));
    assert_eq!(person_made["version"], 1);
    assert!(person_made["next_due"].is_i64());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn members_and_agents_with_no_role_are_refused_with_the_reason_and_the_refusals_are_recorded()
{
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let kept = made_by(&fixture.lead, "keep me", &member_id).await;
    let id = kept["id"].clone();
    let requests = [
        ("schedule.list", json!({})),
        ("schedule.save", save_fields("sneaky", &member_id)),
        (
            "schedule.switch",
            json!({"schedule_id": id, "on": false, "expected_version": 1}),
        ),
        (
            "schedule.delete",
            json!({"schedule_id": id, "expected_version": 1}),
        ),
        (
            "schedule.save",
            json!({"schedule_id": id, "expected_version": 1, "name": "x", "text": "x",
                   "target_agent_id": member_id, "repeat": {"kind": "every_hours", "hours": 1},
                   "on": true}),
        ),
    ];
    assert_eq!(requests.len(), MEMBER_REQUESTS);

    for (kind, fields) in &requests {
        let answer = call(&fixture.member, kind, fields).await;
        assert!(refusal_of(&answer).starts_with(ROLE_REFUSAL), "{answer}");
        assert!(refusal_of(&answer).ends_with("a member"), "{answer}");
    }
    for (kind, fields) in requests.iter().take(NO_ROLE_REQUESTS) {
        let answer = call(&fixture.loner, kind, fields).await;
        assert!(refusal_of(&answer).ends_with("has no role"), "{answer}");
    }

    let (member_id, loner_id) = (fixture.member_id.clone(), fixture.loner_id.clone());
    assert_eq!(
        refusals_of(&mut fixture.client, &member_id).await.len(),
        MEMBER_REQUESTS
    );
    assert_eq!(
        refusals_of(&mut fixture.client, &loner_id).await.len(),
        NO_ROLE_REQUESTS
    );
    let stored = schedules_of_person(&mut fixture.client).await;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0]["version"], 1);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn six_invalid_makes_are_refused_with_the_rule_named_and_nothing_is_kept() {
    let mut fixture = fixture().await;
    let (lead_id, other_lead_id, other_member_id) = (
        fixture.lead_id.clone(),
        fixture.other_lead_id.clone(),
        fixture.other_member_id.clone(),
    );
    let member_id = fixture.member_id.clone();
    fixture
        .client
        .set_setting("limit_schedule_changes_per_agent", FAR_LIMIT)
        .await;
    fixture.client.set_setting("schedule_cap", "12").await;
    let folder = fixture.office.work_path().to_owned();

    let outside = call(
        &fixture.lead,
        "schedule.save",
        &save_fields("a", &other_member_id),
    )
    .await;
    let itself = call(&fixture.lead, "schedule.save", &save_fields("b", &lead_id)).await;
    let parent = call(
        &fixture.lead,
        "schedule.save",
        &temp_fields("c", &other_lead_id, &folder),
    )
    .await;
    for number in 0..DEFAULT_PER_AGENT_CAP {
        made_by(&fixture.lead, &format!("fill {number}"), &member_id).await;
    }
    let eleventh = call(
        &fixture.lead,
        "schedule.save",
        &save_fields("d", &member_id),
    )
    .await;
    for number in 0..2 {
        let name = format!("person {number}");
        let kept = fixture
            .client
            .ask("schedule.save", save_fields(&name, &member_id))
            .await;
        assert_eq!(kept["ok"], true, "{kept}");
    }
    let beyond_cap = call(
        &fixture.lead,
        "schedule.save",
        &save_fields("e", &member_id),
    )
    .await;

    for answer in [&outside, &itself, &parent] {
        assert!(
            refusal_of(answer).contains("outside what the agent may change"),
            "{answer}"
        );
    }
    assert!(
        refusal_of(&eleventh).contains("cap per agent"),
        "{eleventh}"
    );
    assert!(
        refusal_of(&beyond_cap).contains("schedule cap"),
        "{beyond_cap}"
    );
    assert_eq!(schedules_of_person(&mut fixture.client).await.len(), 12);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn the_eleventh_change_inside_a_minute_is_refused_with_the_limit_and_its_value() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    for number in 0..DEFAULT_CHANGE_LIMIT {
        made_by(&fixture.lead, &format!("kept {number}"), &member_id).await;
    }

    let over = call(
        &fixture.lead,
        "schedule.save",
        &save_fields("over", &member_id),
    )
    .await;

    let reason = refusal_of(&over);
    assert!(reason.contains("schedule changes by one agent"), "{over}");
    assert!(reason.contains("allows 10 per 60 seconds"), "{over}");
    assert_eq!(
        schedules_of_person(&mut fixture.client).await.len(),
        DEFAULT_CHANGE_LIMIT
    );
    let lead_id = fixture.lead_id.clone();
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 1);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_schedule_outside_the_reach_is_refused_five_of_five_and_recorded() {
    let mut fixture = fixture().await;
    let (member_id, other_member_id) = (fixture.member_id.clone(), fixture.other_member_id.clone());
    let by_person = fixture
        .client
        .ask("schedule.save", save_fields("person's", &other_member_id))
        .await["result"]["schedule"]
        .clone();
    let by_other = made_by(&fixture.other_lead, "beside", &other_member_id).await;
    let edit_of = |schedule: &Value| {
        json!({"schedule_id": schedule["id"], "expected_version": 1, "name": "taken",
               "text": "mine now", "target_agent_id": member_id,
               "repeat": {"kind": "every_hours", "hours": 1}, "on": true})
    };
    let requests = [
        ("schedule.save", edit_of(&by_person)),
        (
            "schedule.switch",
            json!({"schedule_id": by_person["id"], "on": false, "expected_version": 1}),
        ),
        (
            "schedule.delete",
            json!({"schedule_id": by_person["id"], "expected_version": 1}),
        ),
        (
            "schedule.switch",
            json!({"schedule_id": by_other["id"], "on": false, "expected_version": 1}),
        ),
        (
            "schedule.delete",
            json!({"schedule_id": by_other["id"], "expected_version": 1}),
        ),
    ];
    assert_eq!(requests.len(), OUT_OF_REACH_TRIALS);

    for (kind, fields) in &requests {
        let answer = call(&fixture.lead, kind, fields).await;
        assert!(
            refusal_of(&answer).contains("outside what the agent may change"),
            "{kind}: {answer}"
        );
    }

    let lead_id = fixture.lead_id.clone();
    assert_eq!(
        refusals_of(&mut fixture.client, &lead_id).await.len(),
        OUT_OF_REACH_TRIALS
    );
    let stored = schedules_of_person(&mut fixture.client).await;
    assert_eq!(stored.len(), 2);
    assert!(stored.iter().all(|schedule| schedule["version"] == 1));
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_stale_version_is_refused_twenty_of_twenty_and_a_current_one_is_kept() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    fixture
        .client
        .set_setting("limit_schedule_changes_per_agent", FAR_LIMIT)
        .await;
    let made = made_by(&fixture.lead, "versioned", &member_id).await;
    let id = made["id"].clone();
    let bumped = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": false, "expected_version": 1}),
    )
    .await;
    assert_eq!(bumped["ok"], true, "{bumped}");

    for trial in 0..STALE_TRIALS {
        let stale = call(
            &fixture.lead,
            "schedule.save",
            &json!({"schedule_id": id, "expected_version": 1, "name": format!("late {trial}"),
                    "text": "late", "target_agent_id": member_id,
                    "repeat": {"kind": "every_hours", "hours": 1}, "on": true}),
        )
        .await;
        assert_eq!(error_text(&stale).0, "conflict", "{stale}");
    }
    let current = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": true,
                "expected_version": bumped["result"]["schedule"]["version"]}),
    )
    .await;

    assert_eq!(current["ok"], true, "{current}");
    assert_eq!(current["result"]["schedule"]["version"], 3);
    let stored = schedules_of_person(&mut fixture.client).await;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0]["name"], "versioned");
    let deleted = call(
        &fixture.lead,
        "schedule.delete",
        &json!({"schedule_id": id, "expected_version": 3}),
    )
    .await;
    let after = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": false, "expected_version": 3}),
    )
    .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(error_text(&after).0, "conflict", "{after}");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_edit_switch_or_delete_without_a_version_is_refused_three_of_three() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let made = made_by(&fixture.lead, "needs a version", &member_id).await;
    let id = made["id"].clone();
    let requests = [
        (
            "schedule.save",
            json!({"schedule_id": id, "name": "x", "text": "x", "target_agent_id": member_id,
                   "repeat": {"kind": "every_hours", "hours": 1}, "on": true}),
        ),
        ("schedule.switch", json!({"schedule_id": id, "on": false})),
        ("schedule.delete", json!({"schedule_id": id})),
    ];

    for (kind, fields) in &requests {
        let answer = call(&fixture.lead, kind, fields).await;
        assert!(refusal_of(&answer).contains("version"), "{kind}: {answer}");
    }

    let stored = schedules_of_person(&mut fixture.client).await;
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0]["version"], 1);
    let lead_id = fixture.lead_id.clone();
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 3);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_request_that_names_an_actor_run_now_and_an_unknown_verb_are_refused() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let made = made_by(&fixture.lead, "mine", &member_id).await;
    let mut smuggled = save_fields("smuggled", &member_id);
    smuggled["actor"] = json!("person");

    let by_actor = call(&fixture.lead, "schedule.save", &smuggled).await;
    let by_caller = call(&fixture.lead, "schedule.list", &json!({"caller": "person"})).await;
    let run_now = call(
        &fixture.lead,
        "schedule.run_now",
        &json!({"schedule_id": made["id"]}),
    )
    .await;
    let unknown = call(
        &fixture.lead,
        "schedule.history",
        &json!({"schedule_id": made["id"]}),
    )
    .await;

    assert!(refusal_of(&by_actor).contains("actor"), "{by_actor}");
    assert!(refusal_of(&by_caller).contains("caller"), "{by_caller}");
    assert_eq!(refusal_of(&run_now), "only the person makes schedules");
    assert_eq!(refusal_of(&unknown), "only the person makes schedules");
    assert_eq!(schedules_of_person(&mut fixture.client).await.len(), 1);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn with_the_agent_switch_off_every_request_is_refused_with_that_reason() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let made = made_by(&fixture.lead, "mine", &member_id).await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "off")
        .await;

    let requests = [
        ("schedule.list", json!({})),
        ("schedule.save", save_fields("blocked", &member_id)),
        (
            "schedule.switch",
            json!({"schedule_id": made["id"], "on": false, "expected_version": 1}),
        ),
        (
            "schedule.delete",
            json!({"schedule_id": made["id"], "expected_version": 1}),
        ),
        ("schedule.run_now", json!({"schedule_id": made["id"]})),
    ];
    for (kind, fields) in &requests[..4] {
        let answer = call(&fixture.lead, kind, fields).await;
        assert!(
            refusal_of(&answer).contains("switched this off"),
            "{kind}: {answer}"
        );
    }

    fixture
        .client
        .set_setting("agents_manage_schedules", "on")
        .await;
    assert_eq!(listed_by(&fixture.lead).await.len(), 1);
    let lead_id = fixture.lead_id.clone();
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 4);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_hold_on_the_agent_refuses_a_read_and_a_change() {
    let mut fixture = fixture().await;
    let (lead_id, member_id) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let held = fixture
        .client
        .ask("hold.set", json!({"agent_id": lead_id}))
        .await;
    assert_eq!(held["ok"], true, "{held}");

    let read = call(&fixture.lead, "schedule.list", &json!({})).await;
    let change = call(
        &fixture.lead,
        "schedule.save",
        &save_fields("held", &member_id),
    )
    .await;

    assert!(refusal_of(&read).contains("on hold"), "{read}");
    assert!(refusal_of(&change).contains("on hold"), "{change}");
    let kept = schedules_of_person(&mut fixture.client).await;
    assert!(kept.is_empty(), "no schedule is kept: {kept:?}");
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 2);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_lead_never_reaches_a_schedule_of_another_lead_whatever_the_names_are() {
    let mut fixture = fixture().await;
    let (member_id, other_member_id) = (fixture.member_id.clone(), fixture.other_member_id.clone());
    let theirs = made_by(&fixture.other_lead, "Lead", &other_member_id).await;
    let mine = made_by(&fixture.lead, "Other Lead", &member_id).await;

    let seen_by_lead = listed_by(&fixture.lead).await;
    let seen_by_other = listed_by(&fixture.other_lead).await;
    let take_over = call(
        &fixture.lead,
        "schedule.delete",
        &json!({"schedule_id": theirs["id"], "expected_version": 1}),
    )
    .await;

    assert_eq!(seen_by_lead.len(), 1);
    assert_eq!(seen_by_lead[0]["id"], mine["id"]);
    assert_eq!(seen_by_other.len(), 1);
    assert_eq!(seen_by_other[0]["id"], theirs["id"]);
    assert!(refusal_of(&take_over).contains("outside what the agent may change"));
    assert_eq!(schedules_of_person(&mut fixture.client).await.len(), 2);
    fixture.office.serving.stop().await;
}

const SWITCH_REFUSAL: &str = "only the person switches it on";
const OUT_OF_REACH_REFUSAL: &str = "outside what the agent may change";

/// A save of the new-temp schedule `id` with the template given, from an
/// agent that read `version`.
fn template_edit(id: &Value, version: &Value, parent: &str, template: &Value) -> Value {
    let mut fields = temp_fields("template", parent, "");
    fields["schedule_id"] = id.clone();
    fields["expected_version"] = version.clone();
    for (field, value) in template.as_object().expect("template fields") {
        fields[field.as_str()] = value.clone();
    }
    fields
}

async fn switched_by_person(client: &mut Client, id: &Value, on: bool) -> Value {
    let answer = client
        .ask("schedule.switch", json!({"schedule_id": id, "on": on}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["schedule"].clone()
}

#[tokio::test]
async fn a_lead_edit_of_the_command_the_folder_or_the_worktree_of_a_schedule_of_the_person_switches_it_off()
 {
    let mut fixture = fixture().await;
    let lead_id = fixture.lead_id.clone();
    let folder = fixture.office.work_path().to_owned();
    let other_folder = fixture.office.records_path().display().to_string();
    let made = fixture
        .client
        .ask("schedule.save", temp_fields("template", &lead_id, &folder))
        .await;
    assert_eq!(made["ok"], true, "{made}");
    let mut schedule = made["result"]["schedule"].clone();
    let base = json!({"cli_command": "claude", "working_folder": folder, "own_worktree": true});
    let edits = [
        ("cli_command", json!("codex")),
        ("working_folder", json!(other_folder)),
        ("own_worktree", json!(false)),
    ];

    for (field, value) in edits {
        if schedule["on"] == false {
            schedule = switched_by_person(&mut fixture.client, &schedule["id"], true).await;
        }
        assert_eq!(schedule["on"], true, "{field}");
        let mut template = base.clone();
        template[field] = value;
        let edited = call(
            &fixture.lead,
            "schedule.save",
            &template_edit(&schedule["id"], &schedule["version"], &lead_id, &template),
        )
        .await;
        assert_eq!(edited["ok"], true, "{field}: {edited}");
        schedule = edited["result"]["schedule"].clone();
        assert_eq!(schedule["on"], false, "{field}");
        assert_eq!(schedule["off_reason"], "changed_by_agent", "{field}");
        assert_eq!(schedule["maker"]["kind"], "person", "{field}");
    }
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_lead_edit_of_the_text_of_a_schedule_of_the_person_that_is_off_sets_the_reason() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let mut fields = save_fields("quiet", &member_id);
    fields["on"] = json!(false);
    let made = fixture.client.ask("schedule.save", fields).await;
    assert_eq!(made["ok"], true, "{made}");
    let schedule = made["result"]["schedule"].clone();
    assert_eq!(schedule["off_reason"], Value::Null);

    let mut edit = save_fields("quiet", &member_id);
    edit["on"] = json!(false);
    edit["text"] = json!("another directive");
    edit["schedule_id"] = schedule["id"].clone();
    edit["expected_version"] = schedule["version"].clone();
    let edited = call(&fixture.lead, "schedule.save", &edit).await;

    assert_eq!(edited["ok"], true, "{edited}");
    assert_eq!(
        edited["result"]["schedule"]["off_reason"],
        "changed_by_agent"
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_switch_that_changes_nothing_takes_no_rate_slot() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let made = made_by(&fixture.lead, "steady", &member_id).await;
    let same = json!({"schedule_id": made["id"], "on": true, "expected_version": 1});

    for number in 0..=DEFAULT_CHANGE_LIMIT {
        let answer = call(&fixture.lead, "schedule.switch", &same).await;
        assert_eq!(answer["ok"], true, "no-op switch {number}: {answer}");
        assert_eq!(answer["result"]["schedule"]["version"], 1);
    }
    let off = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": made["id"], "on": false, "expected_version": 1}),
    )
    .await;

    assert_eq!(off["ok"], true, "{off}");
    assert_eq!(off["result"]["schedule"]["version"], 2);
    let lead_id = fixture.lead_id.clone();
    let refused = refusals_of(&mut fixture.client, &lead_id).await;
    assert_eq!(refused, Vec::<Value>::new());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_schedule_the_person_switched_off_stays_off_for_the_lead_and_the_leads_own_off_does_not()
{
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let by_person = made_by(&fixture.lead, "person off", &member_id).await;
    let by_lead = made_by(&fixture.lead, "lead off", &member_id).await;

    let off = switched_by_person(&mut fixture.client, &by_person["id"], false).await;
    let refused = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": by_person["id"], "on": true, "expected_version": off["version"]}),
    )
    .await;
    let lead_off = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": by_lead["id"], "on": false, "expected_version": 1}),
    )
    .await;
    let lead_on = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": by_lead["id"], "on": true,
                "expected_version": lead_off["result"]["schedule"]["version"]}),
    )
    .await;
    let on_again = switched_by_person(&mut fixture.client, &by_person["id"], true).await;

    assert_eq!(off["off_reason"], "switched_off_by_person");
    assert!(refusal_of(&refused).contains(SWITCH_REFUSAL), "{refused}");
    assert_eq!(lead_off["result"]["schedule"]["off_reason"], Value::Null);
    assert_eq!(lead_on["ok"], true, "{lead_on}");
    assert_eq!(lead_on["result"]["schedule"]["on"], true);
    assert_eq!(on_again["on"], true);
    assert_eq!(on_again["off_reason"], Value::Null);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_agent_that_takes_the_name_of_a_gone_agent_reaches_none_of_its_schedules() {
    let mut fixture = fixture().await;
    let other_member_id = fixture.other_member_id.clone();
    let made = made_by(&fixture.other_lead, "theirs", &other_member_id).await;
    assert_eq!(made["maker"]["name"], "Other Lead");
    let other_lead_id = fixture.other_lead_id.clone();
    let stopped = fixture
        .client
        .ask("agent.stop", json!({"agent_id": other_lead_id}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    fixture
        .client
        .wait_for_status(&other_lead_id, "stopped")
        .await;
    let deleted = fixture
        .client
        .ask(
            "agent.delete",
            json!({"agent_id": other_lead_id, "include_descendants": true, "descendant_count": 1}),
        )
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    let records = fixture.office.records_path().to_owned();
    fixture
        .office
        .clis
        .add("reborn", &env_cli(&records, "reborn"));
    let reborn_id = fixture
        .client
        .create_agent(&fixture.office, "Other Lead", "reborn", None)
        .await;
    place_lead_with_team(&fixture.office, &reborn_id, "Reborn Team");
    fixture.client.start(&reborn_id).await;
    let reborn = sender_of(&records, "reborn").await;

    let listed = listed_by(&reborn).await;
    let edit = call(
        &reborn,
        "schedule.save",
        &json!({"schedule_id": made["id"], "expected_version": 1, "name": "theirs",
                "text": "taken over", "target_agent_id": other_member_id,
                "repeat": {"kind": "every_hours", "hours": 4}, "on": true}),
    )
    .await;
    let switch = call(
        &reborn,
        "schedule.switch",
        &json!({"schedule_id": made["id"], "on": false, "expected_version": 1}),
    )
    .await;
    let delete = call(
        &reborn,
        "schedule.delete",
        &json!({"schedule_id": made["id"], "expected_version": 1}),
    )
    .await;

    assert_eq!(listed, Vec::<Value>::new());
    for answer in [&edit, &switch, &delete] {
        assert!(
            refusal_of(answer).contains(OUT_OF_REACH_REFUSAL),
            "{answer}"
        );
    }
    let kept = schedules_of_person(&mut fixture.client).await;
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["text"], made["text"]);
    assert_eq!(kept[0]["last_changer"], made["last_changer"]);
    fixture.office.serving.stop().await;
}
