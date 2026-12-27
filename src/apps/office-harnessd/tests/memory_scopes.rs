// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What happens to the memory when a team or a project moves, is archived, or
//! is deleted (0100/FR-007), through a real server.

mod support;

use std::time::Duration;

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::ok;
use support::memory_office::{Fixture, added, entry_fields, new_agent, seed};
use support::office_client::{Client, Leave, error_text};
use support::secret_agents::{call, save};
use tokio::time::timeout;

const CLOSED: &str = "the person decides about deleting this team";
const ONE_ROUND: Duration = Duration::from_secs(30);

fn entries_of(fixture: &Fixture, scope_id: &str) -> i64 {
    fixture
        .database()
        .query_row(
            "SELECT COUNT(*) FROM memory_entries WHERE scope_id = ?1",
            [scope_id],
            |row| row.get(0),
        )
        .expect("count")
}

async fn opened_question(client: &mut Client, fields: Value) -> (String, u64) {
    let question = ok(client, "memory.delete_question.open", fields).await;
    let id = question["question_id"].as_str().expect("id").to_owned();
    (id, question["entry_count"].as_u64().expect("count"))
}

fn delete_team(team: &str, entries: u64) -> Value {
    json!({"team_id": team, "confirm": true, "expected_agent_ids": Value::Null,
           "expected_memory_entries": entries})
}

/// Deletes a team as the window does: a first answer can name the agents.
async fn deleted_team(client: &mut Client, team: &str, entries: u64) -> Value {
    let mut fields = delete_team(team, entries);
    let first = client.ask("team.delete", fields.clone()).await;
    let Some(agents) = first["error"]["fields"].get("agent_ids") else {
        return first;
    };
    fields["expected_agent_ids"] = agents.clone();
    client.ask("team.delete", fields).await
}

