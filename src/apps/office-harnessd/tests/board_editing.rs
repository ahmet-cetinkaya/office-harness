// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Card editing and the clear of gone links (0029) through a real server over
//! real sockets: the edit and its rules, the version rule, the delete, and the
//! links that an agent or a project delete takes away.

mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use office_harnessd::bootstrap::LoginSetup;
use serde_json::{Value, json};
use support::office_client::{Client, Office, error_text};
use support::running_office::serve_again;
use tokio::time::timeout;

const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const STALE_TRIALS: usize = 10;
const RESTARTS: usize = 5;
const CLEARED_CARDS: usize = 3;
const GHOST: &str = "00000000-0000-0000-0000-00000000dead";

async fn project(client: &mut Client, office: &Office, name: &str) -> String {
    let answer = client
        .ask(
            "project.create",
            json!({"name": name, "folder": office.work_path()}),
        )
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["id"].as_str().expect("id").to_owned()
}

async fn create(client: &mut Client, title: &str, key: &str, links: Value) -> Value {
    let mut fields =
        json!({"title": title, "note": "a note", "status": "todo", "request_key": key});
    for (name, value) in links.as_object().expect("links") {
        fields[name] = value.clone();
    }
    let answer = client.ask("board.create", fields).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["card"].clone()
}

async fn edit(client: &mut Client, card: &Value, version: &Value, changes: Value) -> Value {
    let mut fields = json!({"card_id": card["id"], "expected_version": version});
    for (name, value) in changes.as_object().expect("changes") {
        fields[name] = value.clone();
    }
    client.ask("board.update", fields).await
}

async fn list(client: &mut Client) -> Vec<Value> {
    let answer = client.ask("board.list", json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["cards"].as_array().expect("cards").clone()
}

fn card_in<'a>(cards: &'a [Value], id: &Value) -> &'a Value {
    cards.iter().find(|card| card["id"] == *id).expect("card")
}

async fn changed_card(watcher: &mut Client) -> Value {
    let event = timeout(LIVE_UPDATE_LIMIT, watcher.next_event("board.card_changed"))
        .await
        .expect("the event arrives within 2 seconds");
    event["card"].clone()
}

fn place(office: &Office, agent_id: &str, role: Role, parent_agent_id: Option<&str>) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ));
    PlaceAgentHandler::new(store)
        .handle(PlaceAgentRequest {
            agent_id: agent_id.parse().expect("agent id"),
            role,
            parent_agent_id: parent_agent_id.map(|id| id.parse().expect("agent id")),
            team_id: None,
        })
        .expect("placement");
}

