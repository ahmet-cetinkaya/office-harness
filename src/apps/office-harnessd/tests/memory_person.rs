// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What the person changes and decides in the memory of a project and a team
//! (0101/FR-002, FR-003) through a real server. The rules of each change are
//! tested on the store; here stand the answers, the record, and the agents.

mod support;

use serde_json::{Value, json};
use support::archive_office::ok;
use support::memory_office::{Fixture, added, entry_fields, id_of, replace_fields, seed};
use support::office_client::{Client, error_text};
use support::secret_agents::{call, save};

const PERSON_ONLY: &str = "only the person does this";

/// The entry fields of the person: no short form of a scope.
fn words(title: &str, text: &str) -> Value {
    json!({"title": title, "text": text, "kind": "fact", "source": null})
}

fn with(mut fields: Value, more: &Value) -> Value {
    fields
        .as_object_mut()
        .expect("fields")
        .extend(more.as_object().expect("fields").clone());
    fields
}

fn at_version(id: &str, version: u32) -> Value {
    json!({"entry_id": id, "version": version})
}

fn decision(item: &str, version: u32, word: &str) -> Value {
    json!({"item_id": item, "version": version, "decision": word})
}

/// The id of an entry or a change that `max` proposed.
async fn proposed(fixture: &Fixture, kind: &str, fields: &Value) -> String {
    let answer = call(&fixture.max.caller, kind, fields).await;
    assert_eq!(answer["result"]["status"], "waits_for_person", "{answer}");
    id_of(&answer["result"])
}

async fn change_of(client: &mut Client, entry: &str) -> String {
    let entry = ok(client, "memory.entry", json!({"entry_id": entry})).await;
    entry["parts"]
        .as_array()
        .expect("parts")
        .iter()
        .find(|part| part["part_kind"] == "proposal")
        .expect("proposal")["item_id"]
        .as_str()
        .expect("id")
        .to_owned()
}

