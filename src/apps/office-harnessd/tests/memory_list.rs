// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What the person reads in the memory of a project and a team (0101) through
//! a real server: the list with its marks, the pages, and the news that every
//! window gets.

mod support;

use std::time::Duration;

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use support::archive_office::ok;
use support::memory_office::{
    Fixture, added, deleted_team, entry_fields, pin, replace_fields, seed,
};
use support::office_client::{Client, error_text};
use support::secret_agents::call;
use tokio::time::timeout;
use wire::PAGE_BYTES;

/// The first part of SC-001 of 0101.
const NEWS_LIMIT: Duration = Duration::from_secs(2);
const PERSON_ONLY: &str = "only the person does this";
/// The cap of each state.
const ITEMS_PER_STATE: usize = 200;
/// The largest text of an entry: 2,000 characters of 4 bytes each.
const TEXT_CHARS: usize = 2_000;

fn team_scope(fixture: &Fixture) -> Value {
    json!({"kind": "team", "id": fixture.web})
}

fn item_titled<'list>(list: &'list Value, title: &str) -> &'list Value {
    list["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["title"] == title)
        .unwrap_or_else(|| panic!("no item {title:?} in {list}"))
}

/// The news of the next event of a scope, in time.
async fn next_news(client: &mut Client) -> Value {
    timeout(NEWS_LIMIT, client.next_event("memory.changed"))
        .await
        .expect("an event in time")
}

/// Every page of an answer, each within the limit.
async fn pages_of(client: &mut Client, kind: &str, fields: &Value) -> Vec<Value> {
    let mut pages: Vec<Value> = Vec::new();
    loop {
        let mut asked = fields.clone();
        if let Some(last) = pages.last() {
            asked["after"] = last["next"].clone();
        }
        let page = ok(client, kind, asked).await;
        assert!(page.to_string().len() <= PAGE_BYTES + 64);
        let is_last = page["next"].is_null();
        pages.push(page);
        if is_last {
            return pages;
        }
    }
}

fn count_of(pages: &[Value], field: &str) -> usize {
    pages
        .iter()
        .map(|page| page[field].as_array().expect("parts").len())
        .sum()
}

/// US1/S1, S2, and SC-001: a write of an agent is new until a window saw it,
/// and every window learns both.
#[tokio::test]
async fn a_write_of_an_agent_is_new_in_every_window_until_one_saw_it() {
    let mut fixture = Fixture::open().await;
    let scope = team_scope(&fixture);
    let mut second = fixture.office.client().await;
    let own = seed(
        &fixture.database(),
        ("team", &fixture.web),
        &["Of the person".to_owned()],
        "x",
    )
    .remove(0);
    pin(&fixture.database(), &own, 5);
    let quiet = ok(&mut fixture.client, "memory.scopes", json!({})).await;
    assert_eq!(quiet, json!({"scopes": []}));

    let port = added(&fixture.lea, "Port").await;
    for client in [&mut fixture.client, &mut second] {
        let news = next_news(client).await;
        assert_eq!(news["scope"], scope);
        assert_eq!(
            (&news["new"], &news["changed"], &news["waiting"]),
            (&json!(1), &json!(0), &json!(0))
        );
    }
    let rows = ok(&mut fixture.client, "memory.scopes", json!({})).await;
    assert_eq!(
        rows["scopes"],
        json!([{"scope": scope, "new": 1, "changed": 0, "waiting": 0}])
    );
    let list = ok(&mut fixture.client, "memory.list", json!({"scope": scope})).await;
    assert_eq!(
        list["counts"],
        json!({"active": 2, "waiting": 0, "needs_look": 0, "archived": 0, "rejected": 0})
    );
    let item = item_titled(&list, "Port");
    assert_eq!(item["marks"], json!(["new"]));
    assert_eq!(item["entry_id"], port);
    assert_eq!(item["item_kind"], "entry");
    assert_eq!(
        item["author"],
        json!({"kind": "agent", "id": fixture.lea.id, "name": "lea"})
    );
    assert_eq!(
        item_titled(&list, "Of the person")["marks"],
        json!(["pinned"])
    );

    let seen = json!({"scope": scope, "newest_change": list["newest_change"]});
    assert_eq!(
        ok(&mut fixture.client, "memory.seen", seen.clone()).await,
        json!({})
    );
    assert_eq!(next_news(&mut second).await["new"], 0);

    call(
        &fixture.max.caller,
        "memory.replace",
        &replace_fields(&port, 1, "It moved"),
    )
    .await;
    let news = next_news(&mut second).await;
    assert_eq!((&news["new"], &news["changed"]), (&json!(0), &json!(1)));
    // An older number takes nothing back.
    ok(&mut fixture.client, "memory.seen", seen).await;
    let list = ok(&mut fixture.client, "memory.list", json!({"scope": scope})).await;
    assert_eq!(item_titled(&list, "Port")["marks"], json!(["changed"]));
    // A number that no write has yet hides no later write.
    let ahead = json!({"scope": scope, "newest_change": i64::MAX});
    ok(&mut fixture.client, "memory.seen", ahead).await;
    added(&fixture.lea, "Later").await;
    let list = ok(&mut fixture.client, "memory.list", json!({"scope": scope})).await;
    assert_eq!(item_titled(&list, "Later")["marks"], json!(["new"]));
    fixture.office.serving.stop().await;
}

