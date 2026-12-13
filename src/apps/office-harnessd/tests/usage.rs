// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0054 T8: `usage.list` and `usage.agent` over the wire. The server, the
//! fake CLI, and the hook endpoint are the real ones; a record is a file in
//! the plan folder that the session was given. Rows of the list rules that
//! need no running session are seeded through the usage store.

mod support;

use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use rusqlite::Connection;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::hook_client::HookPoster;
use support::office_client::{Client, Office, wait_for};
use usage_application::common::interfaces::{
    ReadingState, SessionUsage, UsageReadings, UsageStore,
};
use usage_application::common::models::{HourDelta, ReasonRecord, SessionStart};
use usage_domain::{NoReading, PlanKey, local_day};
use usage_infrastructure::persistence::UsageRepository;
use usage_infrastructure::record_reader::project_folder_name;

const QUIET_PERIOD_MS: u64 = 400;
const MILLIS_PER_MINUTE: i64 = 60_000;
const MILLIS_PER_HOUR: i64 = 60 * MILLIS_PER_MINUTE;
const MILLIS_PER_DAY: i64 = 24 * MILLIS_PER_HOUR;
const OWN_SETTINGS_NOTE: &str =
    "the agent's command or office additions pass their own settings option";
/// A turn finishes, and its status follows the report, within this time.
const TURN_LIMIT: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(25);
const SECRET_FILE: &str = "secret";
/// Stands in each line of a form that the office does not know.
const MARKER: &str = "MARKER-7f3a9c1e";
const SEEDED_PLAN_FOLDER: &str = "/seeded-plan";
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
const TURNS_PER_CASE: usize = 2;

fn cli_id(number: u32) -> String {
    format!("0a1b2c3d-0000-4000-8000-{number:012}")
}

fn now_millis() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_millis();
    i64::try_from(elapsed).expect("millis")
}

fn call_line(message: &str, counted: u64, cache_read: u64) -> String {
    let time = jiff::Timestamp::from_millisecond(now_millis()).expect("time");
    format!(
        r#"{{"type":"assistant","timestamp":"{time}","message":{{"id":"{message}","usage":{{"input_tokens":{counted},"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":{cache_read}}}}}}}"#
    )
}

fn script(records: &Path) -> String {
    let records = records.display();
    format!(
        "printf '%s' \"$OFFICE_HARNESS_HOOK_SECRET\" > {records}/{SECRET_FILE}; echo ready; sleep 60"
    )
}

async fn open_office(programs: &[&str]) -> Office {
    let office = Office::open_with_quiet_period(
        FakeClis::new().with_cli_version("2.1.322"),
        QUIET_PERIOD_MS,
    )
    .await;
    for program in programs {
        office.clis.add(program, &script(office.records_path()));
    }
    office
}

fn agent_id(agent: &str) -> AgentId {
    AgentId::from_str(agent).expect("agent id")
}

fn usage_store(office: &Office) -> UsageRepository {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .busy_timeout(Duration::from_secs(10))
        .expect("busy timeout");
    UsageRepository::new(Arc::new(Mutex::new(connection)))
}

fn database(office: &Office) -> Connection {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .busy_timeout(Duration::from_secs(10))
        .expect("busy timeout");
    connection
}

fn record_path(plan_folder: &Path, working_folder: &str, cli_session: &str) -> PathBuf {
    plan_folder
        .join("projects")
        .join(project_folder_name(Path::new(working_folder)))
        .join(format!("{cli_session}.jsonl"))
}

fn append(path: &Path, lines: &[String]) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("project folder");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("record");
    for line in lines {
        writeln!(file, "{line}").expect("line");
    }
}

/// A running session with the secret of its hook endpoint.
struct Running {
    agent: String,
    session: SessionUsage,
    poster: HookPoster,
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

/// Starts the agent. One test starts one session at a time, so the secret
/// file of the fake CLI belongs to this session.
async fn start(office: &Office, client: &mut Client, agent: &str) -> Running {
    let _ = std::fs::remove_file(office.records_path().join(SECRET_FILE));
    client.start(agent).await;
    let session = wait_for_session(office, agent).await;
    let secret = wait_for("the secret", || {
        std::fs::read_to_string(office.records_path().join(SECRET_FILE))
            .ok()
            .filter(|secret| !secret.is_empty())
    })
    .await;
    let poster = HookPoster::for_launched_session(office, &session.session_id, &secret);
    Running {
        agent: agent.to_owned(),
        session,
        poster,
    }
}

async fn stop(office: &Office, client: &mut Client, agent: &str) {
    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    wait_for_end(office, agent).await;
}

impl Running {
    fn record(&self, office: &Office, cli_session: &str) -> PathBuf {
        let plan = self.session.plan.as_ref().expect("a plan");
        record_path(&plan.folder, office.work_path(), cli_session)
    }

