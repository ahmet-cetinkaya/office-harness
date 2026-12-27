// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Taking back the writes of one agent, and the files of an export (0101/
//! FR-004, FR-005) through a real server. Which entry an undo changes is
//! tested on the domain.

mod support;

use std::fs;
use std::path::Path;

use office_harnessd::server::ServerOptions;
use rusqlite::Connection;
use serde_json::{Value, json};
use support::archive_office::ok;
use support::memory_office::{Agent, Fixture, added, entry_fields, pin, replace_fields, seed};
use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::{call, contains, save};
use wire::PAGE_BYTES;

const ENTRIES_OF_SC_006: usize = 20;
const LATE_VALUE: &str = "Marker-Value-0102";

async fn replaced(agent: &Agent, id: &str, version: u32, text: &str) {
    let mut fields = replace_fields(id, version, text);
    fields["title"] = json!(format!("title of {id}"));
    let answer = call(&agent.caller, "memory.replace", &fields).await;
    assert_eq!(answer["result"]["status"], "active", "{answer}");
}

/// The fields that name `max` and every write of it.
fn all_of_max(fixture: &Fixture) -> Value {
    json!({"scope": {"kind": "team", "id": fixture.web}, "agent_id": fixture.max.id, "since": 0})
}

fn with_plan(mut target: Value, preview: &Value) -> Value {
    target["plan_id"] = preview["plan_id"].clone();
    target
}

async fn entry(client: &mut Client, id: &str) -> Value {
    ok(client, "memory.entry", json!({"entry_id": id})).await
}

fn ids(lines: &Value) -> Vec<&str> {
    let mut ids: Vec<&str> = lines
        .as_array()
        .expect("lines")
        .iter()
        .map(|line| line["entry_id"].as_str().expect("id"))
        .collect();
    ids.sort_unstable();
    ids
}

/// SC-005 and US4/S1, S2.
#[tokio::test]
async fn an_undo_does_what_its_list_says() {
    let mut fixture = Fixture::open().await;
    let mut own = [
        added(&fixture.max, "First").await,
        added(&fixture.max, "Second").await,
    ];
    own.sort_unstable();
    let of_lea = added(&fixture.lea, "Of the lead").await;
    replaced(&fixture.max, &of_lea, 1, "wrong").await;
    let mixed = added(&fixture.lea, "Mixed").await;
    replaced(&fixture.max, &mixed, 1, "wrong").await;
    replaced(&fixture.lea, &mixed, 2, "right").await;
    let wide = entry_fields("Wide", &json!("project"));
    call(&fixture.max.caller, "memory.add", &wide).await;

    let target = all_of_max(&fixture);
    let writers = json!({"scope": target["scope"]});
    let client = &mut fixture.client;
    let names = ok(client, "memory.undo.preview", writers).await;
    assert_eq!(names["writers"].as_array().expect("writers").len(), 2);
    assert_eq!(
        names["writers"][1],
        json!({"agent_id": fixture.max.id, "name": "max", "kind": "agent"})
    );
    assert_eq!(names["plan_id"], Value::Null);

    let preview = ok(client, "memory.undo.preview", target.clone()).await;
    assert_eq!(ids(&preview["archived"]), own);
    assert_eq!(ids(&preview["reverted"]), [of_lea.as_str()]);
    assert_eq!(preview["rejected"], json!([]), "another scope");
    let kept = &preview["kept"][0];
    assert_eq!(kept["entry_id"], mixed);
    assert_eq!(kept["reason"], "changed_later");
    assert_eq!(kept["changed_by"]["name"], "lea");
    assert_eq!(entry(client, &own[0]).await["state"], "active");

    let run = with_plan(target.clone(), &preview);
    let answer = ok(client, "memory.undo.run", run.clone()).await;
    assert_eq!(answer, json!({"archived": 2, "reverted": 1, "rejected": 0}));

    for id in &own {
        assert_eq!(entry(client, id).await["state"], "archived");
    }
    let back = entry(client, &of_lea).await;
    assert_eq!(
        (&back["title"], &back["text"], &back["version"]),
        (&json!("Of the lead"), &json!("text of it"), &json!(3))
    );
    assert_eq!(back["author"]["name"], "lea");
    assert_eq!(back["parts"].as_array().expect("versions").len(), 3);
    assert_eq!(entry(client, &mixed).await["text"], "right");
    // The same list again: there is nothing left of it.
    let again = client.ask("memory.undo.run", run).await;
    assert_eq!(error_text(&again).0, "conflict", "{again}");
    assert_eq!(again["error"]["fields"]["preview"]["plan_id"], Value::Null);
    let recorded: String = fixture
        .database()
        .query_row(
            "SELECT detail FROM audit_actions WHERE action = 'memory_undo' AND actor = 'user'",
            [],
            |row| row.get(0),
        )
        .expect("one record");
    assert_eq!(
        recorded,
        "team Web: max, 2 archived, 1 reverted, 0 rejected"
    );
    fixture.office.serving.stop().await;
}

