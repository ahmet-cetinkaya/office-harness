// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! 0057 T3 at protocol level: the check before a `codex` start gets the
//! status options, with fake programs named `codex` behind a real socket.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::office_client::{Client, Office};

const KEEPS_RUNNING: &str = "echo ready; sleep 30";
const OLDER_REASON: &str = "codex 0.165.9 is older than 0.166.0, so it runs without status hooks";
const NEWER_REASON: &str = "codex 0.177.5 is newer than the versions the office has checked, so it \
     runs without status hooks";
const NO_VERSION_REASON: &str = "codex gave no version, so it runs without status hooks";
const NOT_ACCEPTED_REASON: &str = "codex did not accept the status options";
const TIMED_OUT_REASON: &str = "codex did not answer the status check within 5 seconds";
const UNSAFE_REASON: &str = "the status options cannot be passed to this command safely";
const STARTED_WITHIN: Duration = Duration::from_secs(6);

/// A `codex` that answers the sign-in status command as signed in, answers
/// `--version` and `features list` with the given bodies, records each
/// question in `runs`, and keeps running as a session.
fn codex_script(records: &str, version_body: &str, features_body: &str) -> String {
    format!(
        "case \"$1 $2\" in 'login status') exit 0;; esac\n\
         if [ \"$1\" = '--version' ]; then echo version >> {records}/runs; {version_body}; exit 0; fi\n\
         if [ \"$1 $2\" = 'features list' ]; then echo features >> {records}/runs; {features_body}; exit 0; fi\n\
         {KEEPS_RUNNING}"
    )
}

/// Adds a fake program and forgets what writing it recorded: the helper that
/// writes a fake starts it once with `--version` and kills it at once, and
/// whether the script got as far as recording that question before the kill
/// is a race, so a test must not count it as a question of the office.
fn add_recording_codex(office: &Office, name: &str, script: &str) {
    office.clis.add_raw(name, script);
    for file in ["runs", "child"] {
        let _ = std::fs::remove_file(office.records_path().join(file));
    }
}

fn add_codex(office: &Office, name: &str, version: &str, features_exit: u32) {
    let records = office.records_path().display().to_string();
    add_recording_codex(
        office,
        name,
        &codex_script(
            &records,
            &format!("echo 'codex-cli {version}'"),
            // Only the question with the options fails: the same question
            // without them passes, so the options are the cause.
            &format!("[ \"$#\" -gt 2 ] && exit {features_exit}"),
        ),
    );
}

fn runs_of(office: &Office) -> Vec<String> {
    std::fs::read_to_string(office.records_path().join("runs"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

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

async fn started_reason(office: &Office, command: &str) -> Value {
    let mut client = office.client().await;
    let agent = client.create_agent(office, "Ana", command, None).await;
    client.start(&agent).await;
    assert_ne!(client.status_of(&agent).await, "failed");
    hook_reason(&mut client, &agent).await
}

#[tokio::test]
async fn a_version_outside_the_checked_range_gives_its_reason_and_no_second_question() {
    for (version, reason) in [("0.165.9", OLDER_REASON), ("0.177.5", NEWER_REASON)] {
        let office = Office::open().await;
        add_codex(&office, "codex", version, 0);

        assert_eq!(started_reason(&office, "codex").await, reason);
        assert_eq!(runs_of(&office), ["version"], "{version}");
    }
}

#[tokio::test]
async fn a_codex_that_gives_no_version_gives_its_reason() {
    let office = Office::open().await;
    let records = office.records_path().display().to_string();
    add_recording_codex(&office, "codex", &codex_script(&records, "true", "exit 0"));

    assert_eq!(started_reason(&office, "codex").await, NO_VERSION_REASON);
}

#[tokio::test]
async fn a_codex_that_rejects_the_options_gives_its_reason() {
    let office = Office::open().await;
    add_codex(&office, "codex", "0.166.0", 1);

    assert_eq!(started_reason(&office, "codex").await, NOT_ACCEPTED_REASON);
}

#[tokio::test]
async fn the_verdict_is_kept_so_a_second_start_asks_only_the_version() {
    let office = Office::open().await;
    add_codex(&office, "codex", "0.166.0", 1);
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    client.ask("agent.stop", json!({"agent_id": agent})).await;

    client.start(&agent).await;

    assert_eq!(
        runs_of(&office),
        ["version", "features", "features", "version"],
        "the first start asked with and without the options, the second only the version"
    );
    assert_eq!(hook_reason(&mut client, &agent).await, NOT_ACCEPTED_REASON);
}

/// A `codex` whose `question` sleeps 30 s with a child process that is
/// recorded in `child`.
fn add_slow_codex(office: &Office, question: &str) -> String {
    let records = office.records_path().display().to_string();
    let slow = format!("sleep 30 & echo $! > {records}/child; wait");
    let (version_body, features_body) = if question == "--version" {
        (slow.as_str(), "true")
    } else {
        ("echo 'codex-cli 0.166.0'", slow.as_str())
    };
    add_recording_codex(
        office,
        "codex",
        &codex_script(&records, version_body, features_body),
    );
    records
}

#[tokio::test]
async fn a_slow_question_gives_the_time_out_reason_within_six_seconds_and_leaves_no_process() {
    for question in ["--version", "features"] {
        let office = Office::open().await;
        let records = add_slow_codex(&office, question);
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "codex", None).await;

        let began = Instant::now();
        client.start(&agent).await;

        assert!(
            began.elapsed() < STARTED_WITHIN,
            "{question}: {:?}",
            began.elapsed()
        );
        assert_ne!(client.status_of(&agent).await, "failed");
        assert_eq!(hook_reason(&mut client, &agent).await, TIMED_OUT_REASON);
        let child = std::fs::read_to_string(Path::new(&records).join("child"))
            .expect("pid")
            .trim()
            .to_owned();
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(
            !process_runs(&child),
            "{question}: the check's child {child} still runs"
        );
    }
}

#[tokio::test]
async fn a_batch_script_gets_the_unsafe_reason_and_nothing_is_spawned_for_the_options() {
    let office = Office::open().await;
    add_codex(&office, "codex.cmd", "0.166.0", 0);

    assert_eq!(started_reason(&office, "codex.cmd").await, UNSAFE_REASON);
    assert_eq!(runs_of(&office), ["version"]);
}

#[tokio::test]
async fn a_slow_check_holds_no_status_change_of_another_agent() {
    let office = Office::open().await;
    add_slow_codex(&office, "--version");
    office.clis.add("worker", KEEPS_RUNNING);
    let mut client = office.client().await;
    let mut other_client = office.client().await;
    let worker = client.create_agent(&office, "Bo", "worker", None).await;
    client.start(&worker).await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;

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
