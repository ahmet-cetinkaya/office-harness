// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(windows)]

//! 0057 T5a on Windows: a `codex.cmd` runs through `cmd.exe`, which cannot
//! take the `"` of the status options safely, so it starts without them and
//! says why. The office is wired with an offer, so the reason of a Windows
//! system that was not checked yet does not come first.

mod support;

use agent_application::common::hook_options_gate::StatusOptionsOffer;
use serde_json::json;
use support::fake_cli::FakeClis;
use support::office_client::Office;
use support::session_runs::runs_of;

const UNSAFE_REASON: &str = "the status options cannot be passed to this command safely";
const OFFERED_VALUE: &str = "hooks={a=\"b\"}";

/// A `codex.cmd` that answers the checks as a release inside the checked
/// range does, and keeps running as a session.
fn codex_cmd(records: &std::path::Path) -> String {
    let record = support::office_client::recording_body(records, "ping -n 30 127.0.0.1 >nul");
    format!(
        "@echo off\r\nif \"%~1\"==\"--version\" echo codex-cli 0.166.0& exit /b 0\r\nif \"%~1 %~2\"==\"login status\" exit /b 0\r\nif \"%~1 %~2\"==\"features list\" exit /b 0\r\n{record}"
    )
}

#[tokio::test]
async fn a_codex_cmd_starts_without_the_options_and_says_they_cannot_be_passed_safely() {
    let clis =
        FakeClis::new().with_status_options(StatusOptionsOffer::Value(OFFERED_VALUE.to_owned()));
    let office = Office::open_with(clis).await;
    std::fs::write(
        office.clis.tool_folder().join("codex.cmd"),
        codex_cmd(office.records_path()),
    )
    .expect("fake codex");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;

    client.start(&agent).await;

    let listed = client.ask("agent.list", json!({})).await;
    let reason = listed["result"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|entry| entry["id"] == agent)
        .map(|entry| entry["hook"]["reason"].clone())
        .expect("the agent is listed");
    assert_eq!(reason, UNSAFE_REASON);
    let first = support::office_client::wait_for("the start of the fake", || {
        runs_of(office.records_path()).into_iter().next()
    })
    .await;
    assert_eq!(runs_of(office.records_path()).len(), 1);
    assert!(
        !first.has_arguments(&["-c".to_owned()]),
        "{:?}",
        first.arguments
    );
    office.serving.stop().await;
}
