// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Board access for agents (0030) through a real server, real agent sessions,
//! and the real helper: a CEO or team lead reads and changes the board; a
//! member, an agent with no role, a hold, and the limit refuse with the reason
//! and a record; a stale version is refused; a delete is recorded.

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
const DEFAULT_CHANGE_LIMIT: usize = 20;
const STALE_TRIALS: usize = 20;
const CURRENT_TRIALS: usize = 5;
const MEMBER_REQUESTS: usize = 5;
const NO_ROLE_REQUESTS: usize = 2;
const ROLE_REFUSAL: &str = "the board is for CEO and team lead agents";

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

fn place_lead_with_team(office: &Office, lead: &str) {
    hierarchy_application::CreateTeamHandler::new(
        store_of(office),
        std::sync::Arc::new(office_harnessd::bridges::SystemClock),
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
}

/// A team lead `Lead`, its member `Member`, and an agent `Loner` with no
/// role, all started.
async fn fixture() -> Fixture {
    let office = Office::open().await;
    for name in ["lead", "member", "loner"] {
        office.clis.add(name, &env_cli(office.records_path(), name));
    }
    let mut client = office.client().await;
    let lead_id = client.create_agent(&office, "Lead", "lead", None).await;
    place_lead_with_team(&office, &lead_id);
    let member_id = client.create_agent(&office, "Member", "member", None).await;
    place_member(&office, &member_id, &lead_id);
    let loner_id = client.create_agent(&office, "Loner", "loner", None).await;
    for id in [&lead_id, &member_id, &loner_id] {
        client.start(id).await;
    }
    let records = office.records_path().to_owned();
    let (lead, member, loner) = (
        sender_of(&records, "lead").await,
        sender_of(&records, "member").await,
        sender_of(&records, "loner").await,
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
    }
}

fn create_fields(title: &str, key: &str) -> Value {
    json!({"title": title, "note": "a note", "status": "todo", "request_key": key})
}

async fn created_by(sender: &Sender, title: &str, key: &str) -> Value {
    let answer = call(sender, "board.create", &create_fields(title, key)).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["card"].clone()
}

async fn board_len(client: &mut Client) -> usize {
    let answer = client.ask("board.list", json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["cards"].as_array().expect("cards").len()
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

#[tokio::test]
async fn a_team_lead_reads_makes_edits_moves_and_deletes_a_card_and_the_window_sees_each() {
    let mut fixture = fixture().await;
    let mut watcher = fixture.office.client().await;
    let items_before = needs_you_count(&mut fixture.client).await;

    let listed = call(&fixture.lead, "board.list", &json!({})).await;
    assert_eq!(listed["ok"], true, "{listed}");
    let card = created_by(&fixture.lead, "Fix the login test", "key-a").await;
    let made = timeout(LIVE_UPDATE_LIMIT, watcher.next_event("board.card_changed"))
        .await
        .expect("the window sees the new card within 2 seconds");
    let note = call(&fixture.lead, "board.get", &json!({"card_id": card["id"]})).await;
    let edited = call(
        &fixture.lead,
        "board.update",
        &json!({"card_id": card["id"], "expected_version": card["version"],
                "title": "Fix the login test again", "assignee_id": fixture.member_id}),
    )
    .await;
    let moved = call(
        &fixture.lead,
        "board.move",
        &json!({"card_id": card["id"], "status": "doing",
                "expected_version": edited["result"]["card"]["version"]}),
    )
    .await;
    let seen = timeout(LIVE_UPDATE_LIMIT, async {
        loop {
            let event = watcher.next_event("board.card_changed").await;
            if event["card"]["status"] == "doing" {
                return event;
            }
        }
    })
    .await
    .expect("the window sees the move within 2 seconds");
    let deleted = call(
        &fixture.lead,
        "board.delete",
        &json!({"card_id": card["id"],
                "expected_version": moved["result"]["card"]["version"]}),
    )
    .await;

    for answer in [&note, &edited, &moved, &deleted] {
        assert_eq!(answer["ok"], true, "{answer}");
    }
    assert_eq!(note["result"]["card"]["note"], "a note");
    assert_eq!(
        made["card"]["changer"],
        json!({"kind": "agent", "name": "Lead"})
    );
    assert_eq!(seen["card"]["assignee_id"], json!(fixture.member_id));
    assert_eq!(
        seen["card"]["changer"],
        json!({"kind": "agent", "name": "Lead"})
    );
    assert_eq!(board_len(&mut fixture.client).await, 0);
    assert_eq!(needs_you_count(&mut fixture.client).await, items_before);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn members_and_agents_with_no_role_are_refused_with_the_reason_and_the_refusals_are_recorded()
{
    let mut fixture = fixture().await;
    let card = created_by(&fixture.lead, "Keep me", "key-a").await;
    let requests = [
        ("board.list", json!({})),
        ("board.get", json!({"card_id": card["id"]})),
        ("board.create", create_fields("Sneaky", "key-b")),
        (
            "board.update",
            json!({"card_id": card["id"], "expected_version": 1, "title": "Hidden"}),
        ),
        (
            "board.delete",
            json!({"card_id": card["id"], "expected_version": 1}),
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

    let member_id = fixture.member_id.clone();
    let loner_id = fixture.loner_id.clone();
    assert_eq!(
        refusals_of(&mut fixture.client, &member_id).await.len(),
        MEMBER_REQUESTS
    );
    assert_eq!(
        refusals_of(&mut fixture.client, &loner_id).await.len(),
        NO_ROLE_REQUESTS
    );
    assert_eq!(board_len(&mut fixture.client).await, 1);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_hold_and_the_limit_refuse_a_board_agent_and_the_limit_counts_kept_changes_only() {
    let mut fixture = fixture().await;
    let card = created_by(&fixture.lead, "Task", "key-0").await;
    // Refused or empty changes free their slot: none of these use the limit.
    let own_column = call(
        &fixture.lead,
        "board.move",
        &json!({"card_id": card["id"], "status": "todo", "expected_version": 1}),
    )
    .await;
    let same_fields = call(
        &fixture.lead,
        "board.update",
        &json!({"card_id": card["id"], "expected_version": 1, "title": "Task"}),
    )
    .await;
    let repeated = call(
        &fixture.lead,
        "board.create",
        &create_fields("Task", "key-0"),
    )
    .await;
    let invalid = call(
        &fixture.lead,
        "board.update",
        &json!({"card_id": card["id"], "expected_version": 1, "title": "  "}),
    )
    .await;
    assert_eq!(own_column["result"]["changed"], false, "{own_column}");
    assert_eq!(same_fields["result"]["changed"], false, "{same_fields}");
    assert_eq!(repeated["result"]["repeated"], true, "{repeated}");
    assert_eq!(error_text(&invalid).0, "invalid", "{invalid}");
    for read in 0..DEFAULT_CHANGE_LIMIT + 5 {
        let listed = call(&fixture.lead, "board.list", &json!({})).await;
        assert_eq!(listed["ok"], true, "read {read}: {listed}");
    }

    // 19 more kept changes make 20 in all, so the 21st is the one refused.
    for number in 1..DEFAULT_CHANGE_LIMIT {
        created_by(
            &fixture.lead,
            &format!("Task {number}"),
            &format!("key-{number}"),
        )
        .await;
    }
    let over = call(
        &fixture.lead,
        "board.create",
        &create_fields("One too many", "key-over"),
    )
    .await;

    let reason = refusal_of(&over);
    assert!(reason.contains("board changes by one agent"), "{over}");
    assert!(reason.contains("allows 20 per 60 seconds"), "{over}");
    assert_eq!(board_len(&mut fixture.client).await, DEFAULT_CHANGE_LIMIT);
    let lead_id = fixture.lead_id.clone();
    // The blank title that the lead sent earlier is recorded as a refusal too.
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 2);

    // A changed limit applies to the next change.
    fixture
        .client
        .set_setting("limit_board_changes_per_agent", "30")
        .await;
    let after = call(
        &fixture.lead,
        "board.create",
        &create_fields("Fits now", "key-after"),
    )
    .await;
    assert_eq!(after["ok"], true, "{after}");

    // The 21st change was the first limit refusal; the third one inside a
    // minute puts the agent on hold, so two more limit refusals follow.
    fixture
        .client
        .set_setting("limit_board_changes_per_agent", "1")
        .await;
    for number in 0..2 {
        let refused = call(
            &fixture.lead,
            "board.create",
            &create_fields("No", &format!("key-no-{number}")),
        )
        .await;
        assert!(
            refusal_of(&refused).contains("allows 1 per 60 seconds"),
            "{refused}"
        );
    }
    let held = call(&fixture.lead, "board.list", &json!({})).await;
    assert!(refusal_of(&held).contains("on hold"), "{held}");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_hold_on_the_agent_and_a_hold_on_the_office_refuse_the_board() {
    let mut fixture = fixture().await;
    let lead_id = fixture.lead_id.clone();
    let held = fixture
        .client
        .ask("hold.set", json!({"agent_id": lead_id}))
        .await;
    assert_eq!(held["ok"], true, "{held}");
    let by_agent = call(&fixture.lead, "board.create", &create_fields("A", "key-a")).await;
    let read = call(&fixture.lead, "board.list", &json!({})).await;
    fixture
        .client
        .ask("hold.release", json!({"agent_id": lead_id}))
        .await;
    let office_held = fixture.client.ask("hold.set", json!({})).await;
    assert_eq!(office_held["ok"], true, "{office_held}");
    let by_office = call(&fixture.lead, "board.create", &create_fields("B", "key-b")).await;

    assert!(refusal_of(&by_agent).contains("on hold"), "{by_agent}");
    assert!(refusal_of(&read).contains("on hold"), "{read}");
    assert!(
        refusal_of(&by_office).contains("office is on hold"),
        "{by_office}"
    );
    assert_eq!(board_len(&mut fixture.client).await, 0);
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 3);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_change_with_an_old_version_is_refused_twenty_of_twenty_and_a_current_one_is_kept() {
    let mut fixture = fixture().await;
    let card = created_by(&fixture.lead, "Task", "key-a").await;
    fixture
        .client
        .set_setting("limit_board_changes_per_agent", "1000")
        .await;
    let bumped = call(
        &fixture.lead,
        "board.update",
        &json!({"card_id": card["id"], "expected_version": 1, "note": "newer"}),
    )
    .await;
    assert_eq!(bumped["ok"], true, "{bumped}");

    for trial in 0..STALE_TRIALS {
        let stale = call(
            &fixture.lead,
            "board.update",
            &json!({"card_id": card["id"], "expected_version": 1, "title": format!("late {trial}")}),
        )
        .await;
        let (code, message) = error_text(&stale);
        assert_eq!(
            (code, message),
            ("conflict", "the card changed after you read it")
        );
        assert_eq!(stale["error"]["fields"]["current"]["version"], 2);
    }
    // A version that the card never had does not pass the check either.
    let ahead_fields = [
        ("board.update", json!({"title": "ahead"})),
        ("board.move", json!({"status": "done"})),
        ("board.delete", json!({})),
    ];
    for (kind, extra) in ahead_fields {
        let mut fields = json!({"card_id": card["id"], "expected_version": 1_000_000});
        fields
            .as_object_mut()
            .expect("fields")
            .extend(extra.as_object().expect("extra").clone());
        let ahead = call(&fixture.lead, kind, &fields).await;
        assert_eq!(error_text(&ahead).0, "conflict", "{kind}: {ahead}");
    }
    let mut version = bumped["result"]["card"]["version"].clone();
    for trial in 0..CURRENT_TRIALS {
        let kept = call(
            &fixture.lead,
            "board.update",
            &json!({"card_id": card["id"], "expected_version": version, "title": format!("kept {trial}")}),
        )
        .await;
        assert_eq!(kept["ok"], true, "{kept}");
        version = kept["result"]["card"]["version"].clone();
    }
    let deleted = call(
        &fixture.lead,
        "board.delete",
        &json!({"card_id": card["id"], "expected_version": version}),
    )
    .await;
    let after = call(
        &fixture.lead,
        "board.update",
        &json!({"card_id": card["id"], "expected_version": version, "title": "ghost"}),
    )
    .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(error_text(&after), ("not_found", "the card was deleted"));
    assert_eq!(board_len(&mut fixture.client).await, 0);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn the_changer_is_the_name_at_the_change_and_an_old_card_shows_the_person_and_a_clear_the_office()
 {
    let mut fixture = fixture().await;
    let by_person = fixture
        .client
        .ask("board.create", create_fields("From the person", "key-p"))
        .await;
    assert_eq!(by_person["ok"], true, "{by_person}");
    let mut by_lead = Vec::new();
    for number in 0..5 {
        by_lead.push(
            created_by(
                &fixture.lead,
                &format!("Lead {number}"),
                &format!("key-l{number}"),
            )
            .await,
        );
    }
    let linked = call(
        &fixture.lead,
        "board.update",
        &json!({"card_id": by_lead[0]["id"], "expected_version": 1, "assignee_id": fixture.member_id}),
    )
    .await;
    assert_eq!(linked["ok"], true, "{linked}");

    let member_id = fixture.member_id.clone();
    let archived = fixture.client.archive(&member_id).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let deleted = fixture
        .client
        .ask("agent.delete", json!({"agent_id": member_id}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    let lead_id = fixture.lead_id.clone();
    let archived_lead = fixture.client.archive(&lead_id).await;
    assert_eq!(archived_lead["ok"], true, "{archived_lead}");
    let deleted_lead = fixture
        .client
        .ask("agent.delete", json!({"agent_id": lead_id}))
        .await;
    assert_eq!(deleted_lead["ok"], true, "{deleted_lead}");

    let listed = fixture.client.ask("board.list", json!({})).await;
    let cards = listed["result"]["cards"].as_array().expect("cards").clone();
    let find = |id: &Value| {
        cards
            .iter()
            .find(|card| card["id"] == *id)
            .expect("card")
            .clone()
    };
    assert_eq!(
        find(&by_person["result"]["card"]["id"])["changer"],
        json!({"kind": "person"})
    );
    assert_eq!(
        find(&by_lead[0]["id"])["changer"],
        json!({"kind": "office"})
    );
    for card in &by_lead[1..] {
        assert_eq!(
            find(&card["id"])["changer"],
            json!({"kind": "agent", "name": "Lead"})
        );
    }
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_delete_by_an_agent_is_in_its_record_with_the_title_and_each_window_gets_the_event() {
    let mut fixture = fixture().await;
    let mut watcher = fixture.office.client().await;
    let titles = ["one", "two", "three", "four", "five"];
    for (number, title) in titles.iter().enumerate() {
        let card = created_by(&fixture.lead, title, &format!("key-{number}")).await;
        let deleted = call(
            &fixture.lead,
            "board.delete",
            &json!({"card_id": card["id"], "expected_version": card["version"]}),
        )
        .await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        let event = timeout(LIVE_UPDATE_LIMIT, watcher.next_event("board.card_deleted"))
            .await
            .expect("the window gets the delete within 2 seconds");
        assert_eq!(event["title"], *title);
        assert_eq!(event["changer"], json!({"kind": "agent", "name": "Lead"}));
    }

    let lead_id = fixture.lead_id.clone();
    let actions = fixture
        .client
        .ask("agent.actions", json!({"agent_id": lead_id}))
        .await;
    let recorded: Vec<(String, String)> = actions["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == "board_card_delete")
        .map(|entry| {
            (
                entry["detail"].as_str().expect("title").to_owned(),
                entry["actor"].as_str().expect("actor").to_owned(),
            )
        })
        .collect();
    let expected: Vec<(String, String)> = titles
        .iter()
        .map(|title| ((*title).to_owned(), format!("agent:{lead_id}")))
        .collect();
    assert_eq!(recorded, expected);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_agent_still_cannot_use_other_requests_a_smuggled_actor_or_an_unknown_board_request() {
    let mut fixture = fixture().await;
    let lead_id = fixture.lead_id.clone();
    let schedule = call(
        &fixture.lead,
        "schedule.run_now",
        &json!({"schedule_id": lead_id}),
    )
    .await;
    let actions = call(
        &fixture.lead,
        "agent.actions",
        &json!({"agent_id": lead_id}),
    )
    .await;
    let unknown = call(&fixture.lead, "board.archive", &json!({})).await;
    let smuggled = call(
        &fixture.lead,
        "board.create",
        &json!({"title": "x", "note": "", "status": "todo", "request_key": "k", "actor": "user"}),
    )
    .await;

    for answer in [&schedule, &actions, &unknown, &smuggled] {
        assert_eq!(error_text(answer).0, "refused", "{answer}");
    }
    assert!(refusal_of(&smuggled).contains("actor"), "{smuggled}");
    assert_eq!(refusals_of(&mut fixture.client, &lead_id).await.len(), 4);
    assert_eq!(board_len(&mut fixture.client).await, 0);
    fixture.office.serving.stop().await;
}
