// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! 0103/FR-009 at protocol level: the model of an `opencode` command reaches
//! the run in the inline configuration, with a fake `opencode` that writes
//! down what it gets.

mod support;

use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};
use support::entries_under;
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, recording_body, wait_for_records};

const VARIABLE: &str = "OPENCODE_CONFIG_CONTENT";
const COMMAND: &str = "opencode --model p/m#high --x";
/// What the fake writes when the variable is not set.
const NOT_SET: &str = "not set";
const SECRET_TEXT: &str = "sk-test-never-shown";

async fn office_with(clis: FakeClis) -> Office {
    let office = Office::open_with(clis).await;
    let records = office.records_path();
    let configurations = records.join("configurations");
    office.clis.add(
        "opencode",
        &format!(
            "printf '%s\\n' \"${{{VARIABLE}-{NOT_SET}}}\" >> {}\n{}",
            configurations.display(),
            recording_body(records, "echo ready")
        ),
    );
    office
}

fn inline_configuration(value: &str) -> Value {
    json!({"env": [{"name": VARIABLE, "value": value}]})
}

/// The arguments before the briefing, which is the last option of a new
/// session.
fn without_briefing(mut arguments: Vec<String>) -> Vec<String> {
    if let Some(at) = arguments.iter().position(|word| word == "--prompt") {
        arguments.truncate(at);
    }
    arguments
}

/// The arguments and the inline configuration of each run so far.
async fn runs(office: &Office, count: usize) -> Vec<(Vec<String>, String)> {
    let records = wait_for_records(office.records_path(), count).await;
    let configurations =
        fs::read_to_string(office.records_path().join("configurations")).expect("configurations");
    let configurations = configurations.lines().map(str::to_owned);
    records
        .into_iter()
        .map(|record| without_briefing(record.arguments))
        .zip(configurations)
        .collect()
}

/// The inline configuration as `opencode` reads it: the last of two equal
/// keys counts.
fn read(configuration: &str) -> Value {
    serde_json::from_str(configuration).expect("a JSON object")
}

async fn start_once(
    office: &Office,
    client: &mut Client,
    command: &str,
    additions: Value,
) -> Value {
    let agent = client
        .create_agent(office, "Ana", command, Some(additions))
        .await;
    let session = client.start(&agent).await;
    client.wait_for_status(&agent, "exited").await;
    session
}

#[tokio::test]
async fn a_start_and_a_continue_get_the_model_in_the_inline_configuration() {
    let office = office_with(FakeClis::new()).await;
    let xdg_folders = office.clis.xdg_folders();
    let watched: Vec<_> = xdg_folders.iter().map(PathBuf::as_path).collect();
    let before = entries_under(&watched);
    let mut client = office.client().await;
    let first = start_once(&office, &mut client, COMMAND, json!({})).await;

    let continued = client
        .ask("session.continue", json!({"session_id": first["id"]}))
        .await;

    assert_eq!(continued["ok"], true, "{continued}");
    let cli_id = first["cli_session_id"].as_str().expect("cli id");
    let runs = runs(&office, 2).await;
    assert_eq!(runs.len(), 2);
    for (arguments, configuration) in runs {
        assert_eq!(arguments, ["--x", "--session", cli_id, "--standalone"]);
        assert_eq!(read(&configuration), json!({"model": "p/m#high"}));
    }
    let agents = client.ask("agent.list", json!({})).await;
    assert_eq!(agents["result"][0]["command"], COMMAND);
    assert_eq!(entries_under(&watched), before);
    office.serving.stop().await;
}

#[tokio::test]
async fn the_configuration_of_the_person_keeps_its_other_parts_and_its_saved_value() {
    let configuration = format!(
        "{{\"model\": \"old/one\", /* mine */ \"provider\": {{\"key\": \"{SECRET_TEXT}\"}},}}"
    );
    let office = office_with(FakeClis::new()).await;
    let mut client = office.client().await;

    let session = start_once(
        &office,
        &mut client,
        COMMAND,
        inline_configuration(&configuration),
    )
    .await;

    let (_, passed) = runs(&office, 1).await.remove(0);
    assert_eq!(
        read(&passed),
        json!({"model": "p/m#high", "provider": {"key": SECRET_TEXT}})
    );
    let agent = json!({"agent_id": session["agent_id"]});
    let saved = client.ask("agent.additions.get", agent.clone()).await;
    assert_eq!(saved["result"]["env"][0]["value"], configuration);
    let actions = client.ask("agent.actions", agent).await;
    assert!(!actions.to_string().contains(SECRET_TEXT), "{actions}");
    office.serving.stop().await;
}

#[tokio::test]
async fn the_configuration_of_the_login_environment_is_kept_too() {
    let clis = FakeClis::new().with_login_variable(VARIABLE, "{\"share\":\"manual\"}");
    let office = office_with(clis).await;
    let mut client = office.client().await;

    start_once(&office, &mut client, COMMAND, json!({})).await;

    let (_, passed) = runs(&office, 1).await.remove(0);
    assert_eq!(
        read(&passed),
        json!({"share": "manual", "model": "p/m#high"})
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_configuration_that_cannot_be_read_starts_nothing_and_names_only_the_variable() {
    let office = office_with(FakeClis::new()).await;
    let mut client = office.client().await;
    let additions = inline_configuration(&format!("not json {SECRET_TEXT}"));
    let agent = client
        .create_agent(&office, "Ana", COMMAND, Some(additions))
        .await;

    client.start(&agent).await;

    assert_eq!(client.status_of(&agent).await, "failed");
    let sessions = client.sessions(&agent).await;
    let reason = sessions[0]["exit_result"].as_str().expect("exit result");
    assert!(reason.contains(VARIABLE), "{reason}");
    assert!(!reason.contains(SECRET_TEXT), "{reason}");
    assert!(!office.records_path().join("configurations").exists());
    office.serving.stop().await;
}

#[tokio::test]
async fn the_option_for_an_own_server_is_passed_once_and_not_beside_a_named_server() {
    for (command, flags, own_server_options) in [
        ("opencode --model p/m --standalone", json!([]), 1),
        ("opencode --model p/m", json!(["--standalone"]), 1),
        (
            "opencode --model p/m --server http://127.0.0.1:1",
            json!([]),
            0,
        ),
        (
            "opencode --model p/m",
            json!(["--server=http://127.0.0.1:1"]),
            0,
        ),
    ] {
        let office = office_with(FakeClis::new()).await;
        let mut client = office.client().await;

        start_once(&office, &mut client, command, json!({"flags": flags})).await;

        let (arguments, configuration) = runs(&office, 1).await.remove(0);
        let passed = arguments
            .iter()
            .filter(|argument| *argument == "--standalone")
            .count();
        assert_eq!(passed, own_server_options, "{arguments:?}");
        assert_eq!(read(&configuration), json!({"model": "p/m"}));
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn a_command_without_a_model_starts_as_before() {
    let office = office_with(FakeClis::new()).await;
    let mut client = office.client().await;

    let session = start_once(&office, &mut client, "opencode --x", json!({})).await;

    let (arguments, configuration) = runs(&office, 1).await.remove(0);
    let cli_id = session["cli_session_id"].as_str().expect("cli id");
    assert_eq!(arguments, ["--x", "--session", cli_id, "--standalone"]);
    assert_eq!(configuration, NOT_SET);
    office.serving.stop().await;
}
