// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0054 T6: a started session reaches the usage service and its store, a
//! main report with a session id makes the record count, and a session ends
//! with its last read. The server, the fake CLI, and the hook endpoint are the
//! real ones; the record is a file in the fake CLI's configuration folder.

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use kernel::AgentId;
use rusqlite::Connection;
use support::fake_cli::FakeClis;
use support::hook_client::HookPoster;
use support::office_client::{Office, wait_for};
use usage_application::common::interfaces::{ReadingState, UsageReadings};
use usage_domain::NoReading;
use usage_infrastructure::record_reader::project_folder_name;

const QUIET_PERIOD_MS: u64 = 400;
const CLI_SESSION_ID: &str = "0a1b2c3d-0000-4000-8000-000000000001";
const CALLED_TOKENS: u64 = 77;
const NO_ACCESS_MODE: u32 = 0o000;
const FOLDER_MODE: u32 = 0o755;

fn claude_script(records: &Path) -> String {
    let records = records.display();
    format!(
        "echo \"$@\" > {records}/args; printf '%s' \"$OFFICE_HARNESS_HOOK_SECRET\" > {records}/secret; \
         echo ready; sleep 60"
    )
}

async fn open(command: &str) -> (Office, support::office_client::Client, String) {
    let office = Office::open_with_quiet_period(
        FakeClis::new().with_cli_version("2.1.322"),
        QUIET_PERIOD_MS,
    )
    .await;
    office
        .clis
        .add(command, &claude_script(office.records_path()));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", command, None).await;
    (office, client, agent)
}

fn set_mode(path: &str, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("mode");
}

fn agent_id(agent: &str) -> AgentId {
    AgentId::from_str(agent).expect("agent id")
}

fn rows(office: &Office, sql: &str) -> i64 {
    Connection::open(office.serving.office.config.database_path())
        .expect("database")
        .query_row(sql, [], |row| row.get(0))
        .expect("count")
}

fn call_line(message: &str, counted: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_millis();
    let time =
        jiff::Timestamp::from_millisecond(i64::try_from(now).expect("millis")).expect("time");
    format!(
        r#"{{"type":"assistant","timestamp":"{time}","message":{{"id":"{message}","usage":{{"input_tokens":{counted},"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}}}}"#
    )
}

fn record_path(plan_folder: &Path, working_folder: &str) -> PathBuf {
    plan_folder
        .join("projects")
        .join(project_folder_name(Path::new(working_folder)))
        .join(format!("{CLI_SESSION_ID}.jsonl"))
}

async fn wait_for_session(
    office: &Office,
    agent: &str,
) -> usage_application::common::interfaces::SessionUsage {
    let id = agent_id(agent);
    let usage = &office.serving.office.services.usage;
    wait_for("the usage session", || usage.session_usage(id)).await
}