#[tokio::test]
async fn an_edit_reaches_another_connection_within_two_seconds_with_links_and_changer() {
    let office = Office::open().await;
    let mut editor = office.client().await;
    let mut watcher = office.client().await;
    let project_id = project(&mut editor, &office, "Docs").await;
    let agent_id = editor.create_agent(&office, "Ana", "claude", None).await;
    let card = create(&mut editor, "Write", "key-a", json!({})).await;
    drop(changed_card(&mut watcher).await);

    let answer = edit(
        &mut editor,
        &card,
        &card["version"],
        json!({
            "title": "Rewrite", "note": "new note", "status": "blocked",
            "project_id": project_id, "assignee_id": agent_id,
        }),
    )
    .await;
    let seen = changed_card(&mut watcher).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["changed"], true);
    assert_eq!(seen["title"], "Rewrite");
    assert_eq!(seen["status"], "blocked");
    assert_eq!(seen["project_id"], json!(project_id));
    assert_eq!(seen["assignee_id"], json!(agent_id));
    assert_eq!(seen["changer"], json!({"kind": "person"}));
    assert_eq!(
        (seen["version"].clone(), seen["revision"].clone()),
        (json!(2), json!(2))
    );
    assert!(seen["seq"].as_i64() > card["seq"].as_i64(), "{seen}");
    let got = editor
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;
    assert_eq!(got["result"]["card"]["note"], "new note");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_stale_edit_is_refused_ten_of_ten_and_an_edit_of_a_deleted_card_is_refused_as_deleted() {
    let office = Office::open().await;
    let mut first = office.client().await;
    let mut second = office.client().await;
    for trial in 0..STALE_TRIALS {
        let card = create(
            &mut first,
            &format!("task {trial}"),
            &format!("key-{trial}"),
            json!({}),
        )
        .await;
        let kept = edit(
            &mut first,
            &card,
            &card["version"],
            json!({"title": "kept"}),
        )
        .await;
        assert_eq!(kept["ok"], true, "{kept}");

        let stale = edit(
            &mut second,
            &card,
            &card["version"],
            json!({"title": "late"}),
        )
        .await;

        assert_eq!(
            error_text(&stale),
            ("conflict", "the card changed in another window")
        );
        assert_eq!(stale["error"]["fields"]["current"]["title"], "kept");
        assert_eq!(stale["error"]["fields"]["current"]["version"], 2);
        assert_eq!(
            stale["error"]["fields"]["current"]["changer"],
            json!({"kind": "person"})
        );
        let cards = list(&mut first).await;
        assert_eq!(card_in(&cards, &card["id"])["title"], "kept");
    }
    let card = create(&mut first, "doomed", "key-doomed", json!({})).await;
    let removed = first
        .ask(
            "board.delete",
            json!({"card_id": card["id"], "expected_version": card["version"]}),
        )
        .await;
    assert_eq!(removed["ok"], true, "{removed}");

    let late = edit(
        &mut second,
        &card,
        &card["version"],
        json!({"title": "late"}),
    )
    .await;

    assert_eq!(
        error_text(&late),
        ("not_found", "the card was deleted in another window")
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_title_a_note_a_project_and_an_assignee_that_break_a_rule_are_each_refused() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = create(&mut client, "Write", "key-a", json!({})).await;
    let live_agent = client.create_agent(&office, "Ana", "claude", None).await;
    let long_note = "n".repeat(8193);
    let cases = [
        ("title", json!({"title": "   "}), "blank"),
        ("note", json!({"note": long_note}), "too_long"),
        ("title", json!({"title": "bell\u{7}"}), "control_character"),
        ("project_id", json!({"project_id": GHOST}), "exists"),
        ("assignee_id", json!({"assignee_id": GHOST}), "exists"),
        // A live agent in a form other than the standard text is refused too.
        (
            "assignee_id",
            json!({"assignee_id": live_agent.to_uppercase()}),
            "exists",
        ),
    ];

    for (field, changes, rule) in cases {
        let refused = edit(&mut client, &card, &card["version"], changes).await;

        assert_eq!(error_text(&refused).0, "invalid", "{refused}");
        assert_eq!(refused["error"]["fields"][0]["field"], field, "{refused}");
        assert_eq!(refused["error"]["fields"][0]["rule"], rule, "{refused}");
    }
    let cards = list(&mut client).await;
    assert_eq!(card_in(&cards, &card["id"])["version"], 1);
    assert_eq!(card_in(&cards, &card["id"])["title"], "Write");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_delete_removes_the_card_tells_every_window_and_a_second_delete_is_refused() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let card = create(&mut client, "Doomed", "key-a", json!({})).await;
    drop(changed_card(&mut watcher).await);
    let stale = json!(0);

    let refused = client
        .ask(
            "board.delete",
            json!({"card_id": card["id"], "expected_version": stale}),
        )
        .await;
    assert_eq!(error_text(&refused).0, "conflict", "{refused}");
    let removed = client
        .ask(
            "board.delete",
            json!({"card_id": card["id"], "expected_version": card["version"]}),
        )
        .await;
    let event = timeout(LIVE_UPDATE_LIMIT, watcher.next_event("board.card_deleted"))
        .await
        .expect("the event arrives within 2 seconds");

    assert_eq!(removed["ok"], true, "{removed}");
    assert_eq!(event["card_id"], card["id"]);
    assert_eq!(event["title"], "Doomed");
    assert_eq!(event["changer"], json!({"kind": "person"}));
    assert_eq!(list(&mut client).await.len(), 0);
    let again = client
        .ask(
            "board.delete",
            json!({"card_id": card["id"], "expected_version": card["version"]}),
        )
        .await;
    assert_eq!(error_text(&again).0, "not_found", "{again}");
    office.serving.stop().await;
}

async fn assert_cleared(watcher: &mut Client, before: &[Value], expected: &[(&str, Value)]) {
    for _ in 0..before.len() {
        let seen = changed_card(watcher).await;
        let original = card_in(before, &seen["id"]);
        assert_eq!(seen["changer"], json!({"kind": "office"}), "{seen}");
        assert_eq!(seen["version"], original["version"], "{seen}");
        assert_eq!(seen["seq"], original["seq"], "{seen}");
        assert_eq!(seen["status"], original["status"], "{seen}");
        assert_eq!(seen["title"], original["title"], "{seen}");
        assert_eq!(
            seen["revision"].as_i64(),
            original["revision"].as_i64().map(|n| n + 1)
        );
        for (field, value) in expected {
            assert_eq!(seen[field], *value, "{seen}");
        }
    }
}

async fn cards_of_agent(
    client: &mut Client,
    agent_id: &str,
    project_id: &str,
    tag: &str,
) -> Vec<Value> {
    let mut cards = Vec::new();
    for number in 0..CLEARED_CARDS {
        let links = json!({"assignee_id": agent_id, "project_id": project_id});
        cards.push(
            create(
                client,
                &format!("{tag} {number}"),
                &format!("{tag}-{number}"),
                links,
            )
            .await,
        );
    }
    cards
}

#[tokio::test]
async fn deleting_an_agent_clears_its_cards_and_keeps_every_other_field() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let project_id = project(&mut client, &office, "Docs").await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;
    let other = client.create_agent(&office, "Bo", "claude", None).await;
    let before = cards_of_agent(&mut client, &agent_id, &project_id, "ana").await;
    let kept = create(&mut client, "bo", "bo", json!({"assignee_id": other})).await;
    for _ in 0..=CLEARED_CARDS {
        drop(changed_card(&mut watcher).await);
    }

    let archived = client.archive(&agent_id).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let deleted = client
        .ask("agent.delete", json!({"agent_id": agent_id}))
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_cleared(
        &mut watcher,
        &before,
        &[
            ("assignee_id", Value::Null),
            ("project_id", json!(project_id)),
        ],
    )
    .await;
    let cards = list(&mut client).await;
    assert_eq!(card_in(&cards, &kept["id"])["assignee_id"], json!(other));
    assert_eq!(card_in(&cards, &kept["id"])["revision"], 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_subtree_delete_clears_the_cards_of_every_agent_it_removes() {
    let office = Office::open().await;
    office.clis.add("fake-cli", "echo up; sleep 30");
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let ceo = client.create_agent(&office, "Ceo", "fake-cli", None).await;
    let lead = client.create_agent(&office, "Lead", "fake-cli", None).await;
    place(&office, &ceo, Role::Ceo, None);
    place(&office, &lead, Role::Lead, Some(&ceo));
    let project_id = project(&mut client, &office, "Docs").await;
    let mut before = cards_of_agent(&mut client, &ceo, &project_id, "ceo").await;
    before.extend(cards_of_agent(&mut client, &lead, &project_id, "lead").await);
    for _ in &before {
        drop(changed_card(&mut watcher).await);
    }

    let archived = client.archive(&ceo).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let deleted = client
        .ask(
            "agent.delete",
            json!({"agent_id": ceo, "include_descendants": true, "descendant_count": 1}),
        )
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_cleared(&mut watcher, &before, &[("assignee_id", Value::Null)]).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn deleting_a_project_clears_its_cards_and_keeps_every_other_field() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let project_id = project(&mut client, &office, "Docs").await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;
    let before = cards_of_agent(&mut client, &agent_id, &project_id, "docs").await;
    for _ in &before {
        drop(changed_card(&mut watcher).await);
    }

    let deleted = client
        .ask("project.delete", json!({"project_id": project_id}))
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_cleared(
        &mut watcher,
        &before,
        &[
            ("project_id", Value::Null),
            ("assignee_id", json!(agent_id)),
        ],
    )
    .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_link_that_a_crash_left_behind_is_cleared_at_start_and_the_fields_survive_restarts() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let project_id = project(&mut client, &office, "Docs").await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;
    let linked = create(
        &mut client,
        "Linked",
        "key-linked",
        json!({"project_id": project_id, "assignee_id": agent_id}),
    )
    .await;
    let ghost = create(&mut client, "Ghost", "key-ghost", json!({})).await;
    let Office { serving, .. } = office;
    let stopped = serving.stop().await;
    let connection = rusqlite::Connection::open(stopped.config.database_path()).expect("database");
    connection
        .execute(
            "UPDATE board_cards SET assignee_id = ?1 WHERE id = ?2",
            rusqlite::params![GHOST, ghost["id"].as_str().expect("id")],
        )
        .expect("stale link");
    drop(connection);

    let mut serving = serve_again(stopped, LoginSetup::detect()).await;
    for restart in 0..RESTARTS {
        let port = serving.office.port;
        let mut client = Client::new(
            support::wire_client::WireClient::authenticate_ok(port, &serving.office.token()).await,
        );
        let cards = list(&mut client).await;

        let cleared = card_in(&cards, &ghost["id"]);
        assert_eq!(cleared["assignee_id"], Value::Null, "restart {restart}");
        assert_eq!(cleared["changer"], json!({"kind": "office"}));
        assert_eq!(cleared["version"], 1);
        assert_eq!(cleared["revision"], 2);
        let kept = card_in(&cards, &linked["id"]);
        assert_eq!(kept["assignee_id"], json!(agent_id), "restart {restart}");
        assert_eq!(kept["project_id"], json!(project_id), "restart {restart}");
        let stopped = serving.stop().await;
        serving = serve_again(stopped, LoginSetup::detect()).await;
    }
    serving.stop().await;
}