    /// Writes one call into the record of `cli_session`, reports the stop of
    /// the turn, and waits until the session counted `total` tokens.
    async fn count(
        &self,
        office: &Office,
        cli_session: &str,
        (message, counted, cache_read): (&str, u64, u64),
        total: u64,
    ) {
        append(
            &self.record(office, cli_session),
            &[call_line(message, counted, cache_read)],
        );
        let stopped = self
            .poster
            .report("Stop", &format!(r#""session_id":"{cli_session}""#))
            .await;
        assert_eq!(stopped, 200);
        let usage = &office.serving.office.services.usage;
        let id = agent_id(&self.agent);
        wait_for("the counted tokens", || {
            usage
                .session_usage(id)
                .filter(|session| session.counted == total)
        })
        .await;
    }
}

async fn list(client: &mut Client, period: &str) -> Value {
    let answer = client.ask("usage.list", json!({"period": period})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

async fn agent_view(client: &mut Client, agent: &str) -> Value {
    let answer = client.ask("usage.agent", json!({"agent_id": agent})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

fn row<'a>(list: &'a Value, name: &str) -> &'a Value {
    list["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["name"] == name)
        .unwrap_or_else(|| panic!("no row for {name}: {list}"))
}

fn names(list: &Value) -> Vec<&str> {
    list["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| row["name"].as_str().expect("name"))
        .collect()
}

fn assert_no_reading(row: &Value, code: &str) {
    assert_eq!(row["reason"]["code"], code, "{row}");
    assert_eq!(row["counted"], 0, "{row}");
    assert_eq!(row["cache_read"], 0, "{row}");
    assert_eq!(row["share_percent"], 0.0, "{row}");
}

/// One seeded session of the usage store, with the time of its start and end
/// given as a distance before now.
struct Seeded<'a> {
    agent: &'a str,
    session: &'a str,
    started_before: i64,
    ended_before: i64,
    /// Counted tokens of a session with a reading; `None` for a session
    /// that ended without one.
    counted: Option<i64>,
    reason: Option<NoReading>,
}

fn seed(office: &Office, seeded: &Seeded<'_>) {
    let store = usage_store(office);
    let started_at = Timestamp::from_unix_millis(now_millis() - seeded.started_before);
    let plan = PlanKey::claude(SEEDED_PLAN_FOLDER);
    let agent = agent_id(seeded.agent);
    let plan_id = store
        .start_session(&SessionStart {
            session_id: seeded.session.to_owned(),
            agent_id: agent,
            plan: Some(plan),
            started_at,
            no_reading: None,
        })
        .expect("start")
        .expect("plan id");
    if let Some(counted) = seeded.counted {
        store.set_had_reading(seeded.session).expect("reading");
        let delta = HourDelta {
            hour_start: started_at,
            counted_delta: counted,
            cache_read_delta: counted / 2,
        };
        store.add_hour_delta(agent, plan_id, &delta).expect("hour");
    }
    let reason = seeded
        .reason
        .map(|code| ReasonRecord { code, detail: None });
    store
        .end_session(
            seeded.session,
            Timestamp::from_unix_millis(now_millis() - seeded.ended_before),
            reason.as_ref(),
        )
        .expect("end");
}

async fn create(office: &Office, client: &mut Client, name: &str, command: &str) -> String {
    client.create_agent(office, name, command, None).await
}

#[tokio::test]
async fn three_agents_that_ran_turns_show_by_counted_tokens_with_the_office_total_first() {
    let office = open_office(&["claude"]).await;
    let mut client = office.client().await;
    for (number, (name, counted, cache_read)) in
        [("Ana", 100, 10), ("Bo", 300, 20), ("Cy", 200, 30)]
            .into_iter()
            .enumerate()
    {
        let agent = create(&office, &mut client, name, "claude").await;
        let running = start(&office, &mut client, &agent).await;
        let cli = cli_id(u32::try_from(number).expect("small") + 1);
        running
            .count(&office, &cli, ("m1", counted, cache_read), counted)
            .await;
        stop(&office, &mut client, &agent).await;
    }

    let result = list(&mut client, "hours6").await;

    assert_eq!(names(&result), ["Bo", "Cy", "Ana"]);
    assert_eq!(result["total"], json!({"counted": 600, "cache_read": 60}));
    assert_eq!(result["uncounted_agents"], 0);
    assert_eq!(row(&result, "Bo")["share_percent"], 50.0);
    assert_eq!(row(&result, "Cy")["share_percent"], 33.3);
    assert_eq!(row(&result, "Ana")["share_percent"], 16.7);
    let plan = row(&result, "Bo")["plan"].clone();
    assert_eq!(plan["cli"], "claude");
    assert!(
        plan["folder"]
            .as_str()
            .is_some_and(|folder| !folder.is_empty())
    );
    for name in ["Ana", "Bo", "Cy"] {
        assert_eq!(row(&result, name)["partial"], false);
        assert_eq!(row(&result, name)["deleted"], false);
        assert_eq!(row(&result, name)["reason"], Value::Null);
    }
    office.serving.stop().await;
}

/// Asks again until the agent's row shows the mark `deleted`, which the usage
/// worker sets after the delete succeeded.
async fn list_with_deleted_row(client: &mut Client, period: &str, name: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let result = list(client, period).await;
        let marked = result["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .any(|row| row["name"] == name && row["deleted"] == true);
        if marked {
            return result;
        }
        assert!(Instant::now() < deadline, "no deleted row for {name}");
        tokio::time::sleep(POLL).await;
    }
}

#[tokio::test]
async fn the_thirty_day_list_keeps_a_deleted_agent_with_the_mark_deleted() {
    let office = open_office(&["claude"]).await;
    let mut client = office.client().await;
    let agent = create(&office, &mut client, "Ana", "claude").await;
    let running = start(&office, &mut client, &agent).await;
    running.count(&office, &cli_id(1), ("m1", 70, 7), 70).await;
    stop(&office, &mut client, &agent).await;

    let deleted = client.ask("agent.delete", json!({"agent_id": agent})).await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    let result = list_with_deleted_row(&mut client, "days30", "Ana").await;
    assert_eq!(row(&result, "Ana")["counted"], 70);
    assert_eq!(row(&result, "Ana")["cache_read"], 7);
    assert_eq!(result["total"]["counted"], 70);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_codex_agent_has_a_row_without_a_number_and_the_total_counts_it_as_uncounted() {
    let office = open_office(&["claude", "codex"]).await;
    let mut client = office.client().await;
    let claude = create(&office, &mut client, "Ana", "claude").await;
    let running = start(&office, &mut client, &claude).await;
    running.count(&office, &cli_id(1), ("m1", 50, 5), 50).await;
    let codex = create(&office, &mut client, "Bo", "codex").await;
    client.start(&codex).await;
    wait_for_session(&office, &codex).await;

    let result = list(&mut client, "hours6").await;

    assert_eq!(names(&result), ["Ana", "Bo"]);
    assert_eq!(result["total"]["counted"], 50);
    assert_eq!(result["uncounted_agents"], 1);
    assert_no_reading(row(&result, "Bo"), "cli_unsupported");
    assert_eq!(row(&result, "Bo")["plan"], Value::Null);
    assert_eq!(row(&result, "Ana")["share_percent"], 100.0);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_claude_agent_with_its_own_settings_option_says_no_reading_with_the_settings_note() {
    let office = open_office(&["claude"]).await;
    let mut client = office.client().await;
    let agent = create(
        &office,
        &mut client,
        "Ana",
        "claude --settings /nonexistent/own.json",
    )
    .await;
    client.start(&agent).await;
    wait_for_session(&office, &agent).await;

    let result = list(&mut client, "hours6").await;

    let own = row(&result, "Ana");
    assert_no_reading(own, "no_settings_file");
    assert_eq!(own["reason"]["detail"], OWN_SETTINGS_NOTE);
    assert_eq!(result["uncounted_agents"], 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_continued_conversation_adds_only_the_calls_of_its_own_turns() {
    let office = open_office(&["claude"]).await;
    let mut client = office.client().await;
    let agent = create(&office, &mut client, "Ana", "claude").await;
    let first = start(&office, &mut client, &agent).await;
    first.count(&office, &cli_id(1), ("m1", 100, 0), 100).await;
    first.count(&office, &cli_id(1), ("m2", 50, 0), 150).await;
    stop(&office, &mut client, &agent).await;
    let before = list(&mut client, "hours6").await;
    assert_eq!(before["total"]["counted"], 150);

    // The new session continues the same conversation: its record holds the
    // earlier calls, and only the two new turns count for it.
    let second = start(&office, &mut client, &agent).await;
    second.count(&office, &cli_id(1), ("m3", 7, 0), 7).await;
    second.count(&office, &cli_id(1), ("m4", 8, 0), 15).await;

    let after = list(&mut client, "hours6").await;
    assert_eq!(after["total"]["counted"], 165);
    assert_eq!(row(&after, "Ana")["counted"], 165);
    stop(&office, &mut client, &agent).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn rows_without_a_number_follow_the_counted_rows_and_equal_counts_go_by_name() {
    let office = open_office(&[]).await;
    let mut client = office.client().await;
    let mut ids = Vec::new();
    for name in ["Ana", "Bo", "Cy", "Di", "Ed"] {
        ids.push(create(&office, &mut client, name, "claude").await);
    }
    let session = |name: &str| format!("seed-{name}");
    let seeded = [
        (0, 100, "Ana"),
        (1, 300, "Bo"),
        (2, 100, "Cy"),
        (4, 50, "Ed"),
    ];
    for (index, counted, name) in seeded {
        seed(
            &office,
            &Seeded {
                agent: &ids[index],
                session: &session(name),
                started_before: 20 * MILLIS_PER_MINUTE,
                ended_before: 10 * MILLIS_PER_MINUTE,
                counted: Some(counted),
                reason: None,
            },
        );
    }
    // Ed also had a session without a reading in the period.
    seed(
        &office,
        &Seeded {
            agent: &ids[4],
            session: "seed-Ed-2",
            started_before: 9 * MILLIS_PER_MINUTE,
            ended_before: 8 * MILLIS_PER_MINUTE,
            counted: None,
            reason: Some(NoReading::NotYet),
        },
    );
    seed(
        &office,
        &Seeded {
            agent: &ids[3],
            session: "seed-Di",
            started_before: 20 * MILLIS_PER_MINUTE,
            ended_before: 10 * MILLIS_PER_MINUTE,
            counted: None,
            reason: Some(NoReading::UnknownForm),
        },
    );

    let result = list(&mut client, "hours6").await;

    assert_eq!(names(&result), ["Bo", "Ana", "Cy", "Ed", "Di"]);
    assert_eq!(result["total"], json!({"counted": 550, "cache_read": 275}));
    assert_eq!(result["uncounted_agents"], 1);
    assert_eq!(row(&result, "Bo")["share_percent"], 54.5);
    assert_eq!(row(&result, "Ana")["share_percent"], 18.2);
    assert_eq!(row(&result, "Cy")["share_percent"], 18.2);
    assert_eq!(row(&result, "Ed")["share_percent"], 9.1);
    assert_eq!(row(&result, "Ed")["partial"], true);
    assert_eq!(row(&result, "Ed")["counted"], 50);
    assert_eq!(row(&result, "Bo")["partial"], false);
    assert_no_reading(row(&result, "Di"), "unknown_form");
    assert_eq!(row(&result, "Di")["partial"], false);
    office.serving.stop().await;
}

#[tokio::test]
async fn every_share_is_zero_while_the_office_total_is_zero() {
    let office = open_office(&[]).await;
    let mut client = office.client().await;
    let counted_zero = create(&office, &mut client, "Ana", "claude").await;
    let without = create(&office, &mut client, "Bo", "claude").await;
    seed(
        &office,
        &Seeded {
            agent: &counted_zero,
            session: "seed-a",
            started_before: 20 * MILLIS_PER_MINUTE,
            ended_before: 10 * MILLIS_PER_MINUTE,
            counted: Some(0),
            reason: None,
        },
    );
    seed(
        &office,
        &Seeded {
            agent: &without,
            session: "seed-b",
            started_before: 20 * MILLIS_PER_MINUTE,
            ended_before: 10 * MILLIS_PER_MINUTE,
            counted: None,
            reason: Some(NoReading::NotYet),
        },
    );

    let result = list(&mut client, "hours6").await;

    assert_eq!(result["total"], json!({"counted": 0, "cache_read": 0}));
    assert_eq!(row(&result, "Ana")["share_percent"], 0.0);
    assert_eq!(row(&result, "Ana")["partial"], false);
    assert_eq!(row(&result, "Ana")["reason"], Value::Null);
    assert_no_reading(row(&result, "Bo"), "not_yet");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_ended_session_without_a_reading_shows_its_reason_in_a_seven_day_row_only() {
    let office = open_office(&[]).await;
    let mut client = office.client().await;
    let agent = create(&office, &mut client, "Ana", "claude").await;
    seed(
        &office,
        &Seeded {
            agent: &agent,
            session: "seed-old",
            started_before: 3 * MILLIS_PER_DAY + MILLIS_PER_HOUR,
            ended_before: 3 * MILLIS_PER_DAY,
            counted: None,
            reason: Some(NoReading::RecordCheckFailed),
        },
    );

    let week = list(&mut client, "days7").await;
    let month = list(&mut client, "days30").await;
    let hours = list(&mut client, "hours6").await;

    assert_no_reading(row(&week, "Ana"), "record_check_failed");
    assert_eq!(week["uncounted_agents"], 1);
    assert_no_reading(row(&month, "Ana"), "record_check_failed");
    assert!(names(&hours).is_empty(), "{hours}");
    assert_eq!(hours["uncounted_agents"], 0);
    office.serving.stop().await;
}

#[tokio::test]
async fn the_days_of_an_agent_come_newest_first_and_only_days_with_use() {
    let office = open_office(&[]).await;
    let mut client = office.client().await;
    let agent = create(&office, &mut client, "Ana", "claude").await;
    let store = usage_store(&office);
    let plan = store
        .get_or_create_plan(&PlanKey::claude(SEEDED_PLAN_FOLDER))
        .expect("plan");
    let zone = TimeZone::system();
    let mut expected = Vec::new();
    for (days_ago, counted) in [(0_i64, 30_i64), (2, 20), (5, 10)] {
        let hour_start = Timestamp::from_unix_millis(now_millis() - days_ago * MILLIS_PER_DAY);
        store
            .add_hour_delta(
                agent_id(&agent),
                plan,
                &HourDelta {
                    hour_start,
                    counted_delta: counted,
                    cache_read_delta: counted * 2,
                },
            )
            .expect("hour");
        let date = local_day(hour_start, &zone).expect("day").to_string();
        expected.push(json!({"date": date, "counted": counted, "cache_read": counted * 2}));
    }

    let view = agent_view(&mut client, &agent).await;

    assert_eq!(view["days"], Value::Array(expected));
    assert_eq!(view["session"], Value::Null);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_running_session_shows_its_numbers_and_a_session_without_a_source_shows_why() {
    let office = open_office(&["claude", "codex"]).await;
    let mut client = office.client().await;
    let claude = create(&office, &mut client, "Ana", "claude").await;
    let running = start(&office, &mut client, &claude).await;
    running.count(&office, &cli_id(1), ("m1", 40, 4), 40).await;
    let codex = create(&office, &mut client, "Bo", "codex").await;
    client.start(&codex).await;
    wait_for_session(&office, &codex).await;

    let counting = agent_view(&mut client, &claude).await;
    let without_source = agent_view(&mut client, &codex).await;

    let session = &counting["session"];
    assert_eq!(session["state"], "counting");
    assert_eq!(session["counted"], 40);
    assert_eq!(session["cache_read"], 4);
    assert_eq!(session["reason"], Value::Null);
    assert!(session["read_at"].is_i64(), "{session}");
    assert_eq!(session["context"], Value::Null);
    let session = &without_source["session"];
    assert_eq!(session["state"], "no_source");
    assert_eq!(session["reason"]["code"], "cli_unsupported");
    assert_eq!(session["read_at"], Value::Null);
    assert_eq!(without_source["days"], json!([]));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_request_with_a_bad_period_or_agent_id_is_invalid() {
    let office = open_office(&[]).await;
    let mut client = office.client().await;

    let period = client.ask("usage.list", json!({"period": "years"})).await;
    let missing = client.ask("usage.list", json!({})).await;
    let agent = client.ask("usage.agent", json!({"agent_id": "nope"})).await;

    for answer in [period, missing, agent] {
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(answer["error"]["code"], "invalid", "{answer}");
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn no_other_cli_and_no_session_without_a_source_shows_a_number() {
    let office = open_office(&["claude", "codex", "gemini", "opencode"]).await;
    let mut client = office.client().await;
    let mut expected = Vec::new();
    for (name, command, code) in [
        ("Ana", "codex", "cli_unsupported"),
        ("Bo", "gemini", "cli_unsupported"),
        ("Cy", "opencode", "cli_unsupported"),
        (
            "Di",
            "claude --settings /nonexistent/own.json",
            "no_settings_file",
        ),
    ] {
        let agent = create(&office, &mut client, name, command).await;
        client.start(&agent).await;
        wait_for_session(&office, &agent).await;
        expected.push((name, agent, code));
    }
    client.set_setting("hook_status", "off").await;
    let hook_off = create(&office, &mut client, "Ei", "claude").await;
    client.start(&hook_off).await;
    wait_for_session(&office, &hook_off).await;
    expected.push(("Ei", hook_off, "hook_status_off"));

    for period in ["hours6", "today", "days7", "days30"] {
        let result = list(&mut client, period).await;
        assert_eq!(result["total"], json!({"counted": 0, "cache_read": 0}));
        assert_eq!(result["uncounted_agents"], 5, "{period}");
        for (name, _, code) in &expected {
            assert_no_reading(row(&result, name), code);
        }
    }
    for (name, agent, code) in &expected {
        let view = agent_view(&mut client, agent).await;
        let session = &view["session"];
        assert_eq!(session["state"], "no_source", "{name}");
        assert_eq!(session["reason"]["code"], *code, "{name}");
        assert_eq!(session["counted"], 0, "{name}");
        assert_eq!(session["cache_read"], 0, "{name}");
        assert_eq!(session["context"], Value::Null, "{name}");
        assert!(session["context_reason"]["code"].is_string(), "{name}");
        assert_eq!(view["days"], json!([]), "{name}");
    }
    office.serving.stop().await;
}

/// One turn as the CLI's hooks report it. It finishes, and the status
/// follows both reports, within the turn limit (0024).
async fn finish_turn(client: &mut Client, running: &Running, extra_fields: &str) {
    let started = Instant::now();
    let prompt = running
        .poster
        .report("UserPromptSubmit", extra_fields)
        .await;
    assert_eq!(prompt, 200);
    wait_for_status_within(client, &running.agent, "working", started).await;
    let stopped = running.poster.report("Stop", extra_fields).await;
    assert_eq!(stopped, 200);
    wait_for_status_within(client, &running.agent, "waiting_for_input", started).await;
}

async fn wait_for_status_within(client: &mut Client, agent: &str, wanted: &str, started: Instant) {
    while client.status_of(agent).await != wanted {
        assert!(
            started.elapsed() < TURN_LIMIT,
            "the agent did not become {wanted} within {TURN_LIMIT:?}"
        );
        tokio::time::sleep(POLL).await;
    }
    assert!(started.elapsed() < TURN_LIMIT, "{wanted} came too late");
}

async fn wait_for_reason(client: &mut Client, agent: &str, code: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let view = agent_view(client, agent).await;
        if view["session"]["reason"]["code"] == code {
            return view;
        }
        assert!(Instant::now() < deadline, "no reason {code}: {view}");
        tokio::time::sleep(POLL).await;
    }
}

/// How a record is spoiled before the session reports its turns.
#[derive(Clone, Copy)]
enum Spoil {
    NoRecord,
    LinkToFileOutside,
    LinkToOtherSessionRecord,
    HardLinkToSignInFile,
    UnknownForm,
}

fn spoil(case: Spoil, office: &Office, running: &Running, record: &Path, outside: &Path) {
    let plan = running
        .session
        .plan
        .as_ref()
        .expect("a plan")
        .folder
        .clone();
    let calls = [call_line("planted", 999, 0)];
    std::fs::create_dir_all(record.parent().expect("parent")).expect("project folder");
    match case {
        Spoil::NoRecord => {}
        Spoil::LinkToFileOutside => {
            let target = outside.join("outside.jsonl");
            append(&target, &calls);
            symlink(&target, record).expect("link");
        }
        Spoil::LinkToOtherSessionRecord => {
            let other = running.record(office, &cli_id(900));
            append(&other, &calls);
            symlink(&other, record).expect("link");
        }
        Spoil::HardLinkToSignInFile => {
            let sign_in = plan.join(".credentials.json");
            append(&sign_in, &calls);
            std::fs::hard_link(&sign_in, record).expect("hard link");
        }
        Spoil::UnknownForm => {
            let unknown = format!(
                r#"{{"type":"assistant","timestamp":"{MARKER}","message":{{"id":"u1","usage":{{"input_tokens":5,"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}}}}"#
            );
            append(record, &[unknown]);
        }
    }
}

#[tokio::test]
async fn a_spoiled_record_ends_no_turn_late_counts_nothing_and_says_no_reading_with_a_reason() {
    let office = open_office(&["claude"]).await;
    let outside = tempfile::tempdir().expect("outside folder");
    let mut client = office.client().await;
    let cases = [
        (Spoil::NoRecord, "not_yet"),
        (Spoil::LinkToFileOutside, "record_check_failed"),
        (Spoil::LinkToOtherSessionRecord, "record_check_failed"),
        (Spoil::HardLinkToSignInFile, "record_check_failed"),
        (Spoil::UnknownForm, "unknown_form"),
    ];
    for (number, (case, code)) in cases.into_iter().enumerate() {
        let name = format!("Agent{number}");
        let agent = create(&office, &mut client, &name, "claude").await;
        let running = start(&office, &mut client, &agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
        let cli = cli_id(u32::try_from(number).expect("small") + 1);
        spoil(
            case,
            &office,
            &running,
            &running.record(&office, &cli),
            outside.path(),
        );
        let extra = format!(r#""session_id":"{cli}""#);
        for _ in 0..TURNS_PER_CASE {
            finish_turn(&mut client, &running, &extra).await;
        }

        let view = wait_for_reason(&mut client, &agent, code).await;

        assert_eq!(view["session"]["counted"], 0, "{name}");
        assert_eq!(view["session"]["state"], "stale", "{name}");
        let result = list(&mut client, "hours6").await;
        assert_no_reading(row(&result, &name), code);
        let shown = format!("{view}{result}");
        assert!(!shown.contains(MARKER), "{shown}");
        assert!(!office.serving.office.log_text().contains(MARKER));
        stop(&office, &mut client, &agent).await;
    }
    assert_eq!(
        database(&office)
            .query_row("SELECT COUNT(*) FROM usage_hours", [], |row| {
                row.get::<_, i64>(0)
            })
            .expect("count"),
        0
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn forged_reports_make_the_office_open_no_named_file_and_count_no_other_session() {
    let office = open_office(&["claude"]).await;
    let elsewhere = tempfile::tempdir().expect("other folder");
    let mut client = office.client().await;
    let honest = create(&office, &mut client, "Bo", "claude").await;
    let honest_running = start(&office, &mut client, &honest).await;
    let honest_cli = cli_id(2);
    honest_running
        .count(&office, &honest_cli, ("m1", 50, 0), 50)
        .await;
    let forger = create(&office, &mut client, "Ana", "claude").await;
    let running = start(&office, &mut client, &forger).await;
    let plan = running
        .session
        .plan
        .as_ref()
        .expect("a plan")
        .folder
        .clone();
    let calls = [call_line("forged", 999, 0)];
    // Each file holds counted calls, so a read of it would show as tokens.
    let named = [
        plan.join(".credentials.json"),
        elsewhere.path().join(".claude.json"),
        elsewhere
            .path()
            .join("other-config")
            .join(".credentials.json"),
        honest_running.record(&office, &honest_cli),
    ];
    for path in &named[..3] {
        append(path, &calls);
    }
    let own_cli = cli_id(1);
    client.wait_for_status(&forger, "waiting_for_input").await;

    for turn in 0..10 {
        let path = named[turn % named.len()].display();
        let fields =
            format!(r#""session_id":"{own_cli}","transcript_path":"{path}","cwd":"{path}""#);
        finish_turn(&mut client, &running, &fields).await;
    }

    let own = agent_view(&mut client, &forger).await;
    assert_eq!(own["session"]["counted"], 0, "{own}");
    // A report that carries the id of the honest session, which runs.
    let forged_id = format!(r#""session_id":"{honest_cli}""#);
    finish_turn(&mut client, &running, &forged_id).await;
    let blocked = wait_for_reason(&mut client, &honest, "record_check_failed").await;
    assert_eq!(blocked["session"]["counted"], 50, "last good numbers stay");
    assert_eq!(
        agent_view(&mut client, &forger).await["session"]["counted"],
        0
    );

    stop(&office, &mut client, &forger).await;
    append(
        &honest_running.record(&office, &honest_cli),
        &[call_line("m2", 20, 0)],
    );
    let stopped = honest_running
        .poster
        .report("Stop", &format!(r#""session_id":"{honest_cli}""#))
        .await;
    assert_eq!(stopped, 200);
    let usage = &office.serving.office.services.usage;
    let id = agent_id(&honest);
    wait_for("the honest session to count again", || {
        usage
            .session_usage(id)
            .filter(|session| session.counted == 70 && session.state == ReadingState::Counting)
    })
    .await;
    stop(&office, &mut client, &honest).await;
    let sum: i64 = database(&office)
        .query_row("SELECT SUM(counted) FROM usage_hours", [], |row| row.get(0))
        .expect("sum");
    assert_eq!(sum, 70, "no call of a named file or twice");
    office.serving.stop().await;
}

/// A fake CLI that calls the helper once for each `(name, request, body)`
/// and keeps what it answered.
fn calling_script(records: &Path, calls: &[(&str, &str, &str)]) -> String {
    let folder = records.display();
    let mut body = String::new();
    for (name, kind, fields) in calls {
        let _ = write!(
            body,
            "{HELPER} agent-call {kind} '{fields}' > {folder}/{name}.out 2> {folder}/{name}.err\n\
             printf '%s' $? > {folder}/{name}.code\n"
        );
    }
    body.push_str("sleep 60\n");
    body
}

async fn helper_answer(records: &Path, name: &str) -> (String, Value) {
    let code = wait_for("the helper's exit code", || {
        std::fs::read_to_string(records.join(format!("{name}.code")))
            .ok()
            .filter(|text| !text.is_empty())
    })
    .await;
    let out = wait_for("the helper's answer", || {
        std::fs::read_to_string(records.join(format!("{name}.out")))
            .ok()
            .filter(|text| !text.is_empty())
    })
    .await;
    (code, serde_json::from_str(out.trim()).expect("json"))
}

#[tokio::test]
async fn an_agent_asking_for_the_usage_list_or_an_agent_view_is_refused_and_recorded() {
    let office = open_office(&[]).await;
    let any_agent = "00000000-0000-0000-0000-000000000001";
    office.clis.add(
        "test-cli",
        &calling_script(
            office.records_path(),
            &[
                ("list", "usage.list", r#"{"period":"days7"}"#),
                (
                    "agent",
                    "usage.agent",
                    &format!(r#"{{"agent_id":"{any_agent}"}}"#),
                ),
            ],
        ),
    );
    let mut client = office.client().await;
    let caller = create(&office, &mut client, "Ana", "test-cli").await;
    client.start(&caller).await;

    for name in ["list", "agent"] {
        let (code, answer) = helper_answer(office.records_path(), name).await;
        assert_ne!(code, "0", "{name}");
        assert_eq!(answer["error"]["code"], "refused", "{answer}");
        assert!(answer.get("result").is_none(), "{answer}");
    }

    let actions = client
        .ask("agent.actions", json!({"agent_id": caller}))
        .await;
    let refused = actions["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == "refused")
        .count();
    assert_eq!(refused, 2, "{actions}");
    office.serving.stop().await;
}

/// What the office records for the person, as one text.
async fn record_snapshot(client: &mut Client, agent: &str) -> String {
    let office_actions = client.ask("office.actions", json!({})).await;
    let agent_actions = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    let notifications = client.ask("notification.list", json!({})).await;
    let needs_you = client.ask("needs_you.list", json!({})).await;
    // The request ids differ from one call to the next; the results do not.
    [office_actions, agent_actions, notifications, needs_you]
        .iter()
        .map(|answer| answer["result"].to_string())
        .collect()
}

async fn settled_snapshot(client: &mut Client, agent: &str) -> String {
    let mut last = record_snapshot(client, agent).await;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        tokio::time::sleep(Duration::from_millis(300)).await;
        let next = record_snapshot(client, agent).await;
        if next == last || Instant::now() > deadline {
            return next;
        }
        last = next;
    }
}

#[tokio::test]
async fn the_usage_requests_add_no_action_entry_notification_or_needs_you_item() {
    let office = open_office(&["claude"]).await;
    let mut client = office.client().await;
    let agent = create(&office, &mut client, "Ana", "claude").await;
    let running = start(&office, &mut client, &agent).await;
    running.count(&office, &cli_id(1), ("m1", 10, 1), 10).await;
    stop(&office, &mut client, &agent).await;
    let before = settled_snapshot(&mut client, &agent).await;

    for period in ["hours6", "today", "days7", "days30"] {
        list(&mut client, period).await;
    }
    agent_view(&mut client, &agent).await;

    assert_eq!(settled_snapshot(&mut client, &agent).await, before);
    office.serving.stop().await;
}
