// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(windows)]

//! 0057 T3 on Windows: a `codex` start gets no status options until the
//! Windows hook shell was checked, and nothing is run to find out.

mod support;

use serde_json::json;
use support::office_client::Office;

const UNCHECKED_REASON: &str =
    "codex status hooks are not checked on Windows yet, so it runs without status hooks";
const INVOCATIONS_FILE: &str = "invocations";

/// A `codex.cmd` that records every call, answers the sign-in status
/// command as signed in, and keeps running as a session.
fn recording_codex(records: &std::path::Path) -> String {
    let invocations = records.join(INVOCATIONS_FILE);
    format!(
        "@echo off\r\necho %* >> \"{}\"\r\nif \"%~1 %~2\"==\"login status\" exit /b 0\r\nping -n 30 127.0.0.1 >nul\r\n",
        invocations.display()
    )
}

#[tokio::test]
async fn a_codex_start_on_windows_says_why_and_runs_no_check() {
    let office = Office::open().await;
    std::fs::write(
        office.clis.tool_folder().join("codex.cmd"),
        recording_codex(office.records_path()),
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
    assert_eq!(reason, UNCHECKED_REASON);
    let calls =
        std::fs::read_to_string(office.records_path().join(INVOCATIONS_FILE)).unwrap_or_default();
    assert!(
        !calls.contains("--version") && !calls.contains("features"),
        "no check ran: {calls}"
    );
}
