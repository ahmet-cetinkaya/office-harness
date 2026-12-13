// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0054 T7: sessions without a source keep their reason, a source that never
//! read keeps the reason of its last state, the totals survive a server
//! restart, the retention job removes what is 30 days old, and a deleted agent
//! keeps its rows under its last name. The server, the fake CLI, and the hook
//! endpoint are the real ones.

mod support;

use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use rusqlite::Connection;
use serde_json::json;
use support::fake_cli::FakeClis;
use support::hook_client::HookPoster;
use support::office_client::{Client, Office, wait_for};
use support::running_office::serve_again;
use usage_application::common::interfaces::{
    ReadingState, SessionUsage, UsageReadings, UsageStore,
};
use usage_domain::NoReading;
use usage_infrastructure::persistence::UsageRepository;
use usage_infrastructure::record_reader::project_folder_name;

const QUIET_PERIOD_MS: u64 = 400;
const CLI_SESSION_ID: &str = "0a1b2c3d-0000-4000-8000-000000000001";
const CALLED_TOKENS: u64 = 77;
const MILLIS_PER_HOUR: i64 = 3_600_000;
const THIRTY_DAYS_MILLIS: i64 = 30 * 24 * MILLIS_PER_HOUR;
const OWN_SETTINGS_NOTE: &str =
    "the agent's command or office additions pass their own settings option";

fn script(records: &Path) -> String {
    let records = records.display();
    format!("printf '%s' \"$OFFICE_HARNESS_HOOK_SECRET\" > {records}/secret; echo ready; sleep 60")
}

async fn open_office(program: &str) -> Office {
    let office = Office::open_with_quiet_period(
        FakeClis::new().with_cli_version("2.1.322"),
        QUIET_PERIOD_MS,
    )
    .await;
    office.clis.add(program, &script(office.records_path()));
    office
}

fn agent_id(agent: &str) -> AgentId {
    AgentId::from_str(agent).expect("agent id")
}

fn database(office: &Office) -> Connection {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .busy_timeout(std::time::Duration::from_secs(10))
        .expect("busy timeout");
    connection
}

fn count(office: &Office, sql: &str) -> i64 {
    database(office)
        .query_row(sql, [], |row| row.get(0))
        .expect("count")
}

fn text(office: &Office, sql: &str) -> Option<String> {
    database(office).query_row(sql, [], |row| row.get(0)).ok()
}

fn now_millis() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_millis();
    i64::try_from(elapsed).expect("millis")
}

fn usage_store(office: &Office) -> UsageRepository {
    UsageRepository::new(Arc::new(Mutex::new(
        Connection::open(office.serving.office.config.database_path()).expect("database"),
    )))
}