/// A new version, an archive, or a pin after the list changes nothing and
/// shows the new list.
#[tokio::test]
async fn a_list_that_is_old_is_not_run() {
    let mut fixture = Fixture::open().await;
    let first = added(&fixture.max, "First").await;
    let second = added(&fixture.max, "Second").await;
    let target = all_of_max(&fixture);
    let mut preview = ok(&mut fixture.client, "memory.undo.preview", target.clone()).await;

    for round in 0..3 {
        match round {
            0 => replaced(&fixture.max, &first, 1, "newer").await,
            1 => pin(&fixture.database(), &first, 5),
            _ => {
                let archive = json!({"entry_id": second, "version": 1});
                ok(&mut fixture.client, "memory.archive", archive).await;
            }
        }
        let run = with_plan(target.clone(), &preview);
        let answer = fixture.client.ask("memory.undo.run", run).await;
        assert_eq!(error_text(&answer).0, "conflict", "{round}: {answer}");
        let shown = entry(&mut fixture.client, &first).await;
        assert_eq!(shown["state"], "active", "{round}");
        let newer = answer["error"]["fields"]["preview"].clone();
        assert_ne!(newer["plan_id"], preview["plan_id"], "{round}");
        preview = newer;
    }

    let run = with_plan(target, &preview);
    let answer = ok(&mut fixture.client, "memory.undo.run", run).await;
    assert_eq!(answer["archived"], 1);
    fixture.office.serving.stop().await;
}

/// The words that an undo took away stay away when the author of the ones that
/// it brought back is undone since a time after them.
#[tokio::test]
async fn an_undo_of_the_earlier_author_keeps_what_the_first_undo_did() {
    let mut fixture = Fixture::open().await;
    let id = added(&fixture.lea, "Port").await;
    replaced(&fixture.max, &id, 1, "wrong").await;
    let of_max = all_of_max(&fixture);
    let preview = ok(&mut fixture.client, "memory.undo.preview", of_max.clone()).await;
    let run = with_plan(of_max, &preview);
    ok(&mut fixture.client, "memory.undo.run", run).await;

    let since: i64 = fixture
        .database()
        .query_row(
            "SELECT written_at FROM memory_versions WHERE number = 2",
            [],
            |row| row.get(0),
        )
        .expect("the time of the wrong text");
    let of_lea = json!({"scope": {"kind": "team", "id": fixture.web},
                        "agent_id": fixture.lea.id, "since": since});
    let preview = ok(&mut fixture.client, "memory.undo.preview", of_lea).await;
    assert_eq!(preview["plan_id"], Value::Null, "{preview}");
    fixture.office.serving.stop().await;
}

/// SC-006 on the side of the server, and the names of FR-005.
#[tokio::test]
async fn an_export_names_its_files_from_ids_and_holds_no_secret() {
    let mut fixture = Fixture::open().await;
    let web = fixture.web.clone();
    let titles: Vec<String> = (1..ENTRIES_OF_SC_006)
        .map(|number| format!("../entry {number}"))
        .collect();
    seed(
        &fixture.database(),
        ("team", &web),
        &titles,
        "a [secret OLD_KEY] b",
    );
    let port = added(&fixture.lea, "Port with Marker-Value-0101").await;
    let archived = added(&fixture.lea, "Gone").await;
    let fields = json!({"entry_id": archived, "version": 1});
    ok(&mut fixture.client, "memory.archive", fields).await;
    save(&mut fixture.client, "API_KEY", "Marker-Value-0101").await;

    let scope = json!({"scope": {"kind": "team", "id": web}});
    let export = ok(&mut fixture.client, "memory.export", scope).await;

    let folder = export["folder_name"].as_str().expect("folder");
    let day = folder
        .strip_prefix(&format!("memory-team-{web}-"))
        .expect("the scope in the name");
    assert_eq!(day.len(), "2026-12-27".len(), "{folder}");
    let files = export["files"].as_array().expect("files");
    assert_eq!(files.len(), ENTRIES_OF_SC_006);
    assert_eq!(export["next"], Value::Null);
    let text = export.to_string();
    assert!(!contains(text.as_bytes(), "_KEY"), "{text}");
    assert!(!contains(text.as_bytes(), "Marker-Value"), "{text}");
    let own = files
        .iter()
        .find(|file| file["name"] == format!("fact-{port}.md"))
        .expect("the file of the entry");
    let expected = format!(
        "# Port with [secret]\n\n- Kind: fact\n- Scope: team Web\n- Author: lea (agent)\n\
         - Date: {day}\n\ntext of it\n"
    );
    assert_eq!(own["text"], expected);

    let gone = json!({"scope": {"kind": "team", "id": "00000000-0000-4000-8000-000000000000"}});
    let answer = fixture.client.ask("memory.export", gone).await;
    assert_eq!(error_text(&answer).0, "not_found", "{answer}");
    for kind in ["memory.export", "memory.undo.preview", "memory.undo.run"] {
        let answer = call(&fixture.lea.caller, kind, &json!({})).await;
        assert_eq!(error_text(&answer).0, "refused", "{kind}");
    }
    fixture.office.serving.stop().await;
}

