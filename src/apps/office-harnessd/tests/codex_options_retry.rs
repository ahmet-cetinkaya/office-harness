// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0057 D11 at protocol level: a `codex` run that ends with an error right
//! after a start with the status options is started once more without them.
//! Clients see no `failed` frame for the first run, the retried run keeps the
//! start's kind, and a run without the options that lives on keeps "not
//! accepted" for that release. A continue whose briefing key `codex` refuses
//! (0068, Deviation 6) is retried in the same way.

mod support;

use std::time::{Duration, Instant};

use agent_application::common::hook_options_gate::StatusOptionsOffer;
use office_harnessd::bridges::status_options_offer;
use serde_json::{Value, json};
use support::fake_cli::{CliShape, FakeClis};
use support::office_client::{Client, Office, error_text, wait_for};
use support::session_runs::{Run, runs_of};

const CODEX_VERSION: &str = "0.166.0";
const QUIET_PERIOD_MS: u64 = 400;
const CONFIG_OPTION: &str = "-c";
const ERROR_LINE: &str = "Error loading config.toml: invalid hooks";
const BRIEFING_KEY: &str = "developer_instructions";
const BRIEFING_KEY_ERROR: &str =
    "Error: unknown configuration field developer_instructions for -c/--config.";
const BRIEFING_GIVEN: &str = "briefing_given";
const BRIEFING_START: &str = "You are Ana,";
const NOT_ACCEPTED: &str = "codex did not accept the status options";
const OFFICE_ONLY_RETRY: &str = "agent.retry_start is made by the office only";
/// "x" and Enter (byte 13), the line that makes the fake store its session.
const PERSON_LINE: &str = "eA0=";
const EVENT_WAIT: Duration = Duration::from_millis(500);
const RETRY_WINDOW: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(25);

fn option_value() -> String {
    match status_options_offer() {
        StatusOptionsOffer::Value(value) => value,
        StatusOptionsOffer::Unavailable(reason) => {
            panic!("this system offers no status options: {reason}")
        }
    }
}

/// How long the office looks for the session of a start, as in the app. The
/// test types the line that stores it only after it saw the statuses of the
/// retry, which on a slow machine is later than the short window of the other
/// test offices.
const SESSION_LOOKUP: Duration = Duration::from_secs(15);

async fn open_office() -> Office {
    let clis = FakeClis::new()
        .with_cli_version(CODEX_VERSION)
        .with_attribution_timeout(SESSION_LOOKUP);
    Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await
}

/// Waits for the `index`th start of the fake.
async fn run_at(office: &Office, index: usize) -> Run {
    wait_for("the start of the fake", || {
        runs_of(office.records_path()).into_iter().nth(index)
    })
    .await
}

fn has_option(run: &Run) -> bool {
    let value = option_value();
    run.arguments
        .windows(2)
        .any(|pair| pair[0] == CONFIG_OPTION && pair[1] == value)
}

/// The statuses that the agent's frames carried until no frame came for a
/// while.
async fn statuses_seen(client: &mut Client, agent: &str) -> Vec<String> {
    let mut statuses = Vec::new();
    while let Ok(event) = tokio::time::timeout(EVENT_WAIT, client.next_event("agent.status")).await
    {
        if event["agent_id"] == agent {
            statuses.push(event["status"].as_str().unwrap_or_default().to_owned());
        }
    }
    statuses
}

async fn hook_of(client: &mut Client, agent: &str) -> Value {
    let listed = client.ask("agent.list", json!({})).await;
    listed["result"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|entry| entry["id"] == agent)
        .map(|entry| entry["hook"].clone())
        .expect("the agent is listed")
}

/// Types a line, so that the fake stores its session, and waits until the
/// office knows the session's id.
async fn store_session(client: &mut Client, office: &Office, agent: &str) -> String {
    let index = runs_of(office.records_path()).len() - 1;
    // The fake sets up its terminal after it records its arguments, and a
    // line typed before that is dropped. Its input file exists once it is
    // ready, so the line is typed only then.
    wait_for("the fake to be ready for input", || {
        runs_of(office.records_path())
            .get(index)
            .and_then(|current| current.typed.clone())
    })
    .await;
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent, "data": PERSON_LINE}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
    let id = wait_for("the stored id", || {
        runs_of(office.records_path())
            .get(index)
            .and_then(|current| current.cli_session_id.clone())
    })
    .await;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !client
        .sessions(agent)
        .await
        .iter()
        .any(|session| session["cli_session_id"] == id)
    {
        assert!(Instant::now() < deadline, "the office never found {id}");
        tokio::time::sleep(POLL).await;
    }
    id
}

