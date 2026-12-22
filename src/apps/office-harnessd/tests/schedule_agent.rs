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
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use jiff::tz::TimeZone;
use kernel::Timestamp;
use office_harnessd::bridges::ScheduleTime;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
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
const FOLDER_MISSING_NOTICE: &str = "its working folder does not exist, so the schedule is off";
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
    Box::pin(fixture_on(Box::pin(Office::open()).await)).await
}

/// Boxed because the fixture future is too large to sit on the stack.
fn fixture_on(office: Office) -> std::pin::Pin<Box<impl std::future::Future<Output = Fixture>>> {
    Box::pin(async move {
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
    })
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
    assert_eq!(
        refusal_of(&run_now),
        "this schedule request is for the person only; an agent may read, save, switch, and delete schedules"
    );
    assert_eq!(
        refusal_of(&unknown),
        "this schedule request is for the person only; an agent may read, save, switch, and delete schedules"
    );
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
    // The delete of the maker switches the schedule off, which is version 2.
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
    let archived = fixture.client.archive(&other_lead_id).await;
    assert_eq!(archived["ok"], true, "{archived}");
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
        &json!({"schedule_id": made["id"], "expected_version": 2, "name": "theirs",
                "text": "taken over", "target_agent_id": other_member_id,
                "repeat": {"kind": "every_hours", "hours": 4}, "on": true}),
    )
    .await;
    let switch = call(
        &reborn,
        "schedule.switch",
        &json!({"schedule_id": made["id"], "on": false, "expected_version": 2}),
    )
    .await;
    let delete = call(
        &reborn,
        "schedule.delete",
        &json!({"schedule_id": made["id"], "expected_version": 2}),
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
    // The archive switched the schedule off for the archive of its maker; the
    // delete then removed its target, so the reason is the deletion (0044/FR-007).
    assert_eq!(kept[0]["off_reason"], "target_deleted");
    assert_eq!(kept[0]["last_changer"], json!({"kind": "office"}));
    fixture.office.serving.stop().await;
}

const SWITCH_OFF_REQUESTS: usize = 5;
const PERSON_EDITS: usize = 5;
const FIELD_EDITS: usize = 2;

/// The schedule notifications, in no order.
async fn schedule_notices(client: &mut Client) -> Vec<Value> {
    let listed = client.ask("notification.list", json!({})).await;
    assert_eq!(listed["ok"], true, "{listed}");
    listed["result"]
        .as_array()
        .expect("notifications")
        .iter()
        .filter(|notice| notice["event"] == "schedule")
        .cloned()
        .collect()
}

/// The text of each schedule notification, sorted.
fn notice_texts(notices: &[Value]) -> Vec<String> {
    let mut texts: Vec<String> = notices
        .iter()
        .map(|notice| notice["detail"].as_str().expect("detail").to_owned())
        .collect();
    texts.sort();
    texts
}

/// The schedule changes in the agent's details, oldest first.
async fn change_entries(client: &mut Client, agent_id: &str) -> Vec<Value> {
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(actions["ok"], true, "{actions}");
    let mut entries: Vec<Value> = actions["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == "schedule_change")
        .cloned()
        .collect();
    entries.sort_by_key(|entry| entry["id"].as_i64());
    entries
}

async fn runs_and_changes(client: &mut Client, id: &Value) -> (Vec<Value>, Vec<Value>) {
    let answer = client
        .ask("schedule.history", json!({"schedule_id": id}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    let list = |name: &str| answer["result"][name].as_array().expect(name).clone();
    (list("runs"), list("changes"))
}

fn listed_named<'a>(listed: &'a [Value], name: &str) -> &'a Value {
    listed
        .iter()
        .find(|schedule| schedule["name"] == name)
        .unwrap_or_else(|| panic!("no schedule named {name}: {listed:?}"))
}

async fn made_by_person(client: &mut Client, name: &str, target: &str) -> Value {
    let answer = client.ask("schedule.save", save_fields(name, target)).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["schedule"].clone()
}

#[tokio::test]
async fn five_kept_agent_changes_are_recorded_listed_and_notified_once_each_and_nothing_else_is() {
    let mut fixture = fixture().await;
    let (lead_id, member_id) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let items_before = needs_you_count(&mut fixture.client).await;

    let made = made_by(&fixture.lead, "nightly", &member_id).await;
    let id = made["id"].clone();
    let no_op = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": true, "expected_version": 1}),
    )
    .await;
    let stale = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": false, "expected_version": 7}),
    )
    .await;
    let edited = call(
        &fixture.lead,
        "schedule.save",
        &json!({"schedule_id": id, "expected_version": 1, "name": "nightly",
                "text": "run the tests again", "target_agent_id": member_id,
                "repeat": {"kind": "every_hours", "hours": 6}, "on": true}),
    )
    .await;
    let off = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": false, "expected_version": 2}),
    )
    .await;
    let on = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": id, "on": true, "expected_version": 3}),
    )
    .await;
    let deleted = call(
        &fixture.lead,
        "schedule.delete",
        &json!({"schedule_id": id, "expected_version": 4}),
    )
    .await;

    assert_eq!(no_op["ok"], true, "{no_op}");
    assert_eq!(
        error_text(&stale),
        ("conflict", "the schedule changed since it was read")
    );
    for kept in [&edited, &off, &on, &deleted] {
        assert_eq!(kept["ok"], true, "{kept}");
    }
    let entries = change_entries(&mut fixture.client, &lead_id).await;
    let details: Vec<&str> = entries
        .iter()
        .map(|entry| entry["detail"].as_str().expect("detail"))
        .collect();
    let schedule_id = id.as_str().expect("schedule id");
    assert_eq!(
        details,
        [
            format!("schedule \"nightly\" ({schedule_id}) made"),
            format!("schedule \"nightly\" ({schedule_id}) edited (text, repeat)"),
            format!("schedule \"nightly\" ({schedule_id}) switched off (switched_on)"),
            format!("schedule \"nightly\" ({schedule_id}) switched on (switched_on)"),
            format!("schedule \"nightly\" ({schedule_id}) deleted"),
        ]
    );
    for entry in &entries {
        assert_eq!(entry["actor"], format!("agent:{lead_id}"));
        assert_eq!(entry["agent_id"], lead_id.as_str());
        assert!(entry["at"].as_i64().is_some_and(|at| at > 0), "{entry}");
    }
    let notices = schedule_notices(&mut fixture.client).await;
    assert_eq!(
        notice_texts(&notices),
        [
            "Lead deleted schedule \"nightly\"",
            "Lead edited schedule \"nightly\" (text, repeat)",
            "Lead made schedule \"nightly\"",
            "Lead switched off schedule \"nightly\" (switched_on)",
            "Lead switched on schedule \"nightly\" (switched_on)",
        ]
    );
    assert!(
        notices
            .iter()
            .all(|notice| notice["agent_id"] == lead_id.as_str()
                && notice["agent_name"] == "nightly"),
        "{notices:?}"
    );
    assert_eq!(needs_you_count(&mut fixture.client).await, items_before);
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 1);
    let kept = schedules_of_person(&mut fixture.client).await;
    assert_eq!(
        kept,
        Vec::<Value>::new(),
        "the schedule is gone, its record stays"
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_refused_request_adds_no_record_and_no_notification() {
    let mut fixture = fixture().await;
    let (lead_id, other_member_id) = (fixture.lead_id.clone(), fixture.other_member_id.clone());

    let outside = call(
        &fixture.lead,
        "schedule.save",
        &save_fields("outside", &other_member_id),
    )
    .await;
    let loner = call(&fixture.loner, "schedule.list", &json!({})).await;

    assert!(refusal_of(&outside).contains("outside"), "{outside}");
    assert!(refusal_of(&loner).contains(ROLE_REFUSAL), "{loner}");
    assert_eq!(change_entries(&mut fixture.client, &lead_id).await.len(), 0);
    assert_eq!(schedule_notices(&mut fixture.client).await.len(), 0);
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 1);
    fixture.office.serving.stop().await;
}