/// A store that was locked at the start gives its values to the export, and an
/// undo keeps no value again that was unknown at its save.
#[tokio::test]
async fn a_store_that_opens_after_the_start_counts_for_an_export_and_an_undo() {
    let mut fixture = Fixture::open().await;
    save(&mut fixture.client, "API_KEY", LATE_VALUE).await;
    let id = added(&fixture.lea, "Port").await;
    replaced(&fixture.max, &id, 1, "later").await;
    let target = all_of_max(&fixture);
    let office = reopened_with_late_value(fixture.office).await;
    let mut client = office.client().await;

    let scope = json!({"scope": target["scope"]});
    let export = ok(&mut client, "memory.export", scope).await;
    let text = export["files"][0]["text"].as_str().expect("text");
    assert!(text.ends_with("later [secret]\n"), "{text}");
    assert!(!export.to_string().contains(LATE_VALUE), "{export}");

    let preview = ok(&mut client, "memory.undo.preview", target.clone()).await;
    let run = with_plan(target, &preview);
    let answer = ok(&mut client, "memory.undo.run", run).await;
    assert_eq!(answer["reverted"], 1, "{answer}");
    let kept: String = Connection::open(office.serving.office.config.database_path())
        .expect("database")
        .query_row("SELECT text FROM memory_entries", [], |row| row.get(0))
        .expect("the text of the entry");
    assert_eq!(kept, "text of it [secret API_KEY]");
    office.serving.stop().await;
}

/// Starts the office again with a locked store that opens after the start.
/// Every text has a value of it that no save could replace.
async fn reopened_with_late_value(office: Office) -> Office {
    let key = office.serving.office.config.secret_key_path();
    let away = key.with_extension("away");
    let edit = |database: &Path| {
        let database = Connection::open(database).expect("database");
        for table in ["memory_entries", "memory_versions"] {
            let with_value = format!("UPDATE {table} SET text = text || ' ' || ?1");
            database.execute(&with_value, [LATE_VALUE]).expect("texts");
        }
        fs::rename(&key, &away).expect("lock");
    };
    let options = ServerOptions::default();
    let office = Box::pin(office.restart_editing(Leave::Normally, options, edit)).await;
    fs::rename(&away, &key).expect("unlock");
    office
}

/// 200 entries of the largest text come in pages, each file once.
#[tokio::test]
async fn a_large_export_comes_in_pages() {
    let mut fixture = Fixture::open().await;
    let titles: Vec<String> = (0..200).map(|number| format!("entry {number}")).collect();
    let text = "\u{1F600}".repeat(2_000);
    seed(&fixture.database(), ("team", &fixture.web), &titles, &text);

    let mut names = std::collections::HashSet::new();
    let mut fields = json!({"scope": {"kind": "team", "id": fixture.web}});
    loop {
        let page = ok(&mut fixture.client, "memory.export", fields.clone()).await;
        assert!(page.to_string().len() <= PAGE_BYTES + 64);
        for file in page["files"].as_array().expect("files") {
            assert!(names.insert(file["name"].clone()));
        }
        if page["next"].is_null() {
            break;
        }
        fields["after"] = page["next"].clone();
    }

    assert_eq!(names.len(), titles.len());
    fixture.office.serving.stop().await;
}
