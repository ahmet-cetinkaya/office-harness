// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A stored secret value does not stay in a briefing text (0096) through a
//! real server: the CEO guide, a system prompt, and a persona are stored with
//! `[secret NAME]`, at the save of the text and at each change of a secret.

mod support;

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use office_harnessd::server::ServerOptions;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use tokio::time::timeout;

use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::{contains, data_folder_bytes, running_agent, save};

const NAME: &str = "API_KEY";
const VALUE: &str = "old-marker-value-0096";
const NEW_VALUE: &str = "new-marker-value-0096";
const PLACEHOLDER: &str = "[secret API_KEY]";
const LOCKED: &str = "the secret store is locked: the key file is missing";

fn text_with_value() -> String {
    format!("Call the service with {VALUE} first.")
}

fn replaced_text() -> String {
    format!("Call the service with {PLACEHOLDER} first.")
}

async fn kept(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

async fn expert(client: &mut Client, office: &Office, name: &str) -> String {
    let agent_id = client.create_agent(office, name, "claude", None).await;
    kept(
        client,
        "agent.expert_mode.set",
        json!({"agent_id": agent_id, "is_on": true}),
    )
    .await;
    agent_id
}

fn database(office: &Office) -> Connection {
    Connection::open(office.serving.office.config.database_path()).expect("database")
}

/// Every stored briefing text, archived agents included.
fn stored_texts(office: &Office) -> Vec<String> {
    let connection = database(office);
    let mut statement = connection
        .prepare(
            "SELECT text FROM agent_ceo_guide \
             UNION ALL SELECT persona FROM agent_agents WHERE persona IS NOT NULL \
             UNION ALL SELECT system_prompt FROM agent_agents WHERE system_prompt IS NOT NULL",
        )
        .expect("statement");
    statement
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

/// Writes `text` into the three places as an earlier version left it.
fn store_as_before(database_path: &Path, agent_ids: &[&str], text: &str) {
    let connection = Connection::open(database_path).expect("database");
    connection
        .execute(
            "INSERT INTO agent_ceo_guide (id, text, default_version, saved_at) \
             VALUES (1, ?1, 1, 1) ON CONFLICT (id) DO UPDATE SET text = ?1",
            [text],
        )
        .expect("guide");
    for agent_id in agent_ids {
        connection
            .execute(
                "UPDATE agent_agents SET persona = ?2, system_prompt = ?2 WHERE id = ?1",
                params![agent_id, text],
            )
            .expect("agent");
    }
}

fn assert_all_replaced(office: &Office, count: usize) {
    let texts = stored_texts(office);
    assert_eq!(texts.len(), count, "{texts:?}");
    for text in texts {
        assert_eq!(text, replaced_text());
    }
}

fn recorded_details(office: &Office) -> String {
    let connection = database(office);
    let mut statement = connection
        .prepare("SELECT coalesce(detail, '') FROM audit_actions ORDER BY id")
        .expect("statement");
    let details: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    details.join("\n")
}

/// Saves the text with the value in each of the four ways and checks each
/// answer (SC-001). The two agents come back.
async fn saved_in_four_ways(client: &mut Client, office: &Office) -> (String, String) {
    let agent_id = expert(client, office, "Ana").await;
    let guide = kept(client, "ceo_guide.save", json!({"text": text_with_value()})).await;
    assert_eq!(guide["text"], replaced_text());
    let prompt = kept(
        client,
        "agent.system_prompt.set",
        json!({"agent_id": agent_id, "text": text_with_value()}),
    )
    .await;
    assert!(!prompt.to_string().contains(VALUE), "{prompt}");
    let persona = kept(
        client,
        "agent.persona.set",
        json!({"agent_id": agent_id, "persona": text_with_value()}),
    )
    .await;
    assert!(!persona.to_string().contains(VALUE), "{persona}");
    let created = kept(
        client,
        "agent.create",
        json!({
            "name": "Ben",
            "command": "claude",
            "working_folder": office.work_path(),
            "persona": text_with_value(),
        }),
    )
    .await;
    assert!(!created.to_string().contains(VALUE), "{created}");
    let second_id = created["id"].as_str().expect("id").to_owned();
    (agent_id, second_id)
}

#[tokio::test]
async fn a_save_stores_the_placeholder_and_the_old_value_never_comes_back() {
    for change in ["replace", "delete"] {
        let office = Office::open().await;
        let mut client = office.client().await;
        assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);
        let (agent_id, _) = saved_in_four_ways(&mut client, &office).await;
        assert_all_replaced(&office, 4);

        if change == "replace" {
            assert_eq!(save(&mut client, NAME, NEW_VALUE).await["ok"], true);
        } else {
            kept(&mut client, "secret.delete", json!({"name": NAME})).await;
        }

        let id = json!({"agent_id": agent_id});
        let shown = [
            kept(&mut client, "ceo_guide.get", json!({})).await,
            kept(&mut client, "agent.system_prompt.get", id.clone()).await,
            kept(&mut client, "agent.list", json!({})).await,
            kept(&mut client, "agent.system_prompt.restore", id.clone()).await,
            kept(
                &mut client,
                "agent.persona.set",
                json!({"agent_id": agent_id, "persona": null}),
            )
            .await,
            kept(&mut client, "ceo_guide.reset", json!({})).await,
        ];
        for answer in shown {
            assert!(!answer.to_string().contains(VALUE), "{change}: {answer}");
        }
        let details = recorded_details(&office);
        assert!(details.contains(PLACEHOLDER), "{details}");
        assert!(!details.contains(VALUE), "{change}: {details}");
        let bytes = data_folder_bytes(&office.serving.office.config.data_folder);
        assert!(!contains(&bytes, VALUE), "{change}: a file holds the value");
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn each_change_of_a_secret_replaces_the_value_in_the_texts_stored_before() {
    for change in ["save", "replace", "delete", "reset"] {
        let office = Office::open().await;
        let mut client = office.client().await;
        let stopped = expert(&mut client, &office, "Ana").await;
        let archived = expert(&mut client, &office, "Ben").await;
        let answer = client.archive(&archived).await;
        assert_eq!(answer["ok"], true, "{answer}");
        let (running, _) = running_agent(&office, &mut client, "worker").await;
        if change != "save" {
            assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);
        }
        store_as_before(
            &office.serving.office.config.database_path(),
            &[&stopped, &archived, &running],
            &text_with_value(),
        );

        match change {
            "save" => assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true),
            "replace" => assert_eq!(save(&mut client, NAME, NEW_VALUE).await["ok"], true),
            "delete" => {
                kept(&mut client, "secret.delete", json!({"name": NAME})).await;
            }
            _ => {
                kept(&mut client, "secret.reset", json!({"confirm_count": 1})).await;
            }
        }

        assert_all_replaced(&office, 7);
        let details = recorded_details(&office);
        assert!(details.contains("7 texts changed"), "{change}: {details}");
        assert!(!details.contains(VALUE), "{change}");
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn a_locked_store_refuses_a_delete_and_takes_it_after_the_unlock() {
    let office = Office::open().await;
    let mut client = office.client().await;
    assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);
    let key = office.serving.office.config.secret_key_path();
    let away = key.with_extension("away");
    fs::rename(&key, &away).expect("lock");

    let refused = client.ask("secret.delete", json!({"name": NAME})).await;

    assert_eq!(error_text(&refused).0, "refused", "{refused}");
    assert!(
        error_text(&refused)
            .1
            .starts_with("the secret store is locked"),
        "{refused} is not {LOCKED}"
    );
    let listed = kept(&mut client, "secret.list", json!({})).await;
    assert_eq!(listed["secrets"].as_array().expect("secrets").len(), 1);

    fs::rename(&away, &key).expect("unlock");
    kept(&mut client, "secret.delete", json!({"name": NAME})).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_store_that_opens_after_a_locked_start_counts_at_the_first_save() {
    let office = Office::open().await;
    let mut client = office.client().await;
    assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);
    drop(client);
    let key = office.serving.office.config.secret_key_path();
    let away = key.with_extension("away");
    let office = Box::pin(office.restart_editing(
        Leave::Normally,
        ServerOptions::default(),
        |_| fs::rename(&key, &away).expect("lock"),
    ))
    .await;
    let mut client = office.client().await;
    fs::rename(&away, &key).expect("unlock");

    saved_in_four_ways(&mut client, &office).await;

    assert_all_replaced(&office, 4);
    office.serving.stop().await;
}

/// Every stored line of the action record, without its words.
fn record_lines(office: &Office) -> Vec<(i64, String, i64)> {
    let connection = database(office);
    let mut statement = connection
        .prepare("SELECT id, action, at FROM audit_actions ORDER BY id")
        .expect("statement");
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

#[tokio::test]
async fn a_saved_secret_leaves_the_lines_of_the_record_written_before_it() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent_id = expert(&mut client, &office, "Ana").await;
    database(&office)
        .execute(
            "INSERT INTO audit_actions (actor, target_agent_id, action, result, at, detail) \
             VALUES ('user', ?1, 'directive', ?2, 5, ?2), ('office', NULL, 'hold', 'ok', 6, ?2)",
            params![agent_id, text_with_value()],
        )
        .expect("earlier lines");
    let earlier = record_lines(&office);

    assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);

    let mut later = record_lines(&office);
    let (_, change, _) = later.pop().expect("the change of the secret");
    assert_eq!(change, "secret_change");
    assert_eq!(later, earlier);
    let details = recorded_details(&office);
    assert_eq!(details.matches(&replaced_text()).count(), 2, "{details}");
    assert!(details.contains("2 texts changed"), "{details}");
    let bytes = data_folder_bytes(&office.serving.office.config.data_folder);
    assert!(!contains(&bytes, VALUE));
    office.serving.stop().await;
}

/// The result that the action record shows for the last change of a secret.
fn last_secret_change_result(office: &Office) -> String {
    database(office)
        .query_row(
            "SELECT result FROM audit_actions WHERE action = 'secret_change' \
             ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .expect("a recorded change")
}

/// Makes each write of a secret fail, as a full disk does.
const FAILING_SECRETS: &str = "\
    CREATE TRIGGER no_insert BEFORE INSERT ON secret_secrets \
    BEGIN SELECT RAISE(ABORT, 'the disk is full'); END; \
    CREATE TRIGGER no_delete BEFORE DELETE ON secret_secrets \
    BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;";
const WORKING_SECRETS: &str = "DROP TRIGGER no_insert; DROP TRIGGER no_delete;";

fn run_sql(office: &Office, statements: &str) {
    database(office)
        .execute_batch(statements)
        .expect("statements");
}

/// The state after the failure is also the one that a stop of the office
/// between the two steps leaves, so the repeat shows the way out of both.
#[tokio::test]
async fn a_secret_that_fails_after_the_texts_changed_is_told_and_the_repeat_ends_well() {
    for change in ["save", "delete"] {
        let office = Office::open().await;
        let mut client = office.client().await;
        let (agent_id, _) = running_agent(&office, &mut client, "claude").await;
        let id = json!({"agent_id": agent_id});
        let persona = json!({"agent_id": agent_id, "persona": text_with_value()});
        kept(&mut client, "agent.persona.set", persona).await;
        let request = if change == "delete" {
            assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);
            let database_path = office.serving.office.config.database_path();
            store_as_before(&database_path, &[&agent_id], &text_with_value());
            ("secret.delete", json!({"name": NAME}))
        } else {
            ("secret.set", json!({"name": NAME, "value": VALUE}))
        };
        run_sql(&office, FAILING_SECRETS);

        let sent = client.send(request.0, request.1.clone()).await;
        while client.next_event("secret.changed").await["cause"] != "store" {}
        let failed = client.answer_of(sent).await;

        let message = error_text(&failed).1.to_owned();
        assert!(
            message.contains("texts changed, but the secret was not"),
            "{failed}"
        );
        assert!(!message.contains(VALUE));
        let recorded = last_secret_change_result(&office);
        assert!(
            recorded.contains(&format!("{change} {NAME} failed: {message}")),
            "{recorded}"
        );
        assert!(
            stored_texts(&office)
                .iter()
                .all(|text| *text == replaced_text())
        );
        let briefing = kept(&mut client, "agent.briefing.get", id).await;
        assert!(briefing.to_string().contains(PLACEHOLDER), "{briefing}");

        run_sql(&office, WORKING_SECRETS);
        kept(&mut client, request.0, request.1).await;
        office.serving.stop().await;
    }
}

/// The CLI starts with these, so a placeholder there would break it
/// (0096/PB-2).
#[tokio::test]
async fn the_start_settings_of_an_agent_stay_as_typed() {
    let office = Office::open().await;
    let mut client = office.client().await;
    assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);
    let additions = json!({
        "flags": [format!("--key={VALUE}")],
        "env": [{"name": "SERVICE_KEY", "value": VALUE}],
        "startup_prompt": text_with_value(),
    });
    let command = format!("claude --token {VALUE}");
    client
        .create_agent(&office, "Ana", &command, Some(additions.clone()))
        .await;

    assert_eq!(save(&mut client, NAME, NEW_VALUE).await["ok"], true);

    let stored: (String, String) = database(&office)
        .query_row(
            "SELECT command, additions FROM agent_agents \
             JOIN agent_office_additions ON agent_office_additions.agent_id = agent_agents.id",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("start settings");
    assert_eq!(stored.0, command);
    assert_eq!(stored.1.matches(VALUE).count(), 3, "{}", stored.1);
    office.serving.stop().await;
}

/// An OS keyring can wait for the person to unlock it. A named pipe in place
/// of the key file waits in the same way until somebody writes the key.
#[tokio::test]
async fn no_text_and_no_new_agent_waits_while_the_store_key_waits_for_the_person() {
    const LONGEST_WAIT: Duration = Duration::from_secs(20);
    for change in ["save", "delete", "reset"] {
        let office = Office::open().await;
        let mut client = office.client().await;
        assert_eq!(save(&mut client, NAME, VALUE).await["ok"], true);
        let key_path = office.serving.office.config.secret_key_path();
        let key = fs::read(&key_path).expect("key");
        fs::remove_file(&key_path).expect("remove the key file");
        let made = Command::new("mkfifo").arg(&key_path).status();
        assert!(made.expect("mkfifo").success());
        let (kind, fields) = match change {
            "save" => ("secret.set", json!({"name": NAME, "value": NEW_VALUE})),
            "delete" => ("secret.delete", json!({"name": NAME})),
            _ => ("secret.reset", json!({"confirm_count": 1})),
        };
        let waiting = client.send(kind, fields).await;
        // Opening the pipe for writing succeeds once the server reads it.
        let pipe_path = key_path.clone();
        let (sender, receiver) = tokio::sync::oneshot::channel();
        tokio::task::spawn_blocking(move || {
            let _ = sender.send(fs::OpenOptions::new().write(true).open(pipe_path));
        });
        let mut pipe = timeout(LONGEST_WAIT, receiver)
            .await
            .expect("the request reads the key")
            .expect("answer")
            .expect("pipe");

        let mut other = office.client().await;
        timeout(LONGEST_WAIT, saved_in_four_ways(&mut other, &office))
            .await
            .expect("the texts and the create do not wait");
        assert_all_replaced(&office, 4);

        // The key is written once: a second question would wait for ever.
        pipe.write_all(&key).expect("key");
        drop(pipe);
        let answer = timeout(LONGEST_WAIT, client.answer_of(waiting))
            .await
            .expect("the person is asked once");
        assert_eq!(answer["ok"], true, "{change}: {answer}");
        assert_all_replaced(&office, 4);
        fs::remove_file(&key_path).ok();
        office.serving.stop().await;
    }
}