fn call_line(message: &str, counted: u64) -> String {
    let time = jiff::Timestamp::from_millisecond(now_millis()).expect("time");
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

async fn wait_for_session(office: &Office, agent: &str) -> SessionUsage {
    let id = agent_id(agent);
    let usage = &office.serving.office.services.usage;
    wait_for("the usage session", || usage.session_usage(id)).await
}

async fn wait_for_end(office: &Office, agent: &str) {
    let id = agent_id(agent);
    let usage = &office.serving.office.services.usage;
    wait_for("the session to end", || {
        usage.session_usage(id).is_none().then_some(())
    })
    .await;
}

/// Starts the agent, writes one counted call into its record, and waits until
/// the call is counted.
async fn start_and_count(office: &Office, client: &mut Client, agent: &str) {
    client.start(agent).await;
    let session = wait_for_session(office, agent).await;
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
    let poster = HookPoster::for_launched_session(office, &session.session_id, &secret);
    let stopped = poster
        .report("Stop", &format!(r#""session_id":"{CLI_SESSION_ID}""#))
        .await;
    assert_eq!(stopped, 200);
    let usage = &office.serving.office.services.usage;
    let id = agent_id(agent);
    wait_for("the counted tokens", || {
        usage
            .session_usage(id)
            .filter(|session| session.counted == CALLED_TOKENS)
    })
    .await;
}

#[tokio::test]
async fn a_codex_session_gets_a_row_with_the_unsupported_reason() {
    let office = open_office("codex").await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    let session = wait_for_session(&office, &agent).await;

    assert_eq!(
        session.state,
        ReadingState::NoSource {
            reason: NoReading::CliUnsupported
        }
    );
    assert_eq!(
        count(
            &office,
            "SELECT COUNT(*) FROM usage_sessions WHERE reason_code = 'cli_unsupported' AND reason_detail IS NULL"
        ),
        1
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_claude_session_with_its_own_settings_option_keeps_the_note_as_detail() {
    let office = open_office("claude").await;
    let mut client = office.client().await;
    let agent = client
        .create_agent(
            &office,
            "Ana",
            "claude --settings /nonexistent/own.json",
            None,
        )
        .await;
    client.start(&agent).await;
    let session = wait_for_session(&office, &agent).await;

    assert_eq!(
        session.state,
        ReadingState::NoSource {
            reason: NoReading::NoSettingsFile
        }
    );
    assert_eq!(
        text(&office, "SELECT reason_detail FROM usage_sessions").as_deref(),
        Some(OWN_SETTINGS_NOTE)
    );
    assert_eq!(count(&office, "SELECT COUNT(*) FROM usage_agent_plans"), 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_session_with_a_source_that_never_read_keeps_the_reason_of_its_last_state() {
    let office = open_office("claude").await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    wait_for_session(&office, &agent).await;

    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    wait_for_end(&office, &agent).await;

    assert_eq!(
        text(&office, "SELECT reason_code FROM usage_sessions").as_deref(),
        Some("not_yet")
    );
    let period_start = Timestamp::from_unix_millis(now_millis() - THIRTY_DAYS_MILLIS);
    let periods = usage_store(&office)
        .period_usage(period_start)
        .expect("period usage");
    assert_eq!(periods.len(), 1);
    assert_eq!(periods[0].sessions_without_reading, 1);
    assert_eq!(
        periods[0].latest_reason.as_ref().map(|reason| reason.code),
        Some(NoReading::NotYet)
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn period_totals_and_days_are_equal_after_a_server_restart() {
    let office = open_office("claude").await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    start_and_count(&office, &mut client, &agent).await;
    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    wait_for_end(&office, &agent).await;
    let period_start = Timestamp::from_unix_millis(now_millis() - THIRTY_DAYS_MILLIS);
    let id = agent_id(&agent);
    let before_totals = usage_store(&office)
        .period_usage(period_start)
        .expect("totals");
    let before_days = usage_store(&office)
        .days_of_agent(
            id,
            Timestamp::from_unix_millis(now_millis()),
            &TimeZone::system(),
        )
        .expect("days");
    assert_eq!(before_totals[0].counted, CALLED_TOKENS);

    let Office { serving, clis, .. } = office;
    let stopped = serving.stop().await;
    let serving = serve_again(stopped, clis.login_setup()).await;

    let connection = Arc::new(Mutex::new(
        Connection::open(serving.office.config.database_path()).expect("database"),
    ));
    let store = UsageRepository::new(connection);
    assert_eq!(
        store.period_usage(period_start).expect("totals"),
        before_totals
    );
    assert_eq!(
        store
            .days_of_agent(
                id,
                Timestamp::from_unix_millis(now_millis()),
                &TimeZone::system()
            )
            .expect("days"),
        before_days
    );
    serving.stop().await;
}

#[tokio::test]
async fn a_session_left_open_by_the_last_server_is_closed_at_its_last_time_at_start() {
    let office = open_office("claude").await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    wait_for_session(&office, &agent).await;
    let Office { serving, clis, .. } = office;
    let stopped = serving.stop().await;
    database_of(&stopped.config.database_path())
        .execute("UPDATE usage_sessions SET ended_at = NULL", [])
        .expect("reopen");
    let serving = serve_again(stopped, clis.login_setup()).await;

    let open: i64 = database_of(&serving.office.config.database_path())
        .query_row(
            "SELECT COUNT(*) FROM usage_sessions WHERE ended_at IS NULL OR ended_at != last_at",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(open, 0);
    serving.stop().await;
}

fn database_of(path: &Path) -> Connection {
    let connection = Connection::open(path).expect("database");
    connection
        .busy_timeout(std::time::Duration::from_secs(10))
        .expect("busy timeout");
    connection
}

#[tokio::test]
async fn one_retention_pass_removes_an_hour_30_days_and_1_hour_old() {
    let office = open_office("claude").await;
    let connection = database(&office);
    let other_agent = AgentId::generate().to_string();
    connection
        .execute(
            "INSERT INTO usage_plans (cli, folder) VALUES ('claude', '/plan')",
            [],
        )
        .expect("plan");
    let hour_start = now_millis() - THIRTY_DAYS_MILLIS - MILLIS_PER_HOUR - 60_000;
    for start in [hour_start, now_millis() - MILLIS_PER_HOUR] {
        connection
            .execute(
                "INSERT INTO usage_hours (agent_id, plan_id, hour_start, counted, cache_read) \
                 VALUES (?1, (SELECT id FROM usage_plans), ?2, 5, 0)",
                rusqlite::params![other_agent, start],
            )
            .expect("hour");
    }

    office.serving.office.services.usage.retention_tick();

    wait_for("the old hour to go", || {
        (count(&office, "SELECT COUNT(*) FROM usage_hours") == 1).then_some(())
    })
    .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_deleted_agent_keeps_its_rows_under_its_last_name_also_when_deleted_while_running() {
    let office = open_office("claude").await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    start_and_count(&office, &mut client, &agent).await;
    assert_eq!(count(&office, "SELECT COUNT(*) FROM usage_agent_plans"), 1);

    let deleted = client.ask("agent.delete", json!({"agent_id": agent})).await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    wait_for("the deleted name", || {
        (text(&office, "SELECT last_name FROM usage_deleted_agents").as_deref() == Some("Ana"))
            .then_some(())
    })
    .await;
    wait_for_end(&office, &agent).await;
    assert_eq!(count(&office, "SELECT COUNT(*) FROM usage_agent_plans"), 0);
    assert_eq!(
        count(&office, "SELECT SUM(counted) FROM usage_hours"),
        i64::try_from(CALLED_TOKENS).expect("small")
    );
    assert_eq!(
        count(
            &office,
            "SELECT COUNT(*) FROM usage_sessions WHERE ended_at IS NOT NULL"
        ),
        1
    );
    office.serving.stop().await;
}

/// Creates a lead with its team and one member under it, both `claude`.
async fn lead_with_member(office: &Office, client: &mut Client) -> (String, String, String) {
    let lead = json!({"name": "Lea", "command": "claude", "working_folder": office.work_path()});
    let team = client
        .ask("team.create", json!({"name": "Team Lea", "lead": lead}))
        .await;
    assert_eq!(team["ok"], true, "{team}");
    let tree = client.ask("hierarchy.tree", json!({})).await;
    let lead_id = tree["result"]["teams"][0]["lead"]["id"]
        .as_str()
        .expect("lead id")
        .to_owned();
    let member = client
        .ask(
            "agent.create",
            json!({
                "name": "Max",
                "command": "claude",
                "working_folder": office.work_path(),
                "role": {"kind": "member", "parent_agent_id": lead_id},
            }),
        )
        .await;
    assert_eq!(member["ok"], true, "{member}");
    let team_id = team["result"]["id"].as_str().expect("team id").to_owned();
    (
        lead_id,
        member["result"]["id"]
            .as_str()
            .expect("member id")
            .to_owned(),
        team_id,
    )
}

async fn start_both(office: &Office, client: &mut Client, lead: &str, member: &str) {
    for agent in [lead, member] {
        client.start(agent).await;
        wait_for_session(office, agent).await;
    }
}

#[tokio::test]
async fn a_subtree_delete_keeps_the_names_of_every_deleted_agent() {
    let office = open_office("claude").await;
    let mut client = office.client().await;
    let (lead, member, _) = lead_with_member(&office, &mut client).await;
    start_both(&office, &mut client, &lead, &member).await;
    assert_eq!(count(&office, "SELECT COUNT(*) FROM usage_agent_plans"), 2);

    let deleted = client
        .ask(
            "agent.delete",
            json!({"agent_id": lead, "include_descendants": true, "descendant_count": 1}),
        )
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    wait_for("both names", || {
        (count(&office, "SELECT COUNT(*) FROM usage_deleted_agents") == 2).then_some(())
    })
    .await;
    assert_eq!(
        text(
            &office,
            &format!("SELECT last_name FROM usage_deleted_agents WHERE agent_id = '{member}'")
        )
        .as_deref(),
        Some("Max")
    );
    assert_eq!(count(&office, "SELECT COUNT(*) FROM usage_agent_plans"), 0);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_team_delete_removes_no_agent_so_nothing_is_marked_deleted() {
    let office = open_office("claude").await;
    let mut client = office.client().await;
    let (lead, member, team) = lead_with_member(&office, &mut client).await;
    start_both(&office, &mut client, &lead, &member).await;

    let deleted = client
        .ask("team.delete", json!({"team_id": team, "confirm": true}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    // A tick queued behind the team delete's work shows that nothing was queued.
    let usage = &office.serving.office.services.usage;
    usage.retention_tick();
    assert_eq!(
        count(&office, "SELECT COUNT(*) FROM usage_deleted_agents"),
        0
    );
    assert_eq!(count(&office, "SELECT COUNT(*) FROM usage_agent_plans"), 2);
    office.serving.stop().await;
}
