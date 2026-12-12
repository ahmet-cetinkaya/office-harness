// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The hierarchy tree at protocol level: the creation time of a team that a
//! template made, and how it survives a restart of the server.

mod support;

use std::time::{SystemTime, UNIX_EPOCH};

use office_harnessd::bootstrap::LoginSetup;
use serde_json::{Value, json};
use support::office_client::{Client, Office};
use support::running_office::serve_again;
use support::wire_client::WireClient;

/// Sends a request that must succeed and returns its result.
async fn ok(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

fn team_body(office: &Office, member_count: u64) -> Value {
    let entry = |pattern: &str| json!({"name_pattern": pattern, "command": "claude", "working_folder": office.work_path()});
    json!({
        "body_version": 1,
        "lead": entry("{team}-lead"),
        "members": [{"entry": entry("{team}-member-{n}"), "count": member_count}],
    })
}

async fn save(client: &mut Client, name: &str, kind: &str, body: Value) -> String {
    let result = ok(
        client,
        "template.save",
        json!({"name": name, "kind": kind, "body": body}),
    )
    .await;
    result["template"]["id"].as_str().expect("id").to_owned()
}

async fn create_ceo(client: &mut Client, office: &Office) -> String {
    let result = ok(
        client,
        "agent.create",
        json!({
            "name": "Chief",
            "command": "claude",
            "working_folder": office.work_path(),
            "role": {"kind": "ceo"},
        }),
    )
    .await;
    result["id"].as_str().expect("id").to_owned()
}

fn unix_millis_now() -> i64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is past the epoch");
    i64::try_from(since_epoch.as_millis()).expect("milliseconds fit")
}

fn created_at_of(tree: &Value, team_id: &str) -> i64 {
    tree["teams"]
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["id"] == team_id)
        .expect("the team is in the tree")["created_at"]
        .as_i64()
        .expect("created_at is a number")
}

#[tokio::test]
async fn the_tree_carries_the_creation_time_of_each_team_and_keeps_it_over_a_restart() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let ceo = create_ceo(&mut client, &office).await;
    let template_id = save(&mut client, "Squad", "team", team_body(&office, 1)).await;
    let before = unix_millis_now();
    let mut team_ids = Vec::new();
    for team_name in ["Alpha", "Beta"] {
        let created = ok(
            &mut client,
            "template.create_team",
            json!({"template_id": template_id, "team_name": team_name, "parent_agent_id": ceo}),
        )
        .await;
        team_ids.push(created["team"]["id"].as_str().expect("id").to_owned());
    }
    let after = unix_millis_now();

    let tree = ok(&mut client, "hierarchy.tree", json!({})).await;
    let first = created_at_of(&tree, &team_ids[0]);
    let second = created_at_of(&tree, &team_ids[1]);
    assert!((before..=after).contains(&first), "{first}");
    assert!((first..=after).contains(&second), "{second}");

    let Office { serving, .. } = office;
    let serving = serve_again(serving.stop().await, LoginSetup::detect()).await;
    let mut client = Client::new(
        WireClient::authenticate_ok(serving.office.port, &serving.office.token()).await,
    );
    let tree_after_restart = ok(&mut client, "hierarchy.tree", json!({})).await;
    assert_eq!(created_at_of(&tree_after_restart, &team_ids[0]), first);
    assert_eq!(created_at_of(&tree_after_restart, &team_ids[1]), second);
    serving.stop().await;
}