/// US1/S3: an entry shows its versions and what waits for the person.
#[tokio::test]
async fn an_entry_shows_its_versions_and_its_proposals() {
    let mut fixture = Fixture::open().await;
    let port = added(&fixture.lea, "Port").await;
    let replace = replace_fields(&port, 1, "Second");
    call(&fixture.max.caller, "memory.replace", &replace).await;
    pin(&fixture.database(), &port, 5);
    let proposed = replace_fields(&port, 2, "Third");
    let answer = call(&fixture.max.caller, "memory.replace", &proposed).await;
    assert_eq!(answer["result"]["status"], "waits_for_person", "{answer}");

    let entry = ok(
        &mut fixture.client,
        "memory.entry",
        json!({"entry_id": port}),
    )
    .await;
    assert_eq!(entry["scope"], team_scope(&fixture));
    assert_eq!(
        (&entry["version"], &entry["text"]),
        (&json!(2), &json!("Second"))
    );
    assert_eq!(entry["is_pinned"], true);
    assert_eq!(entry["last_read_at"], Value::Null);
    assert_eq!(entry["next"], Value::Null);
    let parts = entry["parts"].as_array().expect("parts");
    let shown: Vec<(&Value, &Value)> = parts
        .iter()
        .map(|part| (&part["part_kind"], &part["text"]))
        .collect();
    assert_eq!(
        json!(shown),
        json!([
            ["version", "Second"],
            ["version", "text of it"],
            ["proposal", "Third"]
        ])
    );
    assert_eq!(parts[2]["base_version"], 2);
    assert_eq!(parts[2]["state"], "waiting");

    let list = json!({"scope": team_scope(&fixture)});
    let list = ok(&mut fixture.client, "memory.list", list).await;
    let change = list["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["item_kind"] == "change")
        .expect("the proposed change");
    assert_eq!(change["proposal_id"], parts[2]["item_id"]);
    assert_eq!(change["entry_id"], port);
    assert_eq!(change["marks"], json!(["waiting"]));
    assert_eq!(list["counts"]["waiting"], 1);

    // An entry for the project waits as a whole.
    let wide = entry_fields("Wide", &json!("project"));
    call(&fixture.max.caller, "memory.add", &wide).await;
    let project = json!({"scope": {"kind": "project", "id": fixture.project}});
    let list = ok(&mut fixture.client, "memory.list", project).await;
    let item = item_titled(&list, "Wide");
    assert_eq!(item["item_kind"], "proposed_entry");
    assert_eq!(item["state"], "proposed");
    assert_eq!(item["marks"], json!(["waiting"]));

    for unknown in ["00000000-0000-4000-8000-000000000000", "no id"] {
        let answer = fixture
            .client
            .ask("memory.entry", json!({"entry_id": unknown}))
            .await;
        assert_eq!(error_text(&answer).0, "not_found", "{answer}");
    }
    fixture.office.serving.stop().await;
}

/// The largest memory that the caps allow.
fn fill(database: &Connection, team: &str, text: &str) {
    for state in ["active", "proposed", "archived", "rejected"] {
        let titles: Vec<String> = (0..ITEMS_PER_STATE)
            .map(|number| format!("{state} {number}"))
            .collect();
        for id in seed(database, ("team", team), &titles, text) {
            database
                .execute(
                    "UPDATE memory_entries SET state = ?2 WHERE id = ?1",
                    [id.as_str(), state],
                )
                .expect("state");
        }
    }
}

/// 49 more versions and 200 proposals of one entry.
fn fill_entry(database: &Connection, entry_id: &str, text: &str) {
    for number in 2..=50 {
        database
            .execute(
                "INSERT INTO memory_versions (entry_id, number, title, text, kind, author_kind, \
                 author_name, has_person_word, written_at) \
                 VALUES (?1, ?2, 'T', ?3, 'fact', 'person', 'You', 1, 1)",
                params![entry_id, number, text],
            )
            .expect("version");
    }
    for _ in 0..ITEMS_PER_STATE {
        database
            .execute(
                "INSERT INTO memory_proposals (id, entry_id, action, base_version, title, text, \
                 kind, author_kind, author_name, made_at, state, state_changed_at, change_number) \
                 VALUES (?1, ?2, 'change', 1, 'T', ?3, 'fact', 'agent', 'lea', 1, 'waiting', 1, 0)",
                params![kernel::AgentId::generate().to_string(), entry_id, text],
            )
            .expect("proposal");
    }
}

/// Edge case of 0101: a full memory comes in pages, and a change between two
/// pages shows in the revision.
#[tokio::test]
async fn a_full_memory_comes_in_pages_within_the_limit() {
    let mut fixture = Fixture::open().await;
    let text = "\u{1F600}".repeat(TEXT_CHARS);
    let database = fixture.database();
    fill(&database, &fixture.web, &text);
    let list_fields = json!({"scope": team_scope(&fixture)});

    let pages = pages_of(&mut fixture.client, "memory.list", &list_fields).await;

    assert!(pages.len() > 1);
    assert_eq!(count_of(&pages, "items"), 4 * ITEMS_PER_STATE);
    assert_eq!(pages[0]["counts"]["rejected"], ITEMS_PER_STATE);

    let big = seed(&database, ("team", &fixture.ops), &["T".to_owned()], &text).remove(0);
    fill_entry(&database, &big, &text);
    let entry_fields = json!({"entry_id": big});
    let entry_pages = pages_of(&mut fixture.client, "memory.entry", &entry_fields).await;
    assert!(entry_pages.len() > 1);
    assert_eq!(count_of(&entry_pages, "parts"), 50 + ITEMS_PER_STATE);

    // The team is full, so only a replace of an agent's own entry moves it.
    database
        .execute(
            "UPDATE memory_entries SET has_person_word = 0 WHERE title = 'active 0'",
            [],
        )
        .expect("own entry");
    let own: String = database
        .query_row(
            "SELECT id FROM memory_entries WHERE title = 'active 0'",
            [],
            |row| row.get(0),
        )
        .expect("id");
    let answer = call(
        &fixture.lea.caller,
        "memory.replace",
        &replace_fields(&own, 1, "short"),
    )
    .await;
    assert_eq!(answer["ok"], true, "{answer}");
    let mut second = list_fields.clone();
    second["after"] = pages[0]["next"].clone();
    let second = ok(&mut fixture.client, "memory.list", second).await;
    assert_ne!(second["revision"], pages[0]["revision"]);
    fixture.office.serving.stop().await;
}

/// The person's requests refuse an agent and a request with other fields.
#[tokio::test]
async fn an_agent_gets_none_of_it_and_a_wrong_request_is_named() {
    let mut fixture = Fixture::open().await;
    let scope = team_scope(&fixture);
    let id = added(&fixture.lea, "Port").await;
    for (kind, fields) in [
        ("memory.scopes", json!({})),
        ("memory.list", json!({"scope": scope})),
        ("memory.entry", json!({"entry_id": id})),
        ("memory.seen", json!({"scope": scope, "newest_change": 1})),
        (
            "memory.checks.set",
            json!({"scope": scope, "daily_check": false}),
        ),
    ] {
        let answer = call(&fixture.lea.caller, kind, &fields).await;
        assert_eq!(error_text(&answer), ("refused", PERSON_ONLY), "{kind}");
    }
    for (kind, fields) in [
        ("memory.scopes", json!({"scope": scope})),
        ("memory.list", json!({"scope": "team"})),
        (
            "memory.list",
            json!({"scope": {"kind": "office", "id": "x"}}),
        ),
        ("memory.entry", json!({"entry_id": 5})),
        ("memory.seen", json!({"scope": scope})),
        (
            "memory.checks.set",
            json!({"scope": scope, "daily_check": "off"}),
        ),
    ] {
        let answer = fixture.client.ask(kind, fields).await;
        assert_eq!(error_text(&answer).0, "invalid", "{answer}");
    }
    fixture.office.serving.stop().await;
}

/// A deleted team takes its row out of every window.
#[tokio::test]
async fn a_deleted_team_is_told_to_every_window() {
    let mut fixture = Fixture::open().await;
    let mut second = fixture.office.client().await;
    let team = fixture.ops.clone();
    let answer = deleted_team(&mut fixture.client, &team, 0).await;
    assert_eq!(answer["ok"], true, "{answer}");
    let removed = timeout(NEWS_LIMIT, second.next_event("memory.scope_removed"))
        .await
        .expect("an event in time");
    assert_eq!(removed["scope"], json!({"kind": "team", "id": team}));
    fixture.office.serving.stop().await;
}
