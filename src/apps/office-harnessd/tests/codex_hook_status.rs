// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0057 T7 with a fake `codex` that runs the office's status hooks as
//! `codex` does: the command of each event comes from the office's `-c`
//! value, runs through `sh -c` with the event's JSON on standard input, and
//! starts the real office program's `hook-report`. So the option text, the
//! sender, the report route, and the status machine are exercised together.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office};

const CODEX_VERSION: &str = "0.166.0";
const QUIET_PERIOD_MS: u64 = 400;
/// Longer than the check after a hook that reports nothing, so the stalled
/// turn rule of the quiet period cannot end the turn during it.
const LONG_QUIET_PERIOD_MS: u64 = 3_000;
const OFFICE_PROGRAM: &str = env!("CARGO_BIN_EXE_office-harnessd");
const REPORT_LIMIT: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(25);
const WORK_WITHOUT_REPORT: &str = "work without a report";

async fn running_codex() -> (Office, Client, String) {
    running_codex_with_quiet_period(QUIET_PERIOD_MS).await
}

async fn running_codex_with_quiet_period(quiet_period_ms: u64) -> (Office, Client, String) {
    let clis = FakeClis::new().with_cli_version(CODEX_VERSION);
    let office = Office::open_with_quiet_period(clis, quiet_period_ms).await;
    office
        .clis
        .add_codex_running_hooks(Path::new(OFFICE_PROGRAM));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    (office, client, agent)
}

/// Types the key of one event into the fake, which runs that event's hook.
async fn run_hook(client: &mut Client, agent: &str, key: &str) {
    let data = STANDARD.encode(format!("{key}\r"));
    let typed = client
        .ask("terminal.input", json!({"agent_id": agent, "data": data}))
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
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

/// Waits until the agent's status and hook state pass `check`.
async fn wait_until(
    client: &mut Client,
    agent: &str,
    what: &str,
    check: impl Fn(&str, &Value) -> bool,
) {
    let deadline = Instant::now() + REPORT_LIMIT;
    loop {
        let status = client.status_of(agent).await;
        let hook = hook_of(client, agent).await;
        if check(&status, &hook) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "{what} within {REPORT_LIMIT:?}: {status} {hook}"
        );
        tokio::time::sleep(POLL).await;
    }
}

#[tokio::test]
async fn the_hooks_of_the_option_report_a_turn_through_the_office_program() {
    let (office, mut client, agent) = running_codex().await;

    run_hook(&mut client, &agent, "u").await;
    wait_until(&mut client, &agent, "working and exact", |status, hook| {
        status == "working" && hook["source"] == "exact"
    })
    .await;
    run_hook(&mut client, &agent, "s").await;

    wait_until(&mut client, &agent, "waiting and exact", |status, hook| {
        status == "waiting_for_input" && hook["source"] == "exact"
    })
    .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_helper_permission_ask_opens_an_ask_and_a_tool_use_ends_it() {
    let (office, mut client, agent) = running_codex().await;
    run_hook(&mut client, &agent, "u").await;
    wait_until(&mut client, &agent, "working", |status, _| {
        status == "working"
    })
    .await;

    run_hook(&mut client, &agent, "h").await;
    wait_until(&mut client, &agent, "an open ask", |_, hook| {
        hook["ask_open"] == true
    })
    .await;
    run_hook(&mut client, &agent, "t").await;

    wait_until(
        &mut client,
        &agent,
        "working with no ask",
        |status, hook| status == "working" && hook["ask_open"] == false,
    )
    .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn an_interrupt_ends_the_turn() {
    let (office, mut client, agent) = running_codex().await;
    run_hook(&mut client, &agent, "u").await;
    wait_until(&mut client, &agent, "working", |status, _| {
        status == "working"
    })
    .await;

    run_hook(&mut client, &agent, "i").await;

    wait_until(&mut client, &agent, "the turn ended", |status, hook| {
        status == "waiting_for_input" && hook["source"] == "exact"
    })
    .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_hook_with_no_office_program_changes_nothing() {
    let (office, mut client, agent) = running_codex_with_quiet_period(LONG_QUIET_PERIOD_MS).await;
    run_hook(&mut client, &agent, "u").await;
    wait_until(&mut client, &agent, "working", |status, _| {
        status == "working"
    })
    .await;
    let started = Instant::now();

    run_hook(&mut client, &agent, "e").await;

    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(started.elapsed() < REPORT_LIMIT + Duration::from_millis(500));
    assert_eq!(client.status_of(&agent).await, "working");
    assert_eq!(hook_of(&mut client, &agent).await["source"], "exact");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_submit_with_no_report_turns_the_session_estimated_until_the_next_report() {
    let (office, mut client, agent) = running_codex().await;
    run_hook(&mut client, &agent, "u").await;
    run_hook(&mut client, &agent, "s").await;
    wait_until(&mut client, &agent, "an exact wait", |status, hook| {
        status == "waiting_for_input" && hook["source"] == "exact"
    })
    .await;

    // A line that runs no hook: codex worked on it without a report.
    run_hook(&mut client, &agent, "x").await;
    wait_until(&mut client, &agent, "estimated", |_, hook| {
        hook["source"] == "estimated" && hook["reason"] == WORK_WITHOUT_REPORT
    })
    .await;
    run_hook(&mut client, &agent, "u").await;

    wait_until(&mut client, &agent, "exact again", |status, hook| {
        status == "working" && hook["source"] == "exact"
    })
    .await;
    office.serving.stop().await;
}