/// The titles that `max` finds, in the order of the names.
async fn found(fixture: &Fixture, query: &str) -> Vec<String> {
    let query = json!({"query": query});
    let answer = call(&fixture.max.caller, "memory.search", &query).await;
    let mut titles: Vec<String> = answer["result"]["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|entry| entry["title"].as_str().expect("title").to_owned())
        .collect();
    titles.sort();
    titles
}

/// The action and the detail of each change of the person, the oldest first.
fn recorded(fixture: &Fixture) -> Vec<(String, String)> {
    fixture
        .database()
        .prepare(
            "SELECT action, detail FROM audit_actions \
             WHERE actor = 'user' AND action LIKE 'memory_%' ORDER BY id",
        )
        .expect("statement")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("rows")
}

/// The part of SC-003 without removals: agents find exactly what was approved.
#[tokio::test]
async fn agents_find_exactly_what_the_person_approved() {
    let mut fixture = Fixture::open().await;
    let project = json!("project");
    let good = proposed(&fixture, "memory.add", &entry_fields("Note good", &project)).await;
    let bad = proposed(&fixture, "memory.add", &entry_fields("Note bad", &project)).await;
    let scope = ("team", fixture.web.clone());
    let titles = ["Port".to_owned(), "Branch".to_owned()];
    let kept = seed(&fixture.database(), (scope.0, &scope.1), &titles, "x");
    let mut changes = Vec::new();
    for id in &kept {
        let fields = with(replace_fields(id, 1, "changed"), &json!({"title": "Note"}));
        let title = format!("Note {}", changes.len());
        proposed(
            &fixture,
            "memory.replace",
            &with(fields, &json!({"title": title})),
        )
        .await;
        changes.push(change_of(&mut fixture.client, id).await);
    }
    assert_eq!(found(&fixture, "note").await, Vec::<String>::new());

    let client = &mut fixture.client;
    let answer = ok(client, "memory.decide", decision(&good, 1, "approve")).await;
    assert_eq!(
        answer,
        json!({"entry_id": good, "version": 1, "state": "active"})
    );
    let answer = ok(client, "memory.decide", decision(&bad, 1, "reject")).await;
    assert_eq!(answer["state"], "rejected");
    let answer = ok(client, "memory.decide", decision(&changes[0], 1, "approve")).await;
    assert_eq!(answer["version"], 2);
    ok(client, "memory.decide", decision(&changes[1], 1, "reject")).await;

    assert_eq!(found(&fixture, "note").await, ["Note 0", "Note good"]);
    assert_eq!(found(&fixture, "branch").await, ["Branch"]);
    let expected = [
        ("memory_proposal_approve", "project Site: Note good"),
        ("memory_proposal_reject", "project Site: Note bad"),
        ("memory_proposal_approve", "team Web: Note 0"),
        ("memory_proposal_reject", "team Web: Note 1"),
    ];
    assert_eq!(json!(recorded(&fixture)), json!(expected));
    let items = ok(&mut fixture.client, "needs_you.list", json!({})).await;
    assert_eq!(items["items"], json!([]), "no item because of a proposal");
    fixture.office.serving.stop().await;
}

/// US3: every change of the person, while the office is on hold.
#[tokio::test]
async fn the_person_keeps_the_memory_in_order_under_a_hold() {
    let mut fixture = Fixture::open().await;
    let scope = json!({"scope": {"kind": "team", "id": fixture.web}});
    let max = json!({"agent_id": fixture.max.id});
    ok(&mut fixture.client, "hold.set", max).await;
    save(&mut fixture.client, "API_KEY", "Marker-Value-0101").await;

    let client = &mut fixture.client;
    let fields = with(words("Port", "4100 with Marker-Value-0101"), &scope);
    let made = ok(client, "memory.save", fields).await;
    let id = made["entry_id"].as_str().expect("id").to_owned();
    assert_eq!(
        (&made["version"], &made["state"]),
        (&json!(1), &json!("active"))
    );
    let edit = with(words("Port", "4200"), &at_version(&id, 1));
    assert_eq!(ok(client, "memory.save", edit).await["version"], 2);
    // The same words again are no change.
    let same = with(words("Port", "4200"), &at_version(&id, 2));
    assert_eq!(ok(client, "memory.save", same).await["version"], 2);
    for is_pinned in [true, false] {
        let fields = with(at_version(&id, 2), &json!({"is_pinned": is_pinned}));
        ok(client, "memory.pin", fields).await;
        let entry = ok(client, "memory.entry", json!({"entry_id": id})).await;
        assert_eq!(entry["is_pinned"], is_pinned);
        assert_eq!(entry["has_person_word"], true);
        assert_eq!(entry["parts"][1]["text"], "4100 with [secret API_KEY]");
    }
    for (kind, state) in [
        ("memory.confirm", "active"),
        ("memory.archive", "archived"),
        ("memory.restore", "active"),
    ] {
        let answer = ok(client, kind, at_version(&id, 2)).await;
        assert_eq!(answer["state"], state, "{kind}");
    }
    let deleted = ok(client, "memory.delete", at_version(&id, 2)).await;
    assert_eq!(deleted, json!({"entry_id": id}));

    assert_eq!(fixture.count("memory_versions"), 0);
    let actions: Vec<String> = recorded(&fixture)
        .into_iter()
        .map(|(action, detail)| {
            assert_eq!(detail, "team Web: Port");
            action
        })
        .collect();
    let expected = [
        "add", "replace", "pin", "unpin", "confirm", "archive", "restore", "delete",
    ];
    let expected = expected.map(|word| format!("memory_entry_{word}"));
    assert_eq!(actions, expected);
    fixture.office.serving.stop().await;
}

/// SC-004: each refused change names its reason and changes nothing.
#[tokio::test]
async fn a_refused_change_names_its_field_and_changes_nothing() {
    let mut fixture = Fixture::open().await;
    let web = fixture.web.clone();
    let port = added(&fixture.lea, "Port").await;
    let titles: Vec<String> = (1..200).map(|number| format!("fill {number}")).collect();
    let filled = seed(&fixture.database(), ("team", &web), &titles, "x");
    let change = replace_fields(&filled[0], 1, "changed");
    let change = with(change, &json!({"title": "fill 1"}));
    proposed(&fixture, "memory.replace", &change).await;
    let item = change_of(&mut fixture.client, &filled[0]).await;
    let edit = with(words("fill 1", "newer"), &at_version(&filled[0], 1));
    ok(&mut fixture.client, "memory.save", edit).await;
    let before = fixture.kept();

    let scope = json!({"scope": {"kind": "team", "id": web}});
    let gone = json!({"scope": {"kind": "team", "id": "00000000-0000-4000-8000-000000000000"}});
    let long = "t".repeat(2_001);
    let shown = at_version(&port, 1);
    let cases = [
        (
            "memory.save",
            with(words("FILL 2", "x"), &shown),
            "invalid",
            Some("title"),
        ),
        (
            "memory.save",
            with(words("Port", &long), &shown),
            "invalid",
            Some("text"),
        ),
        (
            "memory.save",
            with(words("One more", "x"), &scope),
            "invalid",
            None,
        ),
        (
            "memory.save",
            with(words("Lost", "x"), &gone),
            "not_found",
            None,
        ),
        (
            "memory.save",
            with(words("Port", "x"), &at_version(&port, 7)),
            "conflict",
            None,
        ),
        (
            "memory.decide",
            decision(&item, 2, "approve"),
            "conflict",
            None,
        ),
        (
            "memory.decide",
            decision(&item, 2, "maybe"),
            "invalid",
            None,
        ),
        ("memory.pin", shown.clone(), "invalid", None),
        ("memory.archive", json!({"entry_id": port}), "invalid", None),
        ("memory.delete", at_version("no id", 1), "not_found", None),
    ];
    for (kind, fields, code, field) in cases {
        let answer = fixture.client.ask(kind, fields).await;
        assert_eq!(error_text(&answer).0, code, "{kind}: {answer}");
        let named = answer["error"]["fields"][0]["field"].as_str();
        assert_eq!(named, field, "{kind}: {answer}");
    }

    assert_eq!(fixture.kept(), before);
    fixture.office.serving.stop().await;
}

/// The first of two decisions counts, and no agent decides.
#[tokio::test]
async fn two_windows_decide_once_and_an_agent_never() {
    let mut fixture = Fixture::open().await;
    let wide = entry_fields("Wide", &json!("project"));
    let item = proposed(&fixture, "memory.add", &wide).await;
    let mut second = fixture.office.client().await;

    for (kind, fields) in [
        ("memory.decide", decision(&item, 1, "approve")),
        (
            "memory.save",
            with(words("Wide", "x"), &at_version(&item, 1)),
        ),
        ("memory.archive", at_version(&item, 1)),
        ("memory.delete", at_version(&item, 1)),
    ] {
        let answer = call(&fixture.max.caller, kind, &fields).await;
        assert_eq!(error_text(&answer), ("refused", PERSON_ONLY), "{kind}");
    }
    let approve = decision(&item, 1, "approve");
    let reject = decision(&item, 1, "reject");
    let (first, other) = tokio::join!(
        fixture.client.ask("memory.decide", approve),
        second.ask("memory.decide", reject)
    );

    let kept = [&first, &other]
        .into_iter()
        .filter(|answer| answer["ok"] == true)
        .count();
    assert_eq!(kept, 1, "{first} {other}");
    let refused = if first["ok"] == true { &other } else { &first };
    assert_eq!(error_text(refused).0, "conflict");
    assert_eq!(recorded(&fixture).len(), 1);
    fixture.office.serving.stop().await;
}