#[tokio::test]
async fn a_team_takes_its_entries_along_and_reads_the_project_that_it_is_in_now() {
    let mut fixture = Fixture::open().await;
    let (web, old) = (fixture.web.clone(), fixture.project.clone());
    added(&fixture.max, "Port").await;
    let proposal = entry_fields("Proposed", &json!("project"));
    call(&fixture.max.caller, "memory.add", &proposal).await;
    let new = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Shop", "folder": fixture.office.records_path()}),
    )
    .await["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let database = fixture.database();
    seed(&database, ("project", &old), &["Old rule".to_owned()], "x");
    seed(&database, ("project", &new), &["New rule".to_owned()], "x");
    ok(
        &mut fixture.client,
        "team.move",
        json!({"team_id": web, "project_id": new, "expected_project_id": old}),
    )
    .await;

    let found = call(&fixture.max.caller, "memory.search", &json!({"query": ""})).await;
    let mut titles: Vec<&str> = found["result"]["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|entry| entry["title"].as_str().expect("title"))
        .collect();
    titles.sort_unstable();
    assert_eq!(titles, ["New rule", "Port"], "{found}");
    assert_eq!(entries_of(&fixture, &old), 2, "the proposal stays there");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_delete_takes_the_entries_only_with_their_number_and_a_question_keeps_agents_out() {
    let mut fixture = Fixture::open().await;
    let web = fixture.web.clone();
    added(&fixture.max, "Port").await;
    let max = &fixture.max.caller;
    let team = json!("team");

    let (first, count) = opened_question(&mut fixture.client, json!({"team_id": web})).await;
    let (second, _) = opened_question(&mut fixture.client, json!({"team_id": web})).await;
    assert_eq!(count, 1);
    for id in [&first, &second] {
        let refused = call(max, "memory.add", &entry_fields("Late", &team)).await;
        assert_eq!(error_text(&refused), ("refused", CLOSED));
        let close = json!({"question_id": id});
        ok(&mut fixture.client, "memory.delete_question.close", close).await;
    }
    let kept = call(max, "memory.add", &entry_fields("Late", &team)).await;
    assert_eq!(kept["ok"], true, "{kept}");

    // The question named 1; an older client names nothing.
    for old_number in [json!(1), Value::Null] {
        let mut fields = delete_team(&web, 1);
        fields["expected_memory_entries"] = old_number;
        let refused = fixture.client.ask("team.delete", fields).await;
        assert_eq!(error_text(&refused).0, "conflict", "{refused}");
        assert_eq!(refused["error"]["fields"]["memory_entry_count"], 2);
    }
    assert_eq!(entries_of(&fixture, &web), 2);
    let deleted = deleted_team(&mut fixture.client, &web, 2).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(fixture.count("memory_entries"), 0);
    assert_eq!(fixture.count("memory_versions"), 0);

    // The project goes only when nothing uses it, and then with its entries.
    let folder = json!({"name": "Empty", "folder": fixture.office.records_path()});
    let project = ok(&mut fixture.client, "project.create", folder).await["id"].clone();
    let id = project.as_str().expect("id").to_owned();
    seed(
        &fixture.database(),
        ("project", &id),
        &["Rule".to_owned()],
        "x",
    );
    let fields = json!({"project_id": id, "expected_memory_entries": 1});
    ok(&mut fixture.client, "project.delete", fields).await;
    assert_eq!(entries_of(&fixture, &id), 0);
    fixture.office.serving.stop().await;
}

/// A refused delete keeps the entries and opens the scope again.
#[tokio::test]
async fn a_delete_that_the_office_refuses_changes_no_memory() {
    let mut fixture = Fixture::open().await;
    let project = fixture.project.clone();
    seed(
        &fixture.database(),
        ("project", &project),
        &["Rule".to_owned()],
        "x",
    );
    let fields = json!({"project_id": project, "expected_memory_entries": 1});
    let refused = fixture.client.ask("project.delete", fields).await;
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(entries_of(&fixture, &project), 1);
    let proposal = entry_fields("After", &json!("project"));
    let kept = call(&fixture.max.caller, "memory.add", &proposal).await;
    assert_eq!(kept["ok"], true, "{kept}");
    fixture.office.serving.stop().await;
}

/// The team of an archived lead keeps its entries, also over a restart that
/// removes those of a team that is gone, and gives them to nobody. The
/// permanent delete of the lead takes them.
#[tokio::test]
async fn an_archived_team_keeps_its_entries_until_its_lead_is_deleted() {
    let mut fixture = Fixture::open().await;
    let (web, lea) = (fixture.web.clone(), fixture.lea.id.clone());
    added(&fixture.max, "Port").await;
    let chief = json!({"role": {"kind": "ceo"}});
    let chief = new_agent(&fixture.office, &mut fixture.client, "chief", chief).await;
    let archived = fixture.client.archive(&lea).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let found = call(&chief.caller, "memory.search", &json!({"query": ""})).await;
    assert_eq!(found["result"]["entries"], json!([]), "{found}");
    let gone = "00000000-0000-4000-8000-000000000001";
    seed(
        &fixture.database(),
        ("team", gone),
        &["Left".to_owned()],
        "x",
    );

    let Fixture { office, client, .. } = fixture;
    drop(client);
    let office =
        Box::pin(office.restart_editing(Leave::Normally, ServerOptions::default(), |_| {})).await;
    let mut client = office.client().await;
    let (_, count) = opened_question(&mut client, json!({"agent_id": lea})).await;
    assert_eq!(count, 1);
    let database =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let kept = || -> Vec<String> {
        let mut statement = database
            .prepare("SELECT scope_id FROM memory_entries")
            .expect("statement");
        let rows = statement.query_map([], |row| row.get(0)).expect("rows");
        rows.map(|row| row.expect("row")).collect()
    };
    assert_eq!(kept(), [web]);
    let mut fields = json!({"agent_id": lea, "include_descendants": true, "descendant_count": 1});
    let refused = client.ask("agent.delete", fields.clone()).await;
    assert_eq!(
        refused["error"]["fields"]["memory_entry_count"], 1,
        "{refused}"
    );
    fields["expected_memory_entries"] = json!(1);
    ok(&mut client, "agent.delete", fields).await;
    assert_eq!(kept(), Vec::<String>::new());
    office.serving.stop().await;
}

async fn asked(caller: &support::secret_agents::Caller, team: &str) -> String {
    let answer = call(caller, "team.delete", &json!({"team_id": team})).await;
    answer["result"]["item_id"]
        .as_str()
        .unwrap_or_else(|| panic!("an item: {answer}"))
        .to_owned()
}

/// The item of a CEO names the number, and another number makes it stale.
#[tokio::test]
async fn an_accepted_delete_takes_the_entries_that_its_item_named() {
    let mut fixture = Fixture::open().await;
    let web = fixture.web.clone();
    added(&fixture.max, "Port").await;
    let chief = json!({"role": {"kind": "ceo"}});
    let chief = new_agent(&fixture.office, &mut fixture.client, "chief", chief).await;
    let item = asked(&chief.caller, &web).await;
    let listed = ok(&mut fixture.client, "needs_you.list", json!({})).await;
    let shown = listed["items"].as_array().expect("items");
    let shown = shown.iter().find(|entry| entry["item_id"] == item.as_str());
    assert_eq!(shown.expect("the item")["expected_memory_entries"], 1);

    added(&fixture.max, "Branch").await;
    let accept = |item: &str| json!({"item_id": item, "accept": true});
    let stale = ok(&mut fixture.client, "needs_you.confirm", accept(&item)).await;
    assert_eq!(stale["state"], "stale", "{stale}");
    assert_eq!(entries_of(&fixture, &web), 2);
    let item = asked(&chief.caller, &web).await;
    let accepted = ok(&mut fixture.client, "needs_you.confirm", accept(&item)).await;
    assert_eq!(accepted["state"], "accepted", "{accepted}");
    assert_eq!(entries_of(&fixture, &web), 0);
    fixture.office.serving.stop().await;
}

/// D12: the two paths take their locks in one order.
#[tokio::test]
async fn a_secret_that_changes_while_a_delete_is_accepted_blocks_nothing() {
    let mut fixture = Fixture::open().await;
    let mut other = fixture.office.client().await;
    let chief = json!({"role": {"kind": "ceo"}});
    let chief = new_agent(&fixture.office, &mut fixture.client, "chief", chief).await;
    for round in 0..20 {
        let team = json!({"name": format!("Team {round}")});
        let team = ok(&mut fixture.client, "team.create", team).await["id"].clone();
        let team = team.as_str().expect("id").to_owned();
        let value = format!("changing-value-{round}");
        seed(
            &fixture.database(),
            ("team", &team),
            std::slice::from_ref(&value),
            &value,
        );
        let item = asked(&chief.caller, &team).await;
        let accept = json!({"item_id": item, "accept": true});
        let (accepted, saved) = timeout(ONE_ROUND, async {
            tokio::join!(
                fixture.client.ask("needs_you.confirm", accept),
                save(&mut other, "API_KEY", &value),
            )
        })
        .await
        .expect("neither waits for the other");
        assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
        assert_eq!(saved["ok"], true, "{saved}");
        assert_eq!(entries_of(&fixture, &team), 0);
    }
    fixture.office.serving.stop().await;
}