#[tokio::test]
async fn a_new_start_whose_options_codex_refuses_starts_once_more_without_them() {
    for error_line in [Some(ERROR_LINE), None] {
        let office = open_office().await;
        office
            .clis
            .add_codex_refusing_options(office.records_path(), error_line);
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "codex", None).await;

        client.start(&agent).await;
        let first = run_at(&office, 0).await;
        let second = run_at(&office, 1).await;

        assert!(has_option(&first), "{error_line:?}");
        assert!(!has_option(&second), "{error_line:?}");
        let statuses = statuses_seen(&mut client, &agent).await;
        assert!(
            !statuses.iter().any(|status| status == "failed"),
            "{error_line:?}: {statuses:?}"
        );
        assert_eq!(hook_of(&mut client, &agent).await["reason"], NOT_ACCEPTED);
        let sessions = client.sessions(&agent).await;
        assert_eq!(sessions.len(), 2, "{error_line:?}");
        let id = store_session(&mut client, &office, &agent).await;
        let kept = client
            .sessions(&agent)
            .await
            .iter()
            .filter(|session| session["cli_session_id"] == id)
            .count();
        assert_eq!(kept, 1, "the retried run keeps its own session id");
        assert_eq!(runs_of(office.records_path()).len(), 2, "one retry only");
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn a_continue_whose_options_codex_refuses_is_continued_once_more_without_them() {
    let office = open_office().await;
    office
        .clis
        .add_session_cli(CliShape::Codex, office.records_path());
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    run_at(&office, 0).await;
    let id = store_session(&mut client, &office, &agent).await;
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_status(&agent, "stopped").await;
    let session = client.sessions(&agent).await[0]["id"]
        .as_str()
        .expect("session id")
        .to_owned();
    office
        .clis
        .add_codex_refusing_options(office.records_path(), Some(ERROR_LINE));

    let answer = client
        .ask("session.continue", json!({"session_id": session}))
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    let refused = run_at(&office, 1).await;
    let retried = run_at(&office, 2).await;
    assert!(has_option(&refused));
    assert_eq!(retried.arguments, vec!["resume".to_owned(), id]);
    let statuses = statuses_seen(&mut client, &agent).await;
    assert!(
        !statuses.iter().any(|status| status == "failed"),
        "{statuses:?}"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_continue_whose_briefing_key_codex_refuses_is_continued_once_more_and_typed_the_briefing()
{
    let office = open_office().await;
    office
        .clis
        .add_session_cli(CliShape::Codex, office.records_path());
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    run_at(&office, 0).await;
    let id = store_session(&mut client, &office, &agent).await;
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_status(&agent, "stopped").await;
    let session = client.sessions(&agent).await[0]["id"].clone();
    office.clis.add_codex_refusing_key(
        office.records_path(),
        BRIEFING_KEY,
        Some(BRIEFING_KEY_ERROR),
    );

    let answer = client
        .ask("session.continue", json!({"session_id": session}))
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    wait_for("the typed briefing", || {
        runs_of(office.records_path())
            .get(2)
            .is_some_and(|run| run.typed().contains(BRIEFING_START))
            .then_some(())
    })
    .await;
    let runs = runs_of(office.records_path());
    assert_eq!(runs.len(), 3, "one retry only: {runs:?}");
    for run in &runs[1..] {
        assert_eq!(run.arguments[..2], ["resume".to_owned(), id.clone()]);
        assert!(has_option(run), "the status options stay: {run:?}");
    }
    let statuses = statuses_seen(&mut client, &agent).await;
    assert!(
        !statuses.iter().any(|status| status == "failed"),
        "{statuses:?}"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_retried_run_that_lives_on_keeps_the_options_off_that_release() {
    let office = open_office().await;
    office
        .clis
        .add_codex_refusing_options(office.records_path(), Some(ERROR_LINE));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    run_at(&office, 1).await;
    tokio::time::sleep(RETRY_WINDOW + Duration::from_secs(1)).await;
    client.wait_for_given_briefing(&agent).await;
    let entries = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    let given = entries["result"].as_array().expect("entries");
    let given = given
        .iter()
        .filter(|entry| entry["action"] == BRIEFING_GIVEN);
    assert_eq!(given.count(), 1, "one entry for both runs: {entries}");
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_status(&agent, "stopped").await;
    office
        .clis
        .add_session_cli(CliShape::Codex, office.records_path());

    client.start(&agent).await;

    let third = run_at(&office, 2).await;
    assert!(!has_option(&third), "{:?}", third.arguments);
    assert_eq!(hook_of(&mut client, &agent).await["reason"], NOT_ACCEPTED);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_client_cannot_send_the_office_retry() {
    let office = open_office().await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;

    let answer = client
        .ask("agent.retry_start", json!({"agent_id": agent}))
        .await;

    assert_eq!(error_text(&answer), ("invalid", OFFICE_ONLY_RETRY));
    office.serving.stop().await;
}