/// The form of the person's save of a schedule, as the window sends it.
fn person_form(schedule: &Value, on: bool) -> Value {
    json!({"schedule_id": schedule["id"], "expected_version": schedule["version"],
           "name": format!("{} by the person", schedule["name"].as_str().expect("name")), "text": schedule["text"],
           "target_agent_id": schedule["target_agent_id"],
           "repeat": {"kind": "every_hours", "hours": 4}, "on": on})
}

#[tokio::test]
async fn a_person_edit_while_the_schedule_is_off_or_that_switches_it_off_keeps_the_lead_from_switching_on()
 {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    made_by(&fixture.lead, "kill switch", &member_id).await;
    let running = made_by(&fixture.lead, "form off", &member_id).await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "off")
        .await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "on")
        .await;
    let listed = schedules_of_person(&mut fixture.client).await;
    let swept_now = listed_named(&listed, "kill switch").clone();
    let running_now = listed_named(&listed, "form off").clone();
    assert_eq!(swept_now["off_reason"], "agent_switch_off");
    assert_eq!(running_now["off_reason"], "agent_switch_off");
    let switched_on = switched_by_person(&mut fixture.client, &running["id"], true).await;

    let renamed = fixture
        .client
        .ask("schedule.save", person_form(&swept_now, false))
        .await;
    let off_by_form = fixture
        .client
        .ask("schedule.save", person_form(&switched_on, false))
        .await;

    assert_eq!(renamed["ok"], true, "{renamed}");
    assert_eq!(off_by_form["ok"], true, "{off_by_form}");
    let renamed = &renamed["result"]["schedule"];
    let off_by_form = &off_by_form["result"]["schedule"];
    assert_eq!(renamed["off_reason"], "agent_switch_off");
    assert_eq!(off_by_form["off_reason"], "switched_off_by_person");
    for schedule in [renamed, off_by_form] {
        let refused = call(
            &fixture.lead,
            "schedule.switch",
            &json!({"schedule_id": schedule["id"], "on": true,
                    "expected_version": schedule["version"]}),
        )
        .await;
        assert!(refusal_of(&refused).contains(SWITCH_REFUSAL), "{refused}");
    }
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_lead_cannot_delete_an_office_off_schedule_and_the_person_can() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let made = made_by(&fixture.lead, "kept for the person", &member_id).await;
    let off = switched_by_person(&mut fixture.client, &made["id"], false).await;

    let refused = call(
        &fixture.lead,
        "schedule.delete",
        &json!({"schedule_id": made["id"], "expected_version": off["version"]}),
    )
    .await;

    let message = refusal_of(&refused);
    assert!(message.contains("switched_off_by_person"), "{refused}");
    assert!(message.contains("ask the person"), "{refused}");
    let listed = schedules_of_person(&mut fixture.client).await;
    assert_eq!(listed.len(), 1, "the schedule and its cap slot stay");
    let deleted = fixture
        .client
        .ask("schedule.delete", json!({"schedule_id": made["id"]}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn switching_agent_schedules_off_switches_off_every_agent_schedule_that_is_on() {
    let (office, time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let (lead_id, member_id) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let names = ["one", "two", "three"];
    for name in names {
        made_by(&fixture.lead, name, &member_id).await;
    }
    let by_lead_off = made_by(&fixture.lead, "lead off", &member_id).await;
    let lead_off = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": by_lead_off["id"], "on": false, "expected_version": 1}),
    )
    .await;
    assert_eq!(lead_off["ok"], true, "{lead_off}");
    let person_on = made_by_person(&mut fixture.client, "person on", &member_id).await;
    let notices_before = schedule_notices(&mut fixture.client).await.len();

    let started = std::time::Instant::now();
    fixture
        .client
        .set_setting("agents_manage_schedules", "off")
        .await;
    let listed = schedules_of_person(&mut fixture.client).await;
    assert!(
        started.elapsed() < LIVE_UPDATE_LIMIT,
        "the sweep took too long"
    );
    time.pass_one_due_time();
    tokio::time::sleep(ROUND_TICK * ROUNDS_AFTER_DUE).await;

    for name in names {
        let schedule = listed_named(&listed, name);
        assert_eq!(schedule["on"], false, "{name}");
        assert_eq!(schedule["off_reason"], "agent_switch_off", "{name}");
        assert_eq!(
            schedule["last_changer"],
            json!({"kind": "office"}),
            "{name}"
        );
        assert_eq!(schedule["version"], 2, "{name}");
        let (runs, changes) = runs_and_changes(&mut fixture.client, &schedule["id"]).await;
        assert_eq!(runs, Vec::<Value>::new(), "{name} made no run past due");
        assert_eq!(changes[0]["kind"], "switched_off", "{name}");
        assert_eq!(changes[0]["changer"], json!({"kind": "office"}), "{name}");
    }
    let untouched = listed_named(&listed, "lead off");
    assert_eq!(untouched["version"], 2);
    assert_eq!(untouched["off_reason"], Value::Null);
    let person = listed_named(&listed, "person on");
    assert_eq!(person["on"], true);
    assert_eq!(person["version"], person_on["version"]);
    let notices = schedule_notices(&mut fixture.client).await;
    let swept: Vec<&Value> = notices
        .iter()
        .filter(|notice| {
            notice["detail"]
                .as_str()
                .is_some_and(|text| text.starts_with("switched off because"))
        })
        .collect();
    assert_eq!(notices.len() - notices_before, names.len());
    assert_eq!(swept.len(), names.len());
    let mut swept_names: Vec<&str> = swept
        .iter()
        .map(|notice| notice["agent_name"].as_str().expect("schedule name"))
        .collect();
    swept_names.sort_unstable();
    assert_eq!(swept_names, ["one", "three", "two"]);
    let again = fixture
        .client
        .ask(
            "settings.set",
            json!({"key": "agents_manage_schedules", "value": "off"}),
        )
        .await;
    assert_eq!(again["ok"], true, "{again}");
    assert_eq!(
        schedule_notices(&mut fixture.client).await.len(),
        notices.len(),
        "a second switch off finds nothing that is on"
    );
    assert_eq!(change_entries(&mut fixture.client, &lead_id).await.len(), 5);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn while_agent_schedules_are_off_five_requests_are_refused_and_switching_on_switches_nothing_on()
 {
    let mut fixture = fixture().await;
    let (lead_id, member_id) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let mut agent_made = Vec::new();
    for name in ["one", "two", "three", "four"] {
        agent_made.push(made_by(&fixture.lead, name, &member_id).await);
    }
    let person_off = {
        let mut fields = save_fields("person off", &member_id);
        fields["on"] = json!(false);
        let answer = fixture.client.ask("schedule.save", fields).await;
        answer["result"]["schedule"].clone()
    };
    switched_by_person(&mut fixture.client, &agent_made[3]["id"], false).await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "off")
        .await;

    let id = &agent_made[0]["id"];
    let requests = [
        ("schedule.list", json!({})),
        ("schedule.save", save_fields("blocked", &member_id)),
        (
            "schedule.switch",
            json!({"schedule_id": id, "on": true, "expected_version": 2}),
        ),
        (
            "schedule.switch",
            json!({"schedule_id": id, "on": false, "expected_version": 2}),
        ),
        (
            "schedule.delete",
            json!({"schedule_id": id, "expected_version": 2}),
        ),
    ];
    assert_eq!(requests.len(), SWITCH_OFF_REQUESTS);
    for (kind, fields) in &requests {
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
    let listed = schedules_of_person(&mut fixture.client).await;
    assert!(
        listed
            .iter()
            .filter(|schedule| schedule["name"] != "person off")
            .all(|schedule| schedule["on"] == false),
        "switching on switched a schedule on: {listed:?}"
    );
    let version_of = |name: &str| listed_named(&listed, name)["version"].clone();
    let switch_on = |name: &str, schedule: &Value| {
        (
            name.to_owned(),
            json!({"schedule_id": schedule["id"], "on": true, "expected_version": version_of(name)}),
        )
    };
    let attempts = [
        switch_on("one", &agent_made[0]),
        switch_on("two", &agent_made[1]),
        switch_on("three", &agent_made[2]),
        switch_on("four", &agent_made[3]),
        switch_on("person off", &person_off),
    ];
    assert_eq!(attempts.len(), SWITCH_OFF_REQUESTS);
    for (name, fields) in &attempts {
        let answer = call(&fixture.lead, "schedule.switch", fields).await;
        let reason = refusal_of(&answer);
        assert!(
            reason.contains("only the person switches it on")
                || reason.contains("does not switch on a schedule of the person"),
            "{name}: {answer}"
        );
    }
    let after = schedules_of_person(&mut fixture.client).await;
    assert_eq!(
        after
            .iter()
            .filter(|schedule| schedule["on"] == true)
            .count(),
        0
    );
    assert_eq!(
        refusals_of(&mut fixture.client, &lead_id).await.len(),
        2 * SWITCH_OFF_REQUESTS
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_lead_edits_five_schedules_of_the_person_and_the_person_sees_who_changed_what() {
    let mut fixture = fixture().await;
    let (lead_id, member_id) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let mut owned = Vec::new();
    for name in ["a", "b", "c", "d", "e"] {
        owned.push(made_by_person(&mut fixture.client, name, &member_id).await);
    }
    let items_before = needs_you_count(&mut fixture.client).await;
    let notices_before = schedule_notices(&mut fixture.client).await.len();
    let edits = [
        ("a", json!({"text": "another directive"})),
        ("b", json!({"text": "yet another directive"})),
        (
            "c",
            json!({"text": "third", "repeat": {"kind": "every_hours", "hours": 2}}),
        ),
        ("d", json!({"repeat": {"kind": "every_hours", "hours": 8}})),
        ("e", json!({"name": "e renamed"})),
    ];
    assert_eq!(edits.len(), PERSON_EDITS);

    for (schedule, (name, changes)) in owned.iter().zip(&edits) {
        let mut fields = save_fields(name, &member_id);
        fields["schedule_id"] = schedule["id"].clone();
        fields["expected_version"] = json!(1);
        for (field, value) in changes.as_object().expect("fields") {
            fields[field.as_str()] = value.clone();
        }
        let answer = call(&fixture.lead, "schedule.save", &fields).await;
        assert_eq!(answer["ok"], true, "{name}: {answer}");
    }

    let listed = schedules_of_person(&mut fixture.client).await;
    let lead_changer = json!({"kind": "agent", "agent_id": lead_id, "name": "Lead"});
    for (index, schedule) in owned.iter().enumerate() {
        let now = listed
            .iter()
            .find(|stored| stored["id"] == schedule["id"])
            .expect("kept");
        assert_eq!(now["maker"], json!({"kind": "person"}));
        assert_eq!(now["last_changer"], lead_changer);
        assert_eq!(now["version"], 2);
        let directive_edit = index < PERSON_EDITS - FIELD_EDITS;
        assert_eq!(now["on"], !directive_edit, "schedule {index}");
        let reason = if directive_edit {
            json!("changed_by_agent")
        } else {
            Value::Null
        };
        assert_eq!(now["off_reason"], reason, "schedule {index}");
        let (_, changes) = runs_and_changes(&mut fixture.client, &schedule["id"]).await;
        assert_eq!(
            changes.len(),
            2,
            "the make and the edit of schedule {index}"
        );
        assert_eq!(changes[0]["kind"], "edited");
        assert_eq!(changes[0]["changer"], lead_changer);
    }
    let notices = schedule_notices(&mut fixture.client).await;
    assert_eq!(notices.len() - notices_before, PERSON_EDITS);
    assert_eq!(needs_you_count(&mut fixture.client).await, items_before);
    let entries = change_entries(&mut fixture.client, &lead_id).await;
    assert_eq!(entries.len(), PERSON_EDITS);

    for schedule in &owned {
        let answer = call(
            &fixture.lead,
            "schedule.switch",
            &json!({"schedule_id": schedule["id"], "on": true, "expected_version": 2}),
        )
        .await;
        assert!(
            refusal_of(&answer).contains("does not switch on a schedule of the person"),
            "{answer}"
        );
    }
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn the_person_edits_switches_runs_and_deletes_every_schedule_whoever_changed_it_last() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let by_lead = made_by(&fixture.lead, "by lead", &member_id).await;
    let edited_by_lead = made_by_person(&mut fixture.client, "edited by lead", &member_id).await;
    let mut edit = save_fields("edited by lead", &member_id);
    edit["schedule_id"] = edited_by_lead["id"].clone();
    edit["expected_version"] = json!(1);
    edit["text"] = json!("changed by the lead");
    assert_eq!(
        call(&fixture.lead, "schedule.save", &edit).await["ok"],
        true
    );
    let swept = made_by(&fixture.lead, "swept", &member_id).await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "off")
        .await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "on")
        .await;

    for (name, schedule) in [
        ("by lead", &by_lead),
        ("edited by lead", &edited_by_lead),
        ("swept", &swept),
    ] {
        let current = schedules_of_person(&mut fixture.client)
            .await
            .into_iter()
            .find(|stored| stored["id"] == schedule["id"])
            .expect("kept");
        let mut person_edit = save_fields(name, &member_id);
        person_edit["schedule_id"] = schedule["id"].clone();
        person_edit["text"] = json!("the person's text");
        person_edit["on"] = json!(false);
        let edited = fixture.client.ask("schedule.save", person_edit).await;
        assert_eq!(edited["ok"], true, "{name}: {edited}");
        assert_eq!(
            edited["result"]["schedule"]["last_changer"],
            json!({"kind": "person"})
        );
        assert_eq!(
            edited["result"]["schedule"]["version"],
            current["version"].as_u64().expect("version") + 1
        );
        let on = switched_by_person(&mut fixture.client, &schedule["id"], true).await;
        assert_eq!(on["on"], true, "{name}");
        assert_eq!(on["off_reason"], Value::Null, "{name}");
        let run = fixture
            .client
            .ask("schedule.run_now", json!({"schedule_id": schedule["id"]}))
            .await;
        assert_eq!(run["ok"], true, "{name}: {run}");
        let deleted = fixture
            .client
            .ask("schedule.delete", json!({"schedule_id": schedule["id"]}))
            .await;
        assert_eq!(deleted["ok"], true, "{name}: {deleted}");
    }
    assert_eq!(
        schedules_of_person(&mut fixture.client).await,
        Vec::<Value>::new()
    );
    fixture.office.serving.stop().await;
}

const HOUR_MILLIS: i64 = 3_600_000;
const SECOND_MILLIS: i64 = 1_000;
const ROUND_TICK: Duration = Duration::from_millis(50);
const ROUNDS_AFTER_DUE: u32 = 6;
const RESULT_LIMIT: Duration = Duration::from_secs(60);
const RESULT_POLL: Duration = Duration::from_millis(50);
const SCHEDULES_PER_CASE: usize = 5;
const AGENT_MADE_SCHEDULES: usize = 3;
const MAKER_ROLE_NOTICE: &str = "its maker is no longer a CEO or team lead, so the schedule is off";
const MAKER_ARCHIVED_NOTICE: &str = "its maker is archived, so the schedule is off";
const OUT_OF_SUBTREE_NOTICE: &str =
    "its target or parent is no longer in the subtree of its maker, so the schedule is off";

/// A clock that the test sets; the server keeps a reference for as long as it
/// runs, so the fake lives for the process.
#[derive(Debug)]
struct FakeTime(AtomicI64, Mutex<TimeZone>);

impl FakeTime {
    fn leak() -> &'static Self {
        let start = "2026-03-02T10:00:00Z"
            .parse::<jiff::Timestamp>()
            .expect("a timestamp")
            .as_millisecond();
        Box::leak(Box::new(Self(
            AtomicI64::new(start),
            Mutex::new(TimeZone::UTC),
        )))
    }

    /// Past the next due time of an every-4-hours schedule.
    fn pass_one_due_time(&self) {
        let passed = 4 * HOUR_MILLIS + SECOND_MILLIS;
        self.0.fetch_add(passed, Ordering::SeqCst);
    }
}

impl ScheduleTime for FakeTime {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(self.0.load(Ordering::SeqCst))
    }

    fn zone(&self) -> TimeZone {
        self.1.lock().expect("zone").clone()
    }
}

async fn timed_office() -> (Office, &'static FakeTime) {
    let time = FakeTime::leak();
    let options = ServerOptions {
        schedule_tick: ROUND_TICK,
        schedule_time: Some(time),
        ..ServerOptions::default()
    };
    (
        Office::open_with_options(FakeClis::new(), options).await,
        time,
    )
}

/// Three schedules of `maker` for `target` and two new-temp schedules under
/// `parent`, all on, as the names say.
async fn five_schedules_of(maker: &Sender, target: &str, parent: &str, folder: &str) -> Vec<Value> {
    let mut made = Vec::new();
    for number in 0..SCHEDULES_PER_CASE {
        let name = format!("case {number}");
        let fields = if number < AGENT_MADE_SCHEDULES {
            save_fields(&name, target)
        } else {
            temp_fields(&name, parent, folder)
        };
        let answer = call(maker, "schedule.save", &fields).await;
        assert_eq!(answer["ok"], true, "{name}: {answer}");
        made.push(answer["result"]["schedule"].clone());
    }
    made
}

fn team_named(tree: &Value, name: &str) -> String {
    tree["result"]["teams"]
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["name"] == name)
        .unwrap_or_else(|| panic!("no team {name}: {tree}"))["id"]
        .as_str()
        .expect("team id")
        .to_owned()
}