#[tokio::test]
async fn a_team_rename_tells_every_client_and_refuses_a_taken_or_stale_name() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let ceo = create_ceo(&mut client, &office).await;
    let template_id = save(&mut client, "Squad", "team", team_body(&office, 1)).await;
    let mut team_ids = Vec::new();
    for team_name in ["Web", "Api"] {
        let created = ok(
            &mut client,
            "template.create_team",
            json!({"template_id": template_id, "team_name": team_name, "parent_agent_id": ceo}),
        )
        .await;
        team_ids.push(created["team"]["id"].as_str().expect("id").to_owned());
    }
    let web = &team_ids[0];

    let renamed = ok(
        &mut client,
        "team.rename",
        json!({"team_id": web, "name": " Frontend ", "expected_name": "Web"}),
    )
    .await;
    let taken = client
        .ask(
            "team.rename",
            json!({"team_id": web, "name": "API", "expected_name": "Frontend"}),
        )
        .await;
    let stale = client
        .ask(
            "team.rename",
            json!({"team_id": web, "name": "Ui", "expected_name": "Web"}),
        )
        .await;

    assert_eq!(renamed["name"], "Frontend", "{renamed}");
    // The team creates come first on the watcher; the rename follows them.
    while watcher.next_event("hierarchy.changed").await["cause"] != "team.renamed" {}
    assert_eq!(
        taken["error"]["fields"],
        json!([{"field": "name", "rule": "taken", "message": "a team named API already exists"}]),
        "{taken}"
    );
    assert_eq!(stale["error"]["code"], "conflict", "{stale}");
    assert_eq!(stale["error"]["message"], "the team is now named Frontend");
    office.serving.stop().await;
}

fn team_of<'tree>(tree: &'tree Value, team_id: &str) -> &'tree Value {
    tree["teams"]
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["id"] == team_id)
        .expect("the team is in the tree")
}

#[tokio::test]
async fn a_move_out_from_under_a_held_lead_keeps_the_hold_and_records_one_place_change() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let ceo = create_ceo(&mut client, &office).await;
    let template_id = save(&mut client, "Squad", "team", team_body(&office, 1)).await;
    let mut team_ids = Vec::new();
    for team_name in ["Web", "Api"] {
        let created = ok(
            &mut client,
            "template.create_team",
            json!({"template_id": template_id, "team_name": team_name, "parent_agent_id": ceo}),
        )
        .await;
        team_ids.push(created["team"]["id"].as_str().expect("id").to_owned());
    }
    let (web, api) = (&team_ids[0], &team_ids[1]);
    let tree = ok(&mut client, "hierarchy.tree", json!({})).await;
    let web_lead = team_of(&tree, web)["lead"]["id"].clone();
    let member = team_of(&tree, web)["members"][0]["id"].clone();
    ok(&mut client, "hold.set", json!({"agent_id": web_lead})).await;

    let moved = ok(
        &mut client,
        "agent.move",
        json!({"agent_id": member, "team_id": api, "expected_team_id": web, "expected_role": "member"}),
    )
    .await;

    assert_eq!(moved["changed"][0]["agent_id"], member, "{moved}");
    assert_eq!(moved["changed"][0]["new_team_id"], json!(api), "{moved}");
    assert_eq!(
        moved["kept_holds"],
        json!([{"agent_id": member, "set_by": "user", "reason": "kept on a change of place"}]),
        "{moved}"
    );
    while watcher.next_event("hierarchy.changed").await["cause"] != "agent.moved" {}
    let changed_holds = watcher.next_event("hold.changed").await;
    let holds = ok(&mut client, "hold.list", json!({})).await;
    assert_eq!(changed_holds["agents"], holds["agents"], "{changed_holds}");
    assert!(
        holds["agents"]
            .as_array()
            .expect("agent holds")
            .iter()
            .any(|hold| hold["agent_id"] == member),
        "{holds}"
    );
    let actions = ok(&mut client, "agent.actions", json!({"agent_id": member})).await;
    let place_changes: Vec<&Value> = actions
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == "place_change")
        .collect();
    assert_eq!(place_changes.len(), 1, "{actions}");
    assert_eq!(place_changes[0]["actor"], "user", "{actions}");
    assert!(
        actions
            .as_array()
            .expect("entries")
            .iter()
            .any(|entry| entry["action"] == "hold"),
        "{actions}"
    );
    office.serving.stop().await;
}
