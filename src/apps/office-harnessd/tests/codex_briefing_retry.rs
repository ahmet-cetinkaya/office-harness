// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A `codex` that no longer takes the briefing key on its command line (0068
//! Deviation 6), at protocol level: the start that it refuses is started once
//! more without the key, and the briefing is typed.

mod support;

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, wait_for};

/// A release that gets the status options, and one that is too new for them.
const CHECKED_VERSION: &str = "0.166.0";
const UNCHECKED_VERSION: &str = "0.999.0";
const QUIET_PERIOD_MS: u64 = 400;
const BRIEFING_KEY: &str = "developer_instructions=";
const STATUS_KEY: &str = "hooks=";
const BRIEFING_START: &str = "You are Ana,";
const KEY_REFUSED: &str = "Error: unknown configuration field `developer_instructions` for \
                           -c/--config. Use a dedicated flag or set the key in config.toml.";
const OTHER_ERROR: &str = "Error loading config.toml: invalid model";
const REFUSAL_REASON: &str = "codex did not accept the start instructions";
/// Long enough for a second start that must not come.
const NO_RETRY_SPAN: Duration = Duration::from_secs(1);

/// A fake `codex` that ends with `error_line` when it gets the briefing key.
/// Each start adds one line with its arguments to `starts`, and what is typed
/// goes to `typed`.
fn codex_refusing_the_briefing(records: &Path, error_line: &str) -> String {
    let folder = records.display();
    format!(
        "if [ \"$1 $2\" = 'features list' ]; then exit 0; fi\n\
         echo \"$*\" >> {folder}/starts\n\
         case \"$*\" in *{BRIEFING_KEY}*) printf '%s\\n' '{error_line}'; exit 1;; esac\n\
         echo ready\nstty raw echo\ncat >> {folder}/typed"
    )
}

/// As [`codex_refusing_the_briefing`], and its version answer waits for the
/// file `release` once a start was made, so the retry waits in its check.
/// The file `held` shows that it does.
fn codex_holding_the_retry(records: &Path) -> String {
    let folder = records.display();
    let run = codex_refusing_the_briefing(records, KEY_REFUSED);
    format!(
        "if [ \"$1 $2\" = 'login status' ]; then exit 0; fi\n\
         if [ \"$1\" = --version ]; then\n\
         if [ -e {folder}/starts ]; then\n\
         : > {folder}/held\n\
         until [ -e {folder}/release ]; do sleep 0.05; done\n\
         fi\n\
         echo 'codex-cli {CHECKED_VERSION}'; exit 0\n\
         fi\n\
         {run}"
    )
}

fn starts(office: &Office) -> Vec<String> {
    fs::read_to_string(office.records_path().join("starts"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

async fn open_office(version: &str, error_line: &str) -> (Office, Client, String) {
    let clis = FakeClis::new().with_cli_version(version);
    let office = Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await;
    office.clis.add(
        "codex",
        &codex_refusing_the_briefing(office.records_path(), error_line),
    );
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    (office, client, agent)
}

async fn briefing_of(client: &mut Client, agent: &str) -> Value {
    client
        .ask("agent.briefing.get", json!({"agent_id": agent}))
        .await["result"]
        .clone()
}

async fn wait_for_typed_briefing(office: &Office) {
    let typed = office.records_path().join("typed");
    wait_for("the typed briefing", || {
        fs::read_to_string(&typed)
            .is_ok_and(|text| text.contains(BRIEFING_START))
            .then_some(())
    })
    .await;
}

#[tokio::test]
async fn a_start_whose_briefing_key_codex_refuses_starts_once_more_and_types_the_briefing() {
    for (version, has_status_options) in [(CHECKED_VERSION, true), (UNCHECKED_VERSION, false)] {
        let (office, mut client, agent) = open_office(version, KEY_REFUSED).await;

        client.start(&agent).await;
        wait_for_typed_briefing(&office).await;

        let starts = starts(&office);
        assert_eq!(starts.len(), 2, "{version}: {starts:?}");
        assert!(starts[0].contains(BRIEFING_KEY), "{version}: {starts:?}");
        assert!(!starts[1].contains(BRIEFING_KEY), "{version}: {starts:?}");
        for start in &starts {
            assert_eq!(
                start.contains(STATUS_KEY),
                has_status_options,
                "{version}: the refused key says nothing about the status options"
            );
        }
        client.wait_for_status(&agent, "waiting_for_input").await;
        let briefing = briefing_of(&mut client, &agent).await;
        assert_eq!(briefing["way"], "typed", "{version}: {briefing}");
        assert_eq!(briefing["reason"], REFUSAL_REASON, "{version}");
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn the_next_start_of_the_agent_does_not_try_the_refused_key_again() {
    let (office, mut client, agent) = open_office(UNCHECKED_VERSION, KEY_REFUSED).await;
    client.start(&agent).await;
    wait_for_typed_briefing(&office).await;
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_status(&agent, "stopped").await;

    client.start(&agent).await;

    client.wait_for_status(&agent, "waiting_for_input").await;
    let starts = starts(&office);
    assert_eq!(starts.len(), 3, "{starts:?}");
    assert!(!starts[2].contains(BRIEFING_KEY), "{starts:?}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_stop_while_the_retry_waits_ends_the_agent_and_nothing_starts_again() {
    let (office, mut client, agent) = open_office(CHECKED_VERSION, KEY_REFUSED).await;
    let records = office.records_path().to_path_buf();
    office
        .clis
        .add_raw("codex", &codex_holding_the_retry(&records));
    client.start(&agent).await;
    wait_for("the waiting retry", || {
        records.join("held").exists().then_some(())
    })
    .await;

    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;

    assert_eq!(stopped["ok"], true, "{stopped}");
    fs::write(records.join("release"), "").expect("release");
    tokio::time::sleep(NO_RETRY_SPAN).await;
    assert_eq!(starts(&office).len(), 1, "{:?}", starts(&office));
    assert_eq!(client.status_of(&agent).await, "stopped");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_early_end_that_does_not_name_the_briefing_key_is_not_started_again() {
    let (office, mut client, agent) = open_office(UNCHECKED_VERSION, OTHER_ERROR).await;

    client.start(&agent).await;

    client.wait_for_status(&agent, "failed").await;
    tokio::time::sleep(NO_RETRY_SPAN).await;
    assert_eq!(starts(&office).len(), 1);
    office.serving.stop().await;
}
