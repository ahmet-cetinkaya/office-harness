// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! 0053 T2 at protocol level: the version check of `pi` before a start, and
//! the general fallback, with fake programs named `pi` behind a real socket.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office};

const KEEPS_RUNNING: &str = "echo ready; sleep 30";
const OLDER_REASON: &str = "pi 1.6.0 is older than 1.6.1, so it runs as a general command";
const NO_VERSION_REASON: &str = "pi gave no version, so it runs as a general command";
const TIMED_OUT_REASON: &str =
    "pi did not answer the version check within 5 seconds, so it runs as a general command";
const STARTED_WITHIN: Duration = Duration::from_secs(6);

async fn hook_reason(client: &mut Client, agent: &str) -> Value {
    let listed = client.ask("agent.list", json!({})).await;
    listed["result"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|entry| entry["id"] == agent)
        .map(|entry| entry["hook"]["reason"].clone())
        .expect("the agent is listed")
}

fn process_runs(pid: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", pid])
        .status()
        .is_ok_and(|status| status.success())
}

#[tokio::test]
async fn a_pi_at_the_minimum_version_or_newer_starts_without_a_fallback_reason() {
    for version in ["1.6.1", "1.9.1"] {
        let office = Office::open_with(FakeClis::new().with_cli_version(version)).await;
        office.clis.add("pi", KEEPS_RUNNING);
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "pi", None).await;

        client.start(&agent).await;

        assert_ne!(client.status_of(&agent).await, "failed", "{version}");
        let reason = hook_reason(&mut client, &agent).await;
        assert!(
            ![OLDER_REASON, NO_VERSION_REASON, TIMED_OUT_REASON]
                .iter()
                .any(|fallback| reason == *fallback),
            "{version}: {reason}"
        );
    }
}

#[tokio::test]
async fn an_older_pi_runs_as_a_general_command_and_the_details_say_why() {
    let office = Office::open_with(FakeClis::new().with_cli_version("1.6.0")).await;
    office.clis.add("pi", KEEPS_RUNNING);
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "pi", None).await;

    client.start(&agent).await;

    assert_ne!(client.status_of(&agent).await, "failed");
    assert_eq!(hook_reason(&mut client, &agent).await, OLDER_REASON);
}

#[tokio::test]
async fn a_pi_that_gives_no_version_runs_as_a_general_command_and_the_details_say_why() {
    let office = Office::open().await;
    office.clis.add_raw(
        "pi",
        &format!("if [ \"$1\" = '--version' ]; then exit 0; fi\n{KEEPS_RUNNING}"),
    );
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "pi", None).await;

    client.start(&agent).await;

    assert_ne!(client.status_of(&agent).await, "failed");
    assert_eq!(hook_reason(&mut client, &agent).await, NO_VERSION_REASON);
}

/// A `pi` whose version check sleeps 30 s with a child process.
fn add_slow_pi(office: &Office) -> String {
    let records = office.records_path().display().to_string();
    office.clis.add_raw(
        "pi",
        &format!(
            "if [ \"$1\" = '--version' ]; then sleep 30 & echo $! > {records}/version-child; wait; fi\n{KEEPS_RUNNING}"
        ),
    );
    records
}

#[tokio::test]
async fn a_pi_that_does_not_answer_in_time_runs_as_a_general_command_and_leaves_no_process() {
    let office = Office::open().await;
    let records = add_slow_pi(&office);
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "pi", None).await;

    let began = Instant::now();
    client.start(&agent).await;

    assert!(began.elapsed() < STARTED_WITHIN, "{:?}", began.elapsed());
    assert_ne!(client.status_of(&agent).await, "failed");
    assert_eq!(hook_reason(&mut client, &agent).await, TIMED_OUT_REASON);
    let child = std::fs::read_to_string(Path::new(&records).join("version-child"))
        .expect("pid")
        .trim()
        .to_owned();
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(
        !process_runs(&child),
        "the version check's child {child} still runs"
    );
}

#[tokio::test]
async fn a_slow_pi_version_check_holds_no_status_change_of_another_agent() {
    let office = Office::open().await;
    add_slow_pi(&office);
    office.clis.add("worker", KEEPS_RUNNING);
    let mut client = office.client().await;
    let mut other_client = office.client().await;
    let worker = client.create_agent(&office, "Bo", "worker", None).await;
    client.start(&worker).await;
    let agent = client.create_agent(&office, "Ana", "pi", None).await;

    let start = client.send("agent.start", json!({"agent_id": agent})).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let stop_began = Instant::now();
    let stopped = other_client
        .ask("agent.stop", json!({"agent_id": worker}))
        .await;

    assert_eq!(stopped["ok"], true, "{stopped}");
    assert!(
        stop_began.elapsed() < Duration::from_secs(1),
        "{:?}",
        stop_began.elapsed()
    );
    let answer = client.answer_of(start).await;
    assert_eq!(answer["ok"], true, "{answer}");
}