#[tokio::test]
async fn a_claude_session_counts_its_record_after_a_stop_and_ends_with_a_row() {
    let (office, mut client, agent) = open("claude").await;
    client.start(&agent).await;
    let session = wait_for_session(&office, &agent).await;
    assert_eq!(
        session.state,
        ReadingState::Stale {
            reason: NoReading::NotYet
        }
    );
    let plan = session.plan.expect("a plan for every claude session");
    let secret = wait_for("the secret", || {
        std::fs::read_to_string(office.records_path().join("secret"))
            .ok()
            .filter(|secret| !secret.is_empty())
    })
    .await;
    let record = record_path(&plan.folder, office.work_path());
    std::fs::create_dir_all(record.parent().expect("parent")).expect("project folder");
    std::fs::write(&record, call_line("m1", CALLED_TOKENS) + "\n").expect("record");

    let poster = HookPoster::for_launched_session(&office, &session.session_id, &secret);
    let stopped = poster
        .report("Stop", &format!(r#""session_id":"{CLI_SESSION_ID}""#))
        .await;

    assert_eq!(stopped, 200);
    let usage = &office.serving.office.services.usage;
    let id = agent_id(&agent);
    wait_for("the counted tokens", || {
        usage
            .session_usage(id)
            .filter(|session| session.counted == CALLED_TOKENS)
    })
    .await;
    assert_eq!(usage.session_plans().len(), 1);
    assert_eq!(
        rows(
            &office,
            "SELECT COUNT(*) FROM usage_sessions WHERE ended_at IS NULL"
        ),
        1
    );

    let stopped = client
        .ask("agent.stop", serde_json::json!({"agent_id": agent}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    wait_for("the session to end", || {
        usage.session_usage(id).is_none().then_some(())
    })
    .await;
    assert_eq!(
        rows(
            &office,
            "SELECT COUNT(*) FROM usage_sessions WHERE ended_at IS NOT NULL"
        ),
        1
    );
    assert_eq!(
        rows(&office, "SELECT SUM(counted) FROM usage_hours"),
        i64::try_from(CALLED_TOKENS).expect("small")
    );
    assert_eq!(rows(&office, "SELECT had_reading FROM usage_sessions"), 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn the_plan_folders_of_a_started_session_are_known_for_the_next_one() {
    let (office, mut client, agent) = open("claude").await;
    client.start(&agent).await;
    let session = wait_for_session(&office, &agent).await;

    let known = office.serving.office.services.usage.known_plan_folders();

    assert_eq!(known, vec![session.plan.expect("plan").folder]);
    office.serving.stop().await;
}

#[tokio::test]
async fn another_cli_gets_a_session_row_without_a_plan_and_a_reason() {
    let (office, mut client, agent) = open("test-cli").await;
    client.start(&agent).await;
    let session = wait_for_session(&office, &agent).await;

    assert_eq!(
        session.state,
        ReadingState::NoSource {
            reason: NoReading::CliUnsupported
        }
    );
    assert!(session.plan.is_none());
    assert_eq!(rows(&office, "SELECT COUNT(*) FROM usage_plans"), 0);
    assert_eq!(
        rows(
            &office,
            "SELECT COUNT(*) FROM usage_sessions WHERE plan_id IS NULL AND reason_code = 'cli_unsupported'"
        ),
        1
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_claude_session_with_the_hook_status_off_has_a_plan_and_no_source() {
    let (office, mut client, agent) = open("claude").await;
    client.set_setting("hook_status", "off").await;
    client.start(&agent).await;
    let session = wait_for_session(&office, &agent).await;

    assert_eq!(
        session.state,
        ReadingState::NoSource {
            reason: NoReading::HookStatusOff
        }
    );
    assert!(session.plan.is_some());
    assert_eq!(
        rows(
            &office,
            "SELECT COUNT(*) FROM usage_sessions WHERE plan_id IS NOT NULL AND reason_code = 'hook_status_off'"
        ),
        1
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_session_that_fails_to_launch_leaves_no_usage_row() {
    let (office, mut client, broken) = open("claude").await;
    set_mode(office.work_path(), NO_ACCESS_MODE);

    let failed_start = client
        .ask("agent.start", serde_json::json!({"agent_id": broken}))
        .await;

    // The start answers with a session that never started.
    let outcome = failed_start["result"]["exit_result"]
        .as_str()
        .unwrap_or_default();
    assert!(outcome.starts_with("spawn-error"), "{failed_start}");
    // A healthy start after it is the barrier: the worker has taken every
    // input sent before its session.
    set_mode(office.work_path(), FOLDER_MODE);
    let healthy = client.create_agent(&office, "Bo", "claude", None).await;
    client.start(&healthy).await;
    wait_for_session(&office, &healthy).await;
    assert_eq!(
        rows(
            &office,
            &format!("SELECT COUNT(*) FROM usage_sessions WHERE agent_id = '{broken}'")
        ),
        0
    );
    let usage = &office.serving.office.services.usage;
    assert!(usage.session_usage(agent_id(&broken)).is_none());
    office.serving.stop().await;
}

// The office adds a status line on Linux alone (OD-14); elsewhere the plan
// withholds it for the whole session, so a body never sets a share there.
#[cfg(target_os = "linux")]
#[tokio::test]
#[allow(
    clippy::await_holding_lock,
    reason = "the test holds the order on purpose while the body is posted"
)]
async fn a_status_line_body_counts_while_the_status_order_is_held() {
    use usage_application::common::interfaces::ContextReading;
    const SHARE_PERCENT: u32 = 42;
    let (office, mut client, agent) = open("claude").await;
    client.start(&agent).await;
    let session = wait_for_session(&office, &agent).await;
    let secret = wait_for("the secret", || {
        std::fs::read_to_string(office.records_path().join("secret"))
            .ok()
            .filter(|secret| !secret.is_empty())
    })
    .await;
    let poster = HookPoster::for_launched_session(&office, &session.session_id, &secret);
    let order = &office.serving.office.services.agent.status_order;
    let held = order.lock().expect("order");

    let answered = poster
        .status_line(&format!(
            r#""session_id":"{CLI_SESSION_ID}","context_window":{{"used_percentage":{SHARE_PERCENT}}}"#
        ))
        .await;

    assert_eq!(answered, 200);
    let usage = &office.serving.office.services.usage;
    let id = agent_id(&agent);
    wait_for("the context share", || {
        usage
            .session_usage(id)
            .filter(|session| matches!(session.context, ContextReading::Share { .. }))
    })
    .await;
    drop(held);
    office.serving.stop().await;
}