async fn delete_team(client: &mut Client, name: &str) {
    let tree = client.ask("hierarchy.tree", json!({})).await;
    let deleted = client
        .ask(
            "team.delete",
            json!({"team_id": team_named(&tree, name), "confirm": true}),
        )
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
}

/// Every schedule of `made` is off with `reason`, changed by the office,
/// with no run, and the person got one notification with `notice` for each.
async fn assert_all_switched_off(
    client: &mut Client,
    made: &[Value],
    reason: &str,
    notice: &str,
    notices_before: usize,
) {
    let listed = schedules_of_person(client).await;
    for schedule in made {
        let name = schedule["name"].as_str().expect("name");
        let stored = listed_named(&listed, name);
        assert_eq!(stored["on"], false, "{name}");
        assert_eq!(stored["off_reason"], reason, "{name}");
        assert_eq!(stored["last_changer"], json!({"kind": "office"}), "{name}");
        assert_eq!(stored["version"], 2, "{name}");
        let (runs, changes) = runs_and_changes(client, &stored["id"]).await;
        assert_eq!(runs, Vec::<Value>::new(), "{name} made no run");
        assert_eq!(changes[0]["kind"], "switched_off", "{name}");
    }
    let notices = schedule_notices(client).await;
    assert_eq!(notices.len() - notices_before, made.len());
    let told = notice_texts(&notices)
        .iter()
        .filter(|text| *text == notice)
        .count();
    assert_eq!(told, made.len(), "one notice with the reason for each");
}

