// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! No secret value stays in the memory of a team (0100/FR-004, SC-007)
//! through a real server: a value that the office knows is replaced at the
//! save, and one that becomes a secret later is replaced in every kept text.

mod support;

use rusqlite::Connection;
use serde_json::{Value, json};
use support::archive_office::{credential_body, ok};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, actions_of, call, caller_of, contains, save};

const NAME: &str = "API_KEY";
const VALUE: &str = "Marker-Value-0100";
const PLACEHOLDER: &str = "[secret API_KEY]";

struct Fixture {
    office: Office,
    client: Client,
    lead: String,
    caller: Caller,
}

/// The lead of a team in a project.
async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let folder = office.work_path().to_owned();
    office
        .clis
        .add("lea", &credential_body(office.records_path(), "lea", ""));
    let project = json!({"name": "Site", "folder": folder});
    let project = ok(&mut client, "project.create", project).await;
    let team = ok(
        &mut client,
        "team.create",
        json!({"name": "Web", "project_id": project["id"],
               "lead": {"name": "lea", "command": "lea", "working_folder": folder}}),
    )
    .await;
    let lead = team["lead_agent_id"].as_str().expect("lead").to_owned();
    client.start(&lead).await;
    let caller = caller_of(office.records_path(), "lea").await;
    Fixture {
        office,
        client,
        lead,
        caller,
    }
}