/// The first result of the schedule's history, within the time a run takes.
async fn first_run_result(client: &mut Client, id: &Value) -> Value {
    timeout(RESULT_LIMIT, async {
        loop {
            let (runs, _) = runs_and_changes(client, id).await;
            if let Some(run) = runs.into_iter().find(|run| !run["result"].is_null()) {
                return run;
            }
            tokio::time::sleep(RESULT_POLL).await;
        }
    })
    .await
    .expect("a run result")
}

#[tokio::test]
async fn a_hold_on_the_maker_refuses_five_of_five_runs_with_the_hold_as_reason() {
    let (office, time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let folder = fixture.office.work_path().to_owned();
    let made =
        five_schedules_of(&fixture.lead, &fixture.member_id, &fixture.lead_id, &folder).await;
    let held = fixture
        .client
        .ask("hold.set", json!({"agent_id": fixture.lead_id}))
        .await;
    assert_eq!(held["ok"], true, "{held}");
    let notices_before = schedule_notices(&mut fixture.client).await.len();

    time.pass_one_due_time();

    for schedule in &made {
        let run = first_run_result(&mut fixture.client, &schedule["id"]).await;
        assert_eq!(run["result"], "refused", "{run}");
        assert!(
            run["reason"].as_str().expect("reason").contains("hold"),
            "{run}"
        );
    }
    let listed = schedules_of_person(&mut fixture.client).await;
    assert!(listed.iter().all(|schedule| schedule["on"] == true));
    assert_eq!(
        schedule_notices(&mut fixture.client).await.len(),
        notices_before,
        "the person set the hold, so no notice"
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn archiving_the_maker_switches_five_schedules_off_with_one_notice_each_and_no_run() {
    let (office, _time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let folder = fixture.office.work_path().to_owned();
    let made =
        five_schedules_of(&fixture.lead, &fixture.member_id, &fixture.lead_id, &folder).await;
    let notices_before = schedule_notices(&mut fixture.client).await.len();
    let stopped = fixture
        .client
        .ask(
            "agent.stop",
            json!({"agent_id": fixture.lead_id, "include_descendants": true}),
        )
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");

    let lead_id = fixture.lead_id.clone();
    let started = std::time::Instant::now();
    let archived = fixture.client.archive(&lead_id).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let listed = schedules_of_person(&mut fixture.client).await;

    assert!(
        started.elapsed() < LIVE_UPDATE_LIMIT,
        "{:?}",
        started.elapsed()
    );
    assert_eq!(listed.len(), SCHEDULES_PER_CASE);
    assert_all_switched_off(
        &mut fixture.client,
        &made,
        "agent_archived",
        MAKER_ARCHIVED_NOTICE,
        notices_before,
    )
    .await;
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_change_of_the_makers_role_switches_five_schedules_off_and_leaves_the_persons_alone() {
    let (office, _time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let folder = fixture.office.work_path().to_owned();
    let made =
        five_schedules_of(&fixture.lead, &fixture.member_id, &fixture.lead_id, &folder).await;
    let persons = made_by_person(&mut fixture.client, "the person's", &fixture.member_id).await;
    let notices_before = schedule_notices(&mut fixture.client).await.len();

    let started = std::time::Instant::now();
    delete_team(&mut fixture.client, "The Team").await;
    let listed = schedules_of_person(&mut fixture.client).await;

    assert!(
        started.elapsed() < LIVE_UPDATE_LIMIT,
        "{:?}",
        started.elapsed()
    );
    let untouched = listed_named(&listed, "the person's");
    assert_eq!(untouched["on"], true);
    assert_eq!(untouched["version"], persons["version"]);
    assert_all_switched_off(
        &mut fixture.client,
        &made,
        "maker_role",
        MAKER_ROLE_NOTICE,
        notices_before,
    )
    .await;
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_move_of_the_target_out_of_the_makers_subtree_switches_five_schedules_off() {
    let (office, _time) = timed_office().await;
    for name in ["boss", "below"] {
        office.clis.add(name, &env_cli(office.records_path(), name));
    }
    let mut client = office.client().await;
    let ceo_id = client.create_agent(&office, "Boss", "boss", None).await;
    hierarchy_application::PlaceAgentHandler::new(store_of(&office))
        .handle(
            hierarchy_application::commands::place_agent::PlaceAgentRequest {
                agent_id: ceo_id.parse().expect("agent id"),
                role: Role::Ceo,
                parent_agent_id: None,
                team_id: None,
            },
        )
        .expect("the CEO");
    let lead_id = client
        .create_agent(&office, "Below Lead", "below", None)
        .await;
    place_lead_with_team(&office, &lead_id, "Below Team");
    let member_id = client
        .create_agent(&office, "Below Member", "below", None)
        .await;
    place_member(&office, &member_id, &lead_id);
    client.start(&ceo_id).await;
    let boss = sender_of(office.records_path(), "boss").await;
    let folder = office.work_path().to_owned();
    let made = five_schedules_of(&boss, &member_id, &lead_id, &folder).await;
    let notices_before = schedule_notices(&mut client).await.len();

    let started = std::time::Instant::now();
    delete_team(&mut client, "Below Team").await;
    let listed = schedules_of_person(&mut client).await;

    assert!(
        started.elapsed() < LIVE_UPDATE_LIMIT,
        "{:?}",
        started.elapsed()
    );
    assert_eq!(listed.len(), SCHEDULES_PER_CASE);
    assert_all_switched_off(
        &mut client,
        &made,
        "out_of_subtree",
        OUT_OF_SUBTREE_NOTICE,
        notices_before,
    )
    .await;
    office.serving.stop().await;
}

fn unplace_the_team_behind_the_hooks(office: &Office) {
    let store = store_of(office);
    let snapshot = store.snapshot().expect("the tree");
    let team = snapshot.teams.first().expect("a team").id();
    store.delete_team_and_unplace(team).expect("the unplace");
}

#[tokio::test]
async fn a_run_recheck_switches_off_what_no_hook_saw_with_one_notice_and_no_run() {
    let (office, time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let folder = fixture.office.work_path().to_owned();
    let made =
        five_schedules_of(&fixture.lead, &fixture.member_id, &fixture.lead_id, &folder).await;
    let notices_before = schedule_notices(&mut fixture.client).await.len();
    unplace_the_team_behind_the_hooks(&fixture.office);

    time.pass_one_due_time();

    for schedule in &made {
        let run = first_run_result(&mut fixture.client, &schedule["id"]).await;
        assert_eq!(run["result"], "skipped", "{run}");
        assert_eq!(run["reason"], MAKER_ROLE_NOTICE, "{run}");
    }
    let listed = schedules_of_person(&mut fixture.client).await;
    for schedule in &made {
        let stored = listed_named(&listed, schedule["name"].as_str().expect("name"));
        assert_eq!(stored["on"], false);
        assert_eq!(stored["off_reason"], "maker_role");
        assert_eq!(stored["version"], 2);
    }
    let notices = schedule_notices(&mut fixture.client).await;
    assert_eq!(
        notices.len() - notices_before,
        made.len(),
        "one notice each"
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_new_temp_schedule_of_an_agent_whose_folder_was_removed_is_switched_off_with_one_notice_and_makes_no_temp()
 {
    let (office, time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let folder = tempfile::tempdir().expect("folder");
    let fields = temp_fields(
        "orphan",
        &fixture.lead_id,
        folder.path().to_str().expect("utf-8"),
    );
    let made = call(&fixture.lead, "schedule.save", &fields).await;
    assert_eq!(made["ok"], true, "{made}");
    let id = made["result"]["schedule"]["id"].clone();
    let notices_before = schedule_notices(&mut fixture.client).await.len();
    fs::remove_dir_all(folder.path()).expect("remove the folder");

    time.pass_one_due_time();

    let run = first_run_result(&mut fixture.client, &id).await;
    assert_eq!(run["result"], "skipped", "{run}");
    assert_eq!(run["reason"], FOLDER_MISSING_NOTICE, "{run}");
    let listed = schedules_of_person(&mut fixture.client).await;
    let stored = listed_named(&listed, "orphan");
    assert_eq!(stored["on"], false);
    assert_eq!(stored["off_reason"], "template_refused");
    assert_eq!(stored["last_changer"], json!({"kind": "office"}));
    let notices = schedule_notices(&mut fixture.client).await;
    assert_eq!(notices.len() - notices_before, 1, "one notice");
    let temps = fixture.client.ask("temp.list", json!({})).await;
    assert_eq!(temps["result"]["temps"], json!([]), "{temps}");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_temp_of_a_new_temp_schedule_of_a_lead_shows_the_lead_as_the_maker() {
    let (office, time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let folder = fixture.office.work_path().to_owned();
    let mut fields = temp_fields("sweep", &fixture.lead_id, &folder);
    fields["cli_command"] = json!("member");
    let made = call(&fixture.lead, "schedule.save", &fields).await;
    assert_eq!(made["ok"], true, "{made}");

    time.pass_one_due_time();

    let run = first_run_result(&mut fixture.client, &made["result"]["schedule"]["id"]).await;
    assert_eq!(run["temp"]["name"], "sweep 1", "{run}");
    let temps = fixture.client.ask("temp.list", json!({})).await;
    assert_eq!(
        temps["result"]["temps"][0]["creator_name"], "sweep (schedule, made by Lead)",
        "{temps}"
    );
    assert_eq!(
        temps["result"]["temps"][0]["agent"]["temp"]["creator_maker"],
        "Lead"
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_schedule_of_the_person_is_never_rechecked_by_a_maker() {
    let (office, time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let persons = made_by_person(&mut fixture.client, "the person's", &fixture.member_id).await;
    unplace_the_team_behind_the_hooks(&fixture.office);

    time.pass_one_due_time();

    let run = first_run_result(&mut fixture.client, &persons["id"]).await;
    assert_ne!(run["result"], "skipped", "{run}");
    let listed = schedules_of_person(&mut fixture.client).await;
    let stored = listed_named(&listed, "the person's");
    assert_eq!(stored["on"], true);
    assert_eq!(stored["off_reason"], Value::Null);
    assert_eq!(stored["version"], persons["version"]);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_team_made_around_a_placed_member_switches_off_the_schedule_that_reached_it() {
    let (office, _time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let made = made_by(&fixture.lead, "reaches", &fixture.member_id).await;
    let notices_before = schedule_notices(&mut fixture.client).await.len();

    let started = std::time::Instant::now();
    let created = fixture
        .client
        .ask(
            "team.create",
            json!({"name": "Member Team", "lead_agent_id": fixture.member_id}),
        )
        .await;
    assert_eq!(created["ok"], true, "{created}");
    let listed = schedules_of_person(&mut fixture.client).await;

    assert!(
        started.elapsed() < LIVE_UPDATE_LIMIT,
        "{:?}",
        started.elapsed()
    );
    assert_eq!(listed.len(), 1);
    assert_all_switched_off(
        &mut fixture.client,
        &[made],
        "out_of_subtree",
        OUT_OF_SUBTREE_NOTICE,
        notices_before,
    )
    .await;
    fixture.office.serving.stop().await;
}

/// The result of the schedule's first run once it is `wanted`.
async fn run_with_result(client: &mut Client, id: &Value, wanted: &str) -> Value {
    timeout(RESULT_LIMIT, async {
        loop {
            let (runs, _) = runs_and_changes(client, id).await;
            if let Some(run) = runs.into_iter().find(|run| run["result"] == wanted) {
                return run;
            }
            tokio::time::sleep(RESULT_POLL).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("a run with the result {wanted}"))
}

#[tokio::test]
async fn a_waiting_directive_of_a_schedule_whose_maker_lost_its_role_is_withdrawn_and_never_typed()
{
    let (office, _time) = timed_office().await;
    let records = office.records_path().to_owned();
    let flag = records.join("go");
    office.clis.add("lead", &env_cli(&records, "lead"));
    office.clis.add(
        "busy",
        &format!(
            "while [ ! -e {flag} ]; do n=$((n+1)); echo tick $n; sleep 0.1; done\necho ready\nstty raw echo\ncat >> {records}/typed",
            flag = flag.display(),
            records = records.display()
        ),
    );
    let mut client = office.client().await;
    let lead_id = client.create_agent(&office, "Lead", "lead", None).await;
    place_lead_with_team(&office, &lead_id, "The Team");
    let member_id = client.create_agent(&office, "Member", "busy", None).await;
    place_member(&office, &member_id, &lead_id);
    client.start(&lead_id).await;
    client.start(&member_id).await;
    client.wait_for_status(&member_id, "working").await;
    let lead = sender_of(&records, "lead").await;
    let made = made_by(&lead, "waits", &member_id).await;
    client
        .ask("schedule.run_now", json!({"schedule_id": made["id"]}))
        .await;
    run_with_result(&mut client, &made["id"], "waiting").await;
    let notices_before = schedule_notices(&mut client).await.len();

    delete_team(&mut client, "The Team").await;
    fs::write(&flag, "").expect("flag");

    let run = run_with_result(&mut client, &made["id"], "withdrawn").await;
    assert_eq!(run["reason"], MAKER_ROLE_NOTICE, "{run}");
    assert_eq!(
        fs::read_to_string(records.join("typed")).unwrap_or_default(),
        ""
    );
    let notices = schedule_notices(&mut client).await;
    assert_eq!(notices.len() - notices_before, 1, "{notices:?}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_schedule_that_lost_its_maker_keeps_that_reason_when_its_target_is_deleted_later() {
    let (office, _time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let made = made_by(&fixture.lead, "keeps", &fixture.member_id).await;
    delete_team(&mut fixture.client, "The Team").await;
    let stopped = fixture
        .client
        .ask("agent.stop", json!({"agent_id": fixture.member_id}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");

    let member_id = fixture.member_id.clone();
    let archived = fixture.client.archive(&member_id).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let deleted = fixture
        .client
        .ask("agent.delete", json!({"agent_id": fixture.member_id}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    let listed = schedules_of_person(&mut fixture.client).await;
    let stored = listed_named(&listed, made["name"].as_str().expect("name"));
    assert_eq!(stored["off_reason"], "maker_role");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn the_record_of_a_person_action_quotes_the_name_and_names_the_schedule() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();

    let made = made_by_person(&mut fixture.client, "say \"hi\"", &member_id).await;

    let actions = fixture
        .client
        .ask("agent.actions", json!({"agent_id": member_id}))
        .await;
    let schedule_id = made["id"].as_str().expect("schedule id");
    let wanted = format!("schedule \"say \\\"hi\\\"\" ({schedule_id}) created by the person");
    let details: Vec<&str> = actions["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter_map(|entry| entry["detail"].as_str())
        .collect();
    assert!(details.contains(&wanted.as_str()), "{details:?}");
    fixture.office.serving.stop().await;
}

/// Deletes the member that the schedules of the fixture target.
async fn delete_member(fixture: &mut Fixture) {
    let member_id = fixture.member_id.clone();
    let stopped = fixture
        .client
        .ask("agent.stop", json!({"agent_id": member_id}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    let archived = fixture.client.archive(&member_id).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let deleted = fixture
        .client
        .ask("agent.delete", json!({"agent_id": member_id}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
}

/// The schedule named `name` is off for the office reason `reason`. The
/// target is deleted, the person retargets it to a new member and leaves it
/// off, and the lead may still not switch it on.
async fn assert_reason_outlives_the_target(fixture: &mut Fixture, name: &str, reason: &str) {
    delete_member(fixture).await;
    let listed = schedules_of_person(&mut fixture.client).await;
    let stored = listed_named(&listed, name).clone();
    assert_eq!(stored["off_reason"], reason, "the delete keeps the reason");

    let new_member = fixture
        .client
        .create_agent(&fixture.office, "New Member", "member", None)
        .await;
    place_member(&fixture.office, &new_member, &fixture.lead_id);
    let mut form = person_form(&stored, false);
    form["target_agent_id"] = json!(new_member);
    let retargeted = fixture.client.ask("schedule.save", form).await;
    assert_eq!(retargeted["ok"], true, "{retargeted}");
    let retargeted = &retargeted["result"]["schedule"];
    assert_eq!(retargeted["off_reason"], reason);
    let refused = call(
        &fixture.lead,
        "schedule.switch",
        &json!({"schedule_id": retargeted["id"], "on": true,
                "expected_version": retargeted["version"]}),
    )
    .await;
    assert!(refusal_of(&refused).contains(SWITCH_REFUSAL), "{refused}");
}

#[tokio::test]
async fn a_person_switch_off_outlives_a_deleted_target_and_a_fixed_one_left_off() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    let made = made_by(&fixture.lead, "person off", &member_id).await;
    switched_by_person(&mut fixture.client, &made["id"], false).await;

    assert_reason_outlives_the_target(&mut fixture, "person off", "switched_off_by_person").await;
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_agent_switch_off_outlives_a_deleted_target_and_a_fixed_one_left_off() {
    let mut fixture = fixture().await;
    let member_id = fixture.member_id.clone();
    made_by(&fixture.lead, "kill switch", &member_id).await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "off")
        .await;
    fixture
        .client
        .set_setting("agents_manage_schedules", "on")
        .await;

    assert_reason_outlives_the_target(&mut fixture, "kill switch", "agent_switch_off").await;
    fixture.office.serving.stop().await;
}

const DELIVERY_GRACE: Duration = Duration::from_secs(2);

/// An office whose member shows no input line until the `go` file exists, so
/// a directive for it waits in the queue, and notes what reaches it in
/// `typed`.
struct BusyMember {
    office: Office,
    client: Client,
    lead: Sender,
    member_id: String,
    flag: std::path::PathBuf,
    typed: std::path::PathBuf,
}

async fn busy_member() -> BusyMember {
    let (office, _time) = timed_office().await;
    let records = office.records_path().to_owned();
    let flag = records.join("go");
    let typed = records.join("typed");
    office.clis.add("lead", &env_cli(&records, "lead"));
    office.clis.add(
        "busy",
        &format!(
            "while [ ! -e {flag} ]; do n=$((n+1)); echo tick $n; sleep 0.1; done\necho ready\nstty raw echo\ncat >> {typed}",
            flag = flag.display(),
            typed = typed.display()
        ),
    );
    let mut client = office.client().await;
    let lead_id = client.create_agent(&office, "Lead", "lead", None).await;
    place_lead_with_team(&office, &lead_id, "The Team");
    let member_id = client.create_agent(&office, "Member", "busy", None).await;
    place_member(&office, &member_id, &lead_id);
    client.start(&lead_id).await;
    client.start(&member_id).await;
    client.wait_for_status(&member_id, "working").await;
    let lead = sender_of(&records, "lead").await;
    BusyMember {
        office,
        client,
        lead,
        member_id,
        flag,
        typed,
    }
}

impl BusyMember {
    /// Runs the schedule now and waits until its directive waits.
    async fn run_until_waiting(&mut self, schedule: &Value) {
        self.client
            .ask("schedule.run_now", json!({"schedule_id": schedule["id"]}))
            .await;
        run_with_result(&mut self.client, &schedule["id"], "waiting").await;
    }

    /// Lets the member show its input line and gives the queue time to type.
    async fn let_the_queue_deliver(&mut self) {
        fs::write(&self.flag, "").expect("flag");
        self.client
            .wait_for_status(&self.member_id, "waiting_for_input")
            .await;
        tokio::time::sleep(DELIVERY_GRACE).await;
    }

    fn typed(&self) -> String {
        fs::read_to_string(&self.typed).unwrap_or_default()
    }
}

#[tokio::test]
async fn a_waiting_directive_of_a_schedule_the_person_deleted_is_still_judged_by_its_maker() {
    let mut busy = busy_member().await;
    let made = made_by(&busy.lead, "waits", &busy.member_id).await;
    busy.run_until_waiting(&made).await;
    busy.client
        .set_setting("agents_manage_schedules", "off")
        .await;
    let deleted = busy
        .client
        .ask("schedule.delete", json!({"schedule_id": made["id"]}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    busy.let_the_queue_deliver().await;

    assert_eq!(busy.typed(), "");
    busy.office.serving.stop().await;
}

#[tokio::test]
async fn a_waiting_directive_is_judged_by_the_target_of_its_run_not_a_later_retarget() {
    let mut busy = busy_member().await;
    busy.office
        .clis
        .add("loner", &env_cli(busy.office.records_path(), "loner"));
    let outside = busy
        .client
        .create_agent(&busy.office, "Outside", "loner", None)
        .await;
    let made = made_by(&busy.lead, "waits", &busy.member_id).await;
    busy.run_until_waiting(&made).await;
    let listed = schedules_of_person(&mut busy.client).await;
    let mut form = person_form(listed_named(&listed, "waits"), true);
    form["target_agent_id"] = json!(outside);
    let retargeted = busy.client.ask("schedule.save", form).await;
    assert_eq!(retargeted["ok"], true, "{retargeted}");

    busy.let_the_queue_deliver().await;

    let run = run_with_result(&mut busy.client, &made["id"], "submitted").await;
    assert_eq!(run["reason"], Value::Null, "{run}");
    assert_ne!(busy.typed(), "");
    busy.office.serving.stop().await;
}

#[tokio::test]
async fn a_waiting_directive_of_a_manual_run_of_an_off_schedule_is_not_withdrawn_by_the_maker() {
    let mut busy = busy_member().await;
    let made = made_by(&busy.lead, "off but run", &busy.member_id).await;
    switched_by_person(&mut busy.client, &made["id"], false).await;
    busy.run_until_waiting(&made).await;
    delete_team(&mut busy.client, "The Team").await;

    busy.let_the_queue_deliver().await;

    run_with_result(&mut busy.client, &made["id"], "submitted").await;
    assert_ne!(busy.typed(), "");
    busy.office.serving.stop().await;
}

/// A CLI that records its environment like `env_cli`, then records every byte
/// typed into its terminal to `<records>/<name>.typed`.
fn typed_recording_cli(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\nstty raw echo\ncat >> {folder}/{name}.typed\n"
    )
}

#[tokio::test]
async fn the_four_agent_schedule_requests_type_nothing_into_any_terminal() {
    let office = Office::open().await;
    let records = office.records_path().to_owned();
    for name in ["lead", "member"] {
        office.clis.add(name, &typed_recording_cli(&records, name));
    }
    let mut client = office.client().await;
    let lead_id = client.create_agent(&office, "Lead", "lead", None).await;
    place_lead_with_team(&office, &lead_id, "The Team");
    let member_id = client.create_agent(&office, "Member", "member", None).await;
    place_member(&office, &member_id, &lead_id);
    client.start(&lead_id).await;
    client.start(&member_id).await;
    let lead = sender_of(&records, "lead").await;

    let listed = listed_by(&lead).await;
    let made = made_by(&lead, "quiet", &member_id).await;
    let switched = call(
        &lead,
        "schedule.switch",
        &json!({"schedule_id": made["id"], "on": false, "expected_version": made["version"]}),
    )
    .await;
    assert_eq!(switched["ok"], true, "{switched}");
    let deleted = call(
        &lead,
        "schedule.delete",
        &json!({"schedule_id": made["id"],
                "expected_version": switched["result"]["schedule"]["version"]}),
    )
    .await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    assert!(listed.is_empty(), "{listed:?}");
    for name in ["lead", "member"] {
        let typed = fs::read_to_string(records.join(format!("{name}.typed"))).unwrap_or_default();
        assert_eq!(typed, "", "{name} terminal got input");
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_move_of_the_target_to_another_team_switches_off_the_schedule_its_old_lead_made() {
    let (office, _time) = timed_office().await;
    let mut fixture = Box::pin(fixture_on(office)).await;
    let made = made_by(&fixture.lead, "follows", &fixture.member_id).await;
    let notices_before = schedule_notices(&mut fixture.client).await.len();
    let tree = fixture.client.ask("hierarchy.tree", json!({})).await;

    let moved = fixture
        .client
        .ask(
            "agent.move",
            json!({"agent_id": fixture.member_id, "team_id": team_named(&tree, "Another Team"),
                   "expected_team_id": team_named(&tree, "The Team"), "expected_role": "member"}),
        )
        .await;
    assert_eq!(moved["ok"], true, "{moved}");

    assert_all_switched_off(
        &mut fixture.client,
        &[made],
        "out_of_subtree",
        OUT_OF_SUBTREE_NOTICE,
        notices_before,
    )
    .await;
    fixture.office.serving.stop().await;
}