impl Fixture {
    async fn add(&self, title: &str, scope: &str) -> String {
        let fields = json!({"title": title, "text": format!("Use {VALUE} here"),
                            "kind": "fact", "source": format!("docs/{VALUE}.md"),
                            "scope": scope});
        let answer = call(&self.caller, "memory.add", &fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"]["id"].as_str().expect("id").to_owned()
    }

    async fn found(&self, query: &str) -> Value {
        let answer = call(&self.caller, "memory.search", &json!({"query": query})).await;
        answer["result"]["entries"].clone()
    }

    fn database(&self) -> Connection {
        Connection::open(self.office.serving.office.config.database_path()).expect("database")
    }

    /// Every word of the three tables, the keys of the titles included.
    fn stored_words(&self) -> String {
        let connection = self.database();
        let mut words = String::new();
        for (table, key) in [
            ("memory_entries", "title_key"),
            ("memory_versions", "''"),
            ("memory_proposals", "''"),
        ] {
            let mut statement = connection
                .prepare(&format!(
                    "SELECT title || '|' || {key} || '|' || text || '|' || source FROM {table}"
                ))
                .expect("statement");
            let rows = statement
                .query_map([], |row| row.get::<_, String>(0))
                .expect("rows");
            for row in rows {
                words.push_str(&row.expect("row"));
                words.push('\n');
            }
        }
        words
    }

    fn holds_value(&self) -> bool {
        self.stored_words()
            .to_lowercase()
            .contains(&VALUE.to_lowercase())
    }
}

#[tokio::test]
async fn a_known_value_is_replaced_before_the_entry_is_kept_or_recorded() {
    let mut fixture = fixture().await;
    assert_eq!(save(&mut fixture.client, NAME, VALUE).await["ok"], true);
    let id = fixture.add(&format!("The key is {VALUE}"), "team").await;
    let read = call(&fixture.caller, "memory.get", &json!({"entry_id": id})).await;
    let entry = &read["result"]["entry"];
    assert_eq!(entry["title"], format!("The key is {PLACEHOLDER}"));
    assert_eq!(entry["text"], format!("Use {PLACEHOLDER} here"));
    assert_eq!(entry["source"], format!("docs/{PLACEHOLDER}.md"));
    let lead = fixture.lead.clone();
    let actions = json!(actions_of(&mut fixture.client, &lead).await).to_string();
    assert!(actions.contains(PLACEHOLDER), "{actions}");
    assert!(!actions.contains(VALUE), "{actions}");
    assert!(!fixture.holds_value());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_value_that_becomes_a_secret_leaves_every_kept_text() {
    let mut fixture = fixture().await;
    let first = fixture.add(&format!("Key {VALUE}"), "team").await;
    // It becomes equal to the first one when the value is replaced.
    fixture.add(&format!("Key {PLACEHOLDER}"), "team").await;
    let mut change = json!({"entry_id": first, "version": 1, "title": format!("Key {VALUE}"),
                            "text": VALUE, "kind": "fact", "source": VALUE});
    call(&fixture.caller, "memory.replace", &change).await;
    for state in ["archived", "rejected", "proposed"] {
        let id = fixture.add(&format!("{state} {VALUE}"), "project").await;
        fixture
            .database()
            .execute(
                "UPDATE memory_entries SET state = ?2 WHERE id = ?1",
                [id.as_str(), state],
            )
            .expect("state");
    }
    fixture
        .database()
        .execute(
            "UPDATE memory_entries SET pinned_at = 1 WHERE id = ?1",
            [&first],
        )
        .expect("pin");
    change["version"] = json!(2);
    change["text"] = json!(format!("proposed {VALUE}"));
    let proposed = call(&fixture.caller, "memory.replace", &change).await;
    assert_eq!(
        proposed["result"]["status"], "waits_for_person",
        "{proposed}"
    );
    assert!(fixture.holds_value());

    // A memory that cannot be changed keeps the secret as it was.
    fixture
        .database()
        .execute_batch(
            "CREATE TRIGGER stop BEFORE UPDATE ON memory_versions \
             BEGIN SELECT RAISE(ABORT, 'the disk is full'); END",
        )
        .expect("trigger");
    let before = fixture.stored_words();
    let refused = save(&mut fixture.client, NAME, VALUE).await;
    assert_eq!(refused["ok"], false, "{refused}");
    assert!(!error_text(&refused).1.contains(VALUE), "{refused}");
    assert_eq!(fixture.stored_words(), before);
    let secrets = ok(&mut fixture.client, "secret.list", json!({})).await;
    assert_eq!(secrets["secrets"], json!([]));
    fixture
        .database()
        .execute_batch("DROP TRIGGER stop")
        .expect("drop");

    assert_eq!(save(&mut fixture.client, NAME, VALUE).await["ok"], true);
    assert!(!fixture.holds_value(), "{}", fixture.stored_words());
    assert_eq!(fixture.found("marker").await, json!([]));
    // A part of a value finds no nearest entries either (0119).
    assert_eq!(fixture.found("marker zebra").await, json!([]));
    let titles: Vec<Value> = fixture
        .found("key")
        .await
        .as_array()
        .expect("entries")
        .iter()
        .map(|entry| entry["title"].clone())
        .collect();
    assert_eq!(titles.len(), 2, "{titles:?}");
    assert!(titles.contains(&json!(format!("Key {PLACEHOLDER}"))));
    assert!(titles.contains(&json!(format!("Key {PLACEHOLDER} 2"))));
    let read = call(&fixture.caller, "memory.get", &json!({"entry_id": first})).await;
    let read = &read["result"];
    assert_eq!(read["entry"]["title"], format!("Key {PLACEHOLDER} 2"));
    assert_eq!(
        read["own_proposals"][0]["text"],
        format!("proposed {PLACEHOLDER}")
    );

    let database = fixture.office.serving.office.config.database_path();
    let log = std::fs::read(database.with_extension("db-wal")).unwrap_or_default();
    // An earlier line of the action record keeps the title that it was written
    // with (0026/A13), so only the words that it never holds are looked for.
    for words in [format!("Use {VALUE} here"), format!("docs/{VALUE}.md")] {
        assert!(!contains(&log, &words), "the write log holds {words:?}");
    }
    fixture.office.serving.stop().await;
}

/// 0101/FR-007: the reason of a removal is a text of an agent like the others.
#[tokio::test]
async fn the_reason_of_a_removal_holds_no_value() {
    const LATER_VALUE: &str = "Later-Value-0101";
    let mut fixture = fixture().await;
    assert_eq!(save(&mut fixture.client, NAME, VALUE).await["ok"], true);
    let id = fixture.add("Port", "team").await;
    let removal = json!({"entry_id": id, "version": 1,
                         "reason": format!("{VALUE} and {LATER_VALUE}")});
    let answer = call(&fixture.caller, "memory.propose_removal", &removal).await;
    assert_eq!(answer["ok"], true, "{answer}");
    let reason_of = |entry: Value| entry["parts"][1]["reason"].clone();
    let entry = json!({"entry_id": id});

    let shown = ok(&mut fixture.client, "memory.entry", entry.clone()).await;
    let expected = format!("{PLACEHOLDER} and {LATER_VALUE}");
    assert_eq!(reason_of(shown), expected);

    let saved = save(&mut fixture.client, "LATER_KEY", LATER_VALUE).await;
    assert_eq!(saved["ok"], true, "{saved}");
    let shown = ok(&mut fixture.client, "memory.entry", entry).await;
    let expected = format!("{PLACEHOLDER} and [secret LATER_KEY]");
    assert_eq!(reason_of(shown), expected);
    let stored: String = fixture
        .database()
        .query_row("SELECT reason FROM memory_proposals", [], |row| row.get(0))
        .expect("reason");
    assert_eq!(stored, expected);
    fixture.office.serving.stop().await;
}

/// A text can hold a value that the office learned only later, when the store
/// of the secrets opened. No search tells how it goes on (0119).
#[tokio::test]
async fn a_search_does_not_tell_a_value_that_a_text_still_holds() {
    let mut fixture = fixture().await;
    let entry = fixture.add("Port", "team").await;
    assert_eq!(save(&mut fixture.client, NAME, VALUE).await["ok"], true);
    fixture
        .database()
        .execute(
            "UPDATE memory_entries SET text = ?2 WHERE id = ?1",
            [&entry, &format!("Token is {VALUE}")],
        )
        .expect("text");
    let right = fixture.found("[secret mark").await;
    let wrong = fixture.found("[secret zzz").await;
    assert_eq!(right, wrong);
    assert_eq!(right.as_array().expect("entries").len(), 1);
    assert_eq!(fixture.found("mark").await, json!([]));
    fixture.office.serving.stop().await;
}
