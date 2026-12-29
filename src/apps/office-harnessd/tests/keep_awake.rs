// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! The keep-awake loop at protocol level (0088 FR-002 to FR-004): real
//! server restarts and fake CLIs, with the waits, the healthy run time, and
//! the check period made short.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::{AgentRepository, SharedConnection};
use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use rusqlite::Connection;
use serde_json::{Value, json};
use support::archive_office::{ok, place, restore};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Leave, Office, recording_body};
use support::session_runs::runs_of;

const PERSONA: &str = "Calm.";
const SERVER_START: &str = "kept awake: server start";
const ENDED_BY_ITSELF: &str = "kept awake: the CLI ended by itself";
const GAVE_UP: &str = "kept awake: stopped trying after 3 short runs";
const RUNNING: [&str; 3] = ["starting", "working", "waiting_for_input"];
const KEEPS_RUNNING: &str = "sleep 60";
/// Longer than the check period, shorter than the healthy run.
const RUNS_SHORT: &str = "sleep 2; exit 1";
const STATUS_WAIT: Duration = Duration::from_secs(20);
/// Long enough for several ticks, waits, and check periods of the options.
const QUIET_WINDOW: Duration = Duration::from_secs(3);
const HEALTHY_SOON: Duration = Duration::from_secs(1);

fn options() -> ServerOptions {
    options_with_waits([
        Duration::from_millis(300),
        Duration::from_millis(600),
        Duration::from_millis(900),
    ])
}

fn options_with_waits(keep_awake_waits: [Duration; 3]) -> ServerOptions {
    ServerOptions {
        resume_check_period: Duration::from_secs(1),
        keep_awake_tick: Duration::from_millis(100),
        keep_awake_waits: Box::leak(Box::new(keep_awake_waits)),
        keep_awake_healthy_run: Duration::from_secs(5),
        ..ServerOptions::default()
    }
}

/// A healthy run of 1 second, so a CEO that runs a little before each
/// restart is not counted as a short run.
fn options_with_quick_health() -> ServerOptions {
    ServerOptions {
        keep_awake_healthy_run: HEALTHY_SOON,
        ..options()
    }
}

/// An office with one CEO whose fake CLI writes a line for each run and then
/// does `rest`.
struct Fixture {
    office: Office,
    client: Client,
    ceo: String,
}

impl Fixture {
    async fn open(rest: &str) -> Self {
        Box::pin(Self::open_with(options(), rest)).await
    }

    async fn open_with(options: ServerOptions, rest: &str) -> Self {
        Box::pin(Self::open_with_records(options, |_| rest.to_owned())).await
    }

    /// As `open_with`, for a CLI whose text needs the records folder.
    async fn open_with_records(options: ServerOptions, rest: impl FnOnce(&Path) -> String) -> Self {
        let office = Office::open_with_options(FakeClis::new(), options).await;
        let runs = office.records_path().join("ceo-runs");
        let rest = rest(office.records_path());
        office.clis.add(
            "ceo",
            &format!("echo run >> '{}'\necho ready\n{rest}", runs.display()),
        );
        Box::pin(Self::with_ceo(office, "ceo")).await
    }

    /// A CEO whose CLI is a `claude` that can continue its last session: a
    /// new session ends at once, and a continue runs on.
    async fn open_continuing(options: ServerOptions) -> Self {
        Self::open_claude(options, "sleep 60", "exit 0").await
    }

    /// A CEO whose CLI is a `claude` that does `on_resume` for a continue
    /// and `on_new` for a new session, after it wrote a line to the run log.
    async fn open_claude(options: ServerOptions, on_resume: &str, on_new: &str) -> Self {
        let office = Office::open_with_options(FakeClis::new(), options).await;
        let records = office.records_path();
        let body = recording_body(
            records,
            &format!(
                "cd {}\ncase \"$1\" in --resume) echo continued >> ceo-runs; echo ready; {on_resume};; \
                 *) echo new >> ceo-runs; echo ready; {on_new};; esac",
                records.display()
            ),
        );
        office.clis.add("claude", &body);
        Box::pin(Self::with_ceo(office, "claude")).await
    }

    async fn with_ceo(office: Office, command: &str) -> Self {
        let mut client = office.client().await;
        let ceo = client.create_agent(&office, "Ceo", command, None).await;
        place(&office, &ceo, Role::Ceo, None);
        Self {
            office,
            client,
            ceo,
        }
    }

    async fn restart(self, options: ServerOptions, edit: impl FnOnce(&Path)) -> Self {
        self.restart_leaving(Leave::Normally, options, edit).await
    }

    async fn restart_leaving(
        self,
        leave: Leave,
        options: ServerOptions,
        edit: impl FnOnce(&Path),
    ) -> Self {
        let Self {
            office,
            client,
            ceo,
        } = self;
        drop(client);
        let office = office.restart_editing(leave, options, edit).await;
        let client = office.client().await;
        Self {
            office,
            client,
            ceo,
        }
    }

    /// The keep-awake row that the office stores for the CEO.
    fn stored_short_runs(&self) -> i64 {
        Connection::open(self.office.serving.office.config.database_path())
            .expect("database")
            .query_row(
                "SELECT short_runs FROM agent_keep_awake WHERE agent_id = ?1",
                [&self.ceo],
                |row| row.get(0),
            )
            .expect("a keep-awake row")
    }

    /// The `keep_awake_state` that `agent.list` shows for `agent`.
    async fn listed_state(&mut self, agent: &str) -> Value {
        let agents = ok(&mut self.client, "agent.list", json!({})).await;
        agents
            .as_array()
            .expect("agents")
            .iter()
            .find(|entry| entry["id"] == agent)
            .expect("the agent is listed")["keep_awake_state"]
            .clone()
    }

    fn run_log(&self) -> String {
        std::fs::read_to_string(self.office.records_path().join("ceo-runs")).unwrap_or_default()
    }

    fn runs(&self) -> usize {
        std::fs::read_to_string(self.office.records_path().join("ceo-runs"))
            .map_or(0, |runs| runs.lines().count())
    }

    async fn status(&mut self) -> String {
        self.client.status_of(&self.ceo).await
    }

    /// The status reads `starting` before the command has written its line of
    /// the run log, so a test that counts runs waits for the count itself.
    async fn wait_for_runs(&self, wanted: usize) {
        let deadline = Instant::now() + STATUS_WAIT;
        while self.runs() < wanted {
            assert!(Instant::now() < deadline, "the run log never held {wanted}");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    async fn wait_running(&mut self) {
        let deadline = Instant::now() + STATUS_WAIT;
        while !RUNNING.contains(&self.status().await.as_str()) {
            assert!(Instant::now() < deadline, "the CEO never ran again");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// The record entries of the office's keep-awake starts with `reason`.
    async fn kept_awake_entries(&mut self, reason: &str) -> Vec<Value> {
        ok(
            &mut self.client,
            "agent.actions",
            json!({"agent_id": self.ceo}),
        )
        .await
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["actor"] == "office" && entry["actor_label"] == reason)
        .cloned()
        .collect()
    }

    /// The record entry of a start follows its status, so a test that just
    /// saw the CEO run waits for the entries to reach `count`.
    async fn wait_for_kept_awake_entries(&mut self, reason: &str, count: usize) -> usize {
        let deadline = Instant::now() + STATUS_WAIT;
        loop {
            let found = self.kept_awake_entries(reason).await.len();
            if found >= count || Instant::now() >= deadline {
                return found;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// The notifications of one event kind.
    async fn notifications_of(&mut self, event: &str) -> Vec<Value> {
        ok(&mut self.client, "notification.list", json!({}))
            .await
            .as_array()
            .expect("notifications")
            .iter()
            .filter(|notice| notice["event"] == event && notice["agent_id"] == self.ceo.as_str())
            .cloned()
            .collect()
    }

    async fn holds_of_ceo(&mut self) -> Vec<Value> {
        ok(&mut self.client, "hold.list", json!({})).await["agents"]
            .as_array()
            .expect("holds")
            .iter()
            .filter(|hold| hold["agent_id"] == self.ceo)
            .cloned()
            .collect()
    }

    async fn hold_notices(&mut self, reason: &str) -> usize {
        ok(&mut self.client, "notification.list", json!({}))
            .await
            .as_array()
            .expect("notifications")
            .iter()
            .filter(|notice| notice["event"] == "resume_hold" && notice["detail"] == reason)
            .count()
    }

    async fn set_switch(&mut self, on: bool) {
        ok(
            &mut self.client,
            "agent.keep_awake.set",
            json!({"agent_id": self.ceo, "on": on}),
        )
        .await;
    }
}

fn set_status(database: &Path, agent: &str, status: AgentStatus) {
    let connection = Connection::open(database).expect("database");
    AgentRepository::new(SharedConnection::new(connection))
        .update_status(agent.parse().expect("agent id"), status)
        .expect("status");
}

/// US1/S1, SC-001, PB-4, and PB-6: each server stop marks the running CEO
/// interrupted, and each start continues it after the sweep, with one entry
/// that names the server start.
#[tokio::test]
async fn a_kept_awake_ceo_runs_again_after_each_of_five_server_restarts() {
    let mut fixture = Fixture::open_with(options_with_quick_health(), KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;

    for restart in 1..=5 {
        tokio::time::sleep(HEALTHY_SOON * 2).await;
        let ceo = fixture.ceo.clone();
        let mut was_interrupted = false;
        fixture = Box::pin(fixture.restart(options_with_quick_health(), |database| {
            was_interrupted = AgentRepository::new(SharedConnection::new(
                Connection::open(database).expect("database"),
            ))
            .find(ceo.parse().expect("agent id"))
            .expect("find")
            .is_some_and(|agent| agent.status == AgentStatus::Interrupted);
        }))
        .await;
        assert!(was_interrupted, "restart {restart}");

        fixture.wait_running().await;
        assert_eq!(
            fixture
                .wait_for_kept_awake_entries(SERVER_START, restart)
                .await,
            restart,
            "restart {restart}"
        );
    }
    fixture.wait_for_runs(6).await;
    assert_eq!(fixture.runs(), 6);
}

/// US1/S2: an asleep CEO is woken at the server start.
#[tokio::test]
async fn an_asleep_ceo_is_woken_at_the_server_start() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    let ceo = fixture.ceo.clone();

    let mut fixture = Box::pin(fixture.restart(options(), |database| {
        set_status(database, &ceo, AgentStatus::Asleep);
    }))
    .await;

    fixture.wait_running().await;
    assert_eq!(
        fixture.wait_for_kept_awake_entries(SERVER_START, 1).await,
        1
    );
}

/// US1/S4 and SC-003: the person's stop holds across a restart, and after
/// the person's start an end by itself leads to a keep-awake start.
#[tokio::test]
async fn a_ceo_that_the_person_stopped_stays_stopped_until_the_person_starts_it() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    fixture.wait_for_runs(1).await;
    ok(
        &mut fixture.client,
        "agent.stop",
        json!({"agent_id": fixture.ceo}),
    )
    .await;
    fixture
        .client
        .wait_for_status(&fixture.ceo, "stopped")
        .await;

    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.status().await, "stopped");
    assert_eq!(fixture.kept_awake_entries(SERVER_START).await.len(), 0);
    assert_eq!(fixture.runs(), 1);
}

/// US2, SC-002, and L2 of the plan gate: three short runs get three starts,
/// then the office gives up with one hold and one notice of the reason.
#[tokio::test]
async fn three_short_runs_get_three_starts_and_then_a_hold_with_one_notice() {
    let mut fixture = Fixture::open(RUNS_SHORT).await;
    fixture.client.start(&fixture.ceo).await;

    let deadline = Instant::now() + Duration::from_secs(40);
    while fixture.holds_of_ceo().await.is_empty() {
        assert!(Instant::now() < deadline, "the office never gave up");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.kept_awake_entries(ENDED_BY_ITSELF).await.len(), 3);
    assert_eq!(
        fixture.runs(),
        4,
        "the person's start and 3 keep-awake starts"
    );
    let holds = fixture.holds_of_ceo().await;
    assert_eq!(holds.len(), 1);
    assert_eq!(holds[0]["reason"], GAVE_UP, "{holds:?}");
    // The window shows a `resume_hold` notice as "was put on hold: <detail>".
    assert_eq!(fixture.hold_notices(GAVE_UP).await, 1);
}

/// 0118 SC-003: after the give-up the person's start ends the hold, and the
/// next end by itself leads to a keep-awake start again.
#[tokio::test]
async fn after_the_give_up_the_persons_start_keeps_the_ceo_awake_again() {
    let mut fixture = Fixture::open(RUNS_SHORT).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;
    next_state_event(&mut watcher, &fixture.ceo, Some("gave_up")).await;
    let deadline = Instant::now() + STATUS_WAIT;
    while fixture.holds_of_ceo().await.is_empty() {
        assert!(Instant::now() < deadline, "the office never held the CEO");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    fixture.client.start(&fixture.ceo).await;

    assert_eq!(fixture.holds_of_ceo().await, Vec::<Value>::new());
    assert_eq!(
        fixture
            .wait_for_kept_awake_entries(ENDED_BY_ITSELF, 4)
            .await,
        4
    );
}

/// SC-004: under the office hold the start waits; after the release it runs
/// within 10 seconds.
#[tokio::test]
async fn under_the_office_hold_the_start_waits_and_runs_after_the_release() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    ok(&mut fixture.client, "hold.set", json!({})).await;

    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.status().await, "interrupted");

    let released = Instant::now();
    ok(&mut fixture.client, "hold.release", json!({})).await;
    fixture.wait_running().await;

    assert!(released.elapsed() < Duration::from_secs(10));
    let entries = ok(
        &mut fixture.client,
        "agent.actions",
        json!({"agent_id": fixture.ceo}),
    )
    .await;
    assert_eq!(
        fixture.wait_for_kept_awake_entries(SERVER_START, 1).await,
        1,
        "{entries}"
    );
}

/// FR-002 and US3: with the switch off nothing starts; turned on, the CEO
/// starts within 10 seconds.
#[tokio::test]
async fn the_switch_turned_on_for_an_interrupted_ceo_starts_it() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.set_switch(false).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;

    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.status().await, "interrupted");

    let turned_on = Instant::now();
    fixture.set_switch(true).await;
    fixture.wait_running().await;

    assert!(turned_on.elapsed() < Duration::from_secs(10));
}

/// SC-012: server stops soon after each of 3 keep-awake starts count as
/// short runs; the 4th start makes no start and holds the CEO.
#[tokio::test]
async fn three_server_stops_soon_after_keep_awake_starts_end_in_a_hold() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;

    for restart in 1..=3 {
        fixture = Box::pin(fixture.restart(options(), |_| {})).await;
        fixture.wait_running().await;
        assert_eq!(
            fixture
                .wait_for_kept_awake_entries(SERVER_START, restart)
                .await,
            restart
        );
    }
    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.status().await, "interrupted");
    assert_eq!(fixture.kept_awake_entries(SERVER_START).await.len(), 3);
    let holds = fixture.holds_of_ceo().await;
    assert_eq!(holds.len(), 1, "{holds:?}");
    assert_eq!(holds[0]["reason"], GAVE_UP);
}

/// DV-3: a CEO whose keep-awake start still waits at the server stop is
/// started at the next server start, with the server start as reason.
#[tokio::test]
async fn a_start_that_waited_at_the_server_stop_runs_at_the_next_server_start() {
    let long_second_wait = options_with_waits([
        Duration::from_millis(300),
        Duration::from_secs(60),
        Duration::from_secs(60),
    ]);
    let mut fixture = Fixture::open_with(long_second_wait, RUNS_SHORT).await;
    fixture.client.start(&fixture.ceo).await;
    let deadline = Instant::now() + STATUS_WAIT;
    while fixture.kept_awake_entries(ENDED_BY_ITSELF).await.is_empty() {
        assert!(Instant::now() < deadline, "no keep-awake start");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    fixture.client.wait_for_status(&fixture.ceo, "failed").await;

    let mut fixture = Box::pin(fixture.restart(long_second_wait, |_| {})).await;
    fixture.wait_running().await;

    assert_eq!(
        fixture.wait_for_kept_awake_entries(SERVER_START, 1).await,
        1
    );
    assert_eq!(fixture.stored_short_runs(), 1, "the count is kept");
}

/// PB-1: the office starts no agent other than a kept-awake CEO.
#[tokio::test]
async fn another_interrupted_agent_stays_interrupted() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.office.clis.add("lead", KEEPS_RUNNING);
    let member = fixture
        .client
        .create_agent(&fixture.office, "Lead", "lead", None)
        .await;
    place(&fixture.office, &member, Role::Lead, Some(&fixture.ceo));
    fixture.client.start(&fixture.ceo).await;
    fixture.client.start(&member).await;
    fixture.wait_running().await;

    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    fixture.wait_running().await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.client.status_of(&member).await, "interrupted");
}

/// B2: the continue of a CEO whose CLI ended by itself goes through the
/// resume path, so the continued session keeps the office as actor and the
/// reason as label, and its record is a continue.
#[tokio::test]
async fn a_cli_that_ended_by_itself_is_continued_as_the_office_with_its_label() {
    let mut fixture = Fixture::open_continuing(options()).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.client.wait_for_status(&fixture.ceo, "exited").await;

    fixture.wait_running().await;

    fixture
        .wait_for_kept_awake_entries(ENDED_BY_ITSELF, 1)
        .await;
    let entries = fixture.kept_awake_entries(ENDED_BY_ITSELF).await;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["action"], "continue", "{entries:?}");
    fixture.wait_for_runs(2).await;
    assert_eq!(fixture.run_log(), "new\ncontinued\n");
}

/// SC-009: a process of the last session may still run, so the start pass
/// starts nothing and the person gets one notice of the kind
/// `keep_awake_waiting` that names the CEO, and none of the kind
/// `leftover_kept` from the loop.
#[tokio::test]
async fn a_leftover_process_gets_no_start_and_one_waiting_notice() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    fixture.wait_for_runs(1).await;

    let mut fixture = Box::pin(
        fixture.restart_leaving(Leave::ByCrash, options(), |database| {
            Connection::open(database)
                .expect("database")
                .execute("DELETE FROM agent_session_processes", [])
                .expect("no stored process");
        }),
    )
    .await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.status().await, "interrupted");
    assert_eq!(fixture.runs(), 1);
    let waiting = fixture.notifications_of("keep_awake_waiting").await;
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    assert_eq!(waiting[0]["agent_name"], "Ceo");
    assert!(
        waiting[0]["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("Ceo")),
        "{waiting:?}"
    );
    assert_eq!(fixture.notifications_of("leftover_kept").await.len(), 0);
}

/// US2/S3: a run longer than the healthy time starts the count again, so
/// the office keeps starting a CEO that always runs a while.
#[tokio::test]
async fn a_run_longer_than_the_healthy_time_never_leads_to_a_hold() {
    let mut fixture = Fixture::open_with(options_with_quick_health(), RUNS_SHORT).await;
    fixture.client.start(&fixture.ceo).await;

    let deadline = Instant::now() + Duration::from_secs(40);
    while fixture.runs() < 6 {
        assert!(Instant::now() < deadline, "the CEO was not started again");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }

    assert_eq!(fixture.holds_of_ceo().await.len(), 0);
}

/// SC-003: after the person's start, an end by itself leads to a keep-awake
/// start.
#[tokio::test]
async fn after_the_persons_start_an_end_by_itself_leads_to_a_start() {
    let mut fixture = Fixture::open(RUNS_SHORT).await;
    fixture.client.start(&fixture.ceo).await;
    ok(
        &mut fixture.client,
        "agent.stop",
        json!({"agent_id": fixture.ceo}),
    )
    .await;
    fixture
        .client
        .wait_for_status(&fixture.ceo, "stopped")
        .await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.kept_awake_entries(ENDED_BY_ITSELF).await.len(), 0);

    fixture.client.start(&fixture.ceo).await;

    assert_eq!(
        fixture
            .wait_for_kept_awake_entries(ENDED_BY_ITSELF, 1)
            .await,
        1
    );
}

/// FR-002: a switch turned off drops a start that waits.
#[tokio::test]
async fn the_switch_turned_off_drops_a_waiting_start() {
    let slow_first_wait = options_with_waits([
        Duration::from_secs(4),
        Duration::from_secs(60),
        Duration::from_secs(60),
    ]);
    let mut fixture = Fixture::open_with(slow_first_wait, RUNS_SHORT).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.client.wait_for_status(&fixture.ceo, "failed").await;

    fixture.set_switch(false).await;
    tokio::time::sleep(Duration::from_secs(7)).await;

    assert_eq!(fixture.runs(), 1);
    assert_eq!(fixture.kept_awake_entries(ENDED_BY_ITSELF).await.len(), 0);
}

/// An agent hold acts as the office hold: no start until the release.
#[tokio::test]
async fn under_an_agent_hold_the_start_waits_and_runs_after_the_release() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    ok(
        &mut fixture.client,
        "hold.set",
        json!({"agent_id": fixture.ceo}),
    )
    .await;

    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.status().await, "interrupted");

    ok(
        &mut fixture.client,
        "hold.release",
        json!({"agent_id": fixture.ceo}),
    )
    .await;
    fixture.wait_running().await;

    assert_eq!(
        fixture.wait_for_kept_awake_entries(SERVER_START, 1).await,
        1
    );
}

/// A CEO whose command ends at once is held by the resume hold after the
/// first keep-awake start, with one notice and no start after the hold.
#[tokio::test]
async fn a_command_that_ends_at_once_is_held_by_the_resume_hold_with_one_notice() {
    Box::pin(assert_held_when_the_command_ends_at_once(options())).await;
}

/// The same for a new CEO that the loop meets only after its command ended:
/// with a tick this long, the create, the start, and the end fall between
/// two rounds.
#[tokio::test]
async fn a_command_that_ends_before_the_loop_sees_the_ceo_is_held_too() {
    let slow_tick = ServerOptions {
        keep_awake_tick: Duration::from_secs(2),
        ..options()
    };
    Box::pin(assert_held_when_the_command_ends_at_once(slow_tick)).await;
}

async fn assert_held_when_the_command_ends_at_once(options: ServerOptions) {
    // On a slow machine a command that ends at once can take over a second,
    // and an end after the check period is no refused continue. The hold comes
    // with the end, so a long period does not slow the test.
    let options = ServerOptions {
        resume_check_period: Duration::from_secs(10),
        ..options
    };
    let mut fixture = Fixture::open_claude(options, "exit 1", "exit 0").await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;

    let deadline = Instant::now() + STATUS_WAIT;
    while fixture.holds_of_ceo().await.is_empty() {
        assert!(Instant::now() < deadline, "no hold");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.holds_of_ceo().await.len(), 1);
    assert_eq!(fixture.notifications_of("resume_hold").await.len(), 1);
    assert_eq!(fixture.run_log(), "new\ncontinued\nnew\n");
    let ceo = fixture.ceo.clone();
    let state = fixture.listed_state(&ceo).await;
    assert_eq!(state["state"], "held", "{state}");
    let reason = state["hold_reason"].as_str().expect("the hold's reason");
    assert!(reason.contains("the new session ended"), "{reason}");
    // The start of the person failed, so it notifies at once; the two tries
    // of the office only join the list (0088/FR-005, 0003/FR-006 d).
    assert_eq!(
        next_notice(&mut watcher, &ceo).await,
        notice("exited", LOUD)
    );
    assert_eq!(
        next_notices(&mut watcher, &ceo, 3).await,
        [
            notice("exited", QUIET),
            notice("failed", QUIET),
            notice("resume_hold", LOUD),
        ]
    );
}

const LOUD: bool = false;
const QUIET: bool = true;

fn notice(event: &str, is_quiet: bool) -> (String, bool) {
    (event.to_owned(), is_quiet)
}

/// The next notification about an end or a hold of `agent` that is told to the
/// clients: its event, and whether it sends no system notification. A wait
/// for input notifies as for every agent.
async fn next_notice(watcher: &mut Client, agent: &str) -> (String, bool) {
    loop {
        let created = watcher.next_event("notification.created").await;
        let row = &created["notification"];
        let event = row["event"].as_str().expect("event");
        if row["agent_id"] == agent && event != "waiting_for_input" {
            return notice(event, created["is_quiet"] == true);
        }
    }
}

/// The next `count` of them by name: the hold of a give-up can be told before
/// the end that led to it.
async fn next_notices(watcher: &mut Client, agent: &str, count: usize) -> Vec<(String, bool)> {
    let mut notices = Vec::new();
    while notices.len() < count {
        notices.push(next_notice(watcher, agent).await);
    }
    notices.sort();
    notices
}

/// 0088/FR-005: while the office tries, each failure only joins the list; the
/// one system notification is the hold of the give-up.
#[tokio::test]
async fn three_short_runs_send_one_system_notification_at_the_give_up() {
    let mut fixture = Fixture::open(RUNS_SHORT).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;

    let notices = next_notices(&mut watcher, &fixture.ceo, 5).await;

    let (hold, failures) = notices.split_last().expect("the hold");
    assert_eq!(*hold, notice("resume_hold", LOUD));
    assert_eq!(failures, vec![notice("failed", QUIET); 4]);
    let listed = fixture.notifications_of("failed").await;
    assert_eq!(listed.len(), 4);
    assert!(listed.iter().all(|row| row["read_at"].is_null()));
}

/// 0088/FR-005: a CEO that runs again on a later try sent no system
/// notification, and its failure is in the list.
#[tokio::test]
async fn a_ceo_that_comes_up_again_sends_no_system_notification() {
    let mut fixture = Fixture::open_claude(options(), KEEPS_RUNNING, RUNS_SHORT).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;

    let first = next_notice(&mut watcher, &fixture.ceo).await;
    fixture.wait_for_runs(2).await;
    fixture.wait_running().await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(first, notice("failed", QUIET));
    assert_eq!(fixture.notifications_of("failed").await.len(), 1);
    assert_eq!(fixture.notifications_of("resume_hold").await.len(), 0);
}

/// 0003/FR-006: only a kept-awake CEO has the exception; its keep-awake switch
/// does not count for a team lead.
#[tokio::test]
async fn a_failure_of_any_other_agent_notifies_at_once() {
    let mut fixture = Fixture::open(RUNS_SHORT).await;
    let mut watcher = fixture.office.client().await;
    let lead = fixture
        .client
        .create_agent(&fixture.office, "Lead", "ceo", None)
        .await;
    place(&fixture.office, &lead, Role::Lead, Some(&fixture.ceo));

    fixture.client.start(&lead).await;
    assert_eq!(
        next_notice(&mut watcher, &lead).await,
        notice("failed", LOUD)
    );

    fixture.set_switch(false).await;
    let ceo = fixture.ceo.clone();
    fixture.client.start(&ceo).await;
    assert_eq!(
        next_notice(&mut watcher, &ceo).await,
        notice("failed", LOUD)
    );
}

/// US2/S1: a CLI that cannot continue gets a new session, and the record
/// names why.
#[tokio::test]
async fn a_cli_that_cannot_continue_gets_a_new_session_with_the_reason() {
    let mut fixture = Fixture::open(RUNS_SHORT).await;
    fixture.client.start(&fixture.ceo).await;

    fixture
        .wait_for_kept_awake_entries(ENDED_BY_ITSELF, 1)
        .await;

    let entries = fixture.kept_awake_entries(ENDED_BY_ITSELF).await;
    assert_eq!(entries[0]["action"], "start", "{entries:?}");
    let detail = entries[0]["detail"].as_str().expect("detail");
    assert!(
        detail.contains("new session: the agent's command does not support continuing a session"),
        "{detail}"
    );
}

/// FR-004: an archived CEO gets no start, and a restored one waits for the
/// person's start.
#[tokio::test]
async fn an_archived_ceo_is_not_started_and_a_restored_one_waits_for_the_person() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    fixture.wait_for_runs(1).await;
    let archived = fixture.client.archive(&fixture.ceo).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.runs(), 1, "an archived CEO is not started");

    let restored = restore(&mut fixture.client, &fixture.ceo).await;
    assert_eq!(restored["ok"], true, "{restored}");
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.runs(), 1, "a restored CEO is not started at once");

    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    fixture.wait_for_runs(2).await;
    assert_eq!(fixture.runs(), 2);
}

/// FR-003: a start that the sign-in check refuses never reaches a running
/// status, which counts as a short run; after three the office holds the CEO.
#[tokio::test]
async fn a_sign_in_failure_counts_as_a_short_run_and_ends_in_a_hold() {
    let office = Office::open_with_options(FakeClis::new(), options()).await;
    let records = office.records_path().display().to_string();
    office.clis.add_with_status_answer(
        "claude",
        &format!(
            "if [ \"$1 $2\" = 'auth status' ]; then if [ -e {records}/not-signed ]; \
             then echo 'Not logged in.' >&2; exit 1; fi; exit 0; fi"
        ),
        &recording_body(
            office.records_path(),
            &format!("echo run >> {records}/ceo-runs; echo ready; exit 0"),
        ),
    );
    let mut fixture = Box::pin(Fixture::with_ceo(office, "claude")).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.client.wait_for_status(&fixture.ceo, "exited").await;
    std::fs::write(fixture.office.records_path().join("not-signed"), "").expect("marker");

    let deadline = Instant::now() + Duration::from_secs(40);
    while fixture.holds_of_ceo().await.is_empty() {
        assert!(Instant::now() < deadline, "the office never gave up");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }

    assert_eq!(fixture.runs(), 1, "no CLI ran after the sign-in failed");
    let entries = fixture.kept_awake_entries(ENDED_BY_ITSELF).await;
    assert!(!entries.is_empty(), "{entries:?}");
    assert_eq!(fixture.holds_of_ceo().await.len(), 1);
}

/// 0057: the office's own retry of a start whose options the CLI refused is
/// not an end by itself, so the loop starts nothing.
#[tokio::test]
async fn an_options_retry_is_not_an_end_by_itself() {
    let office =
        Office::open_with_options(FakeClis::new().with_cli_version("0.166.0"), options()).await;
    office
        .clis
        .add_codex_refusing_options(office.records_path(), Some("Error loading config.toml"));
    let mut fixture = Box::pin(Fixture::with_ceo(office, "codex")).await;

    fixture.client.start(&fixture.ceo).await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(runs_of(fixture.office.records_path()).len(), 2);
    assert_eq!(fixture.kept_awake_entries(ENDED_BY_ITSELF).await.len(), 0);
    assert_eq!(fixture.holds_of_ceo().await.len(), 0);
    let status = fixture.status().await;
    assert!(RUNNING.contains(&status.as_str()), "{status}");
}

/// PB-2: "Resume interrupted" skips a CEO that the loop already continued.
#[tokio::test]
async fn resume_start_skips_a_ceo_that_the_loop_already_continued() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    let mut fixture = Box::pin(fixture.restart(options(), |_| {})).await;
    fixture.wait_running().await;

    let plan = ok(&mut fixture.client, "resume.plan", json!({})).await;
    let planned = plan["agents"].as_array().expect("agents");
    assert!(
        planned
            .iter()
            .all(|entry| entry["agent_id"] != fixture.ceo.as_str()),
        "{plan}"
    );
    let mut watcher = fixture.office.client().await;
    ok(
        &mut fixture.client,
        "resume.start",
        json!({"agent_ids": [fixture.ceo]}),
    )
    .await;
    // The first starts of the loop may still report; the skip is its own.
    let skipped = tokio::time::timeout(STATUS_WAIT, async {
        loop {
            let event = watcher.next_event("resume.result").await;
            if event["agent_id"] == fixture.ceo.as_str() && event["result"] == "skipped" {
                return event;
            }
        }
    })
    .await;

    assert!(skipped.is_ok(), "no skipped result");
    fixture.wait_for_runs(2).await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.runs(), 2, "no second start");
}

/// The next `keep_awake.changed` event of `agent` whose state is `expected`
/// (`None` for a state of null), within the wait that a window allows.
async fn next_state_event(watcher: &mut Client, agent: &str, expected: Option<&str>) -> Value {
    let found = tokio::time::timeout(STATUS_WAIT, async {
        loop {
            let event = watcher.next_event("keep_awake.changed").await;
            let state = event["keep_awake_state"]["state"].as_str();
            if event["agent_id"] == agent && state == expected {
                return event;
            }
        }
    })
    .await;
    found.unwrap_or_else(|_| panic!("no keep_awake.changed event with the state {expected:?}"))
}

/// SC-011: the state follows awake, retry wait, and the next start, in the
/// list and in one event for each change.
#[tokio::test]
async fn the_state_follows_awake_retry_wait_and_starting_in_the_list_and_the_events() {
    let slow_first_wait = options_with_waits([
        Duration::from_secs(4),
        Duration::from_secs(60),
        Duration::from_secs(60),
    ]);
    let mut fixture = Fixture::open_with(slow_first_wait, RUNS_SHORT).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;

    let awake = next_state_event(&mut watcher, &fixture.ceo, Some("awake")).await;
    assert_eq!(awake["keep_awake_state"]["short_runs"], 0, "{awake}");
    assert_eq!(awake["keep_awake_state"]["next_start_at"], Value::Null);
    let waiting = next_state_event(&mut watcher, &fixture.ceo, Some("retry_wait")).await;
    assert!(
        waiting["keep_awake_state"]["next_start_at"].is_i64(),
        "{waiting}"
    );
    let ceo = fixture.ceo.clone();
    let listed = fixture.listed_state(&ceo).await;
    assert_eq!(listed, waiting["keep_awake_state"]);
    next_state_event(&mut watcher, &fixture.ceo, Some("starting")).await;
}

#[tokio::test]
async fn a_stopped_ceo_shows_stopped_by_the_person() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;

    ok(
        &mut fixture.client,
        "agent.stop",
        json!({"agent_id": fixture.ceo}),
    )
    .await;

    let event = next_state_event(&mut watcher, &fixture.ceo, Some("stopped_by_person")).await;
    // The dying session may report once more, so the list is read when the
    // stop has settled.
    tokio::time::sleep(QUIET_WINDOW).await;
    let ceo = fixture.ceo.clone();
    assert_eq!(fixture.listed_state(&ceo).await, event["keep_awake_state"]);
}

#[tokio::test]
async fn an_agent_hold_and_the_office_hold_show_held_and_office_held() {
    let slow_first_wait = options_with_waits([
        Duration::from_secs(60),
        Duration::from_secs(60),
        Duration::from_secs(60),
    ]);
    let mut fixture = Fixture::open_with(slow_first_wait, RUNS_SHORT).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;
    next_state_event(&mut watcher, &fixture.ceo, Some("retry_wait")).await;
    let ceo = fixture.ceo.clone();

    ok(&mut fixture.client, "hold.set", json!({"agent_id": ceo})).await;
    let held = next_state_event(&mut watcher, &ceo, Some("held")).await;
    assert_eq!(fixture.listed_state(&ceo).await, held["keep_awake_state"]);
    ok(
        &mut fixture.client,
        "hold.release",
        json!({"agent_id": ceo}),
    )
    .await;
    next_state_event(&mut watcher, &ceo, Some("retry_wait")).await;

    ok(&mut fixture.client, "hold.set", json!({})).await;
    let office_held = next_state_event(&mut watcher, &ceo, Some("office_held")).await;
    assert_eq!(
        fixture.listed_state(&ceo).await,
        office_held["keep_awake_state"]
    );
}

#[tokio::test]
async fn the_office_gives_up_and_the_state_says_so() {
    let mut fixture = Fixture::open(RUNS_SHORT).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;

    let event = next_state_event(&mut watcher, &fixture.ceo, Some("gave_up")).await;

    assert_eq!(event["keep_awake_state"]["short_runs"], 3, "{event}");
    let ceo = fixture.ceo.clone();
    assert_eq!(fixture.listed_state(&ceo).await, event["keep_awake_state"]);
}

#[tokio::test]
async fn a_leftover_process_shows_may_still_run() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.client.start(&fixture.ceo).await;
    fixture.wait_running().await;
    let mut fixture = Box::pin(
        fixture.restart_leaving(Leave::ByCrash, options(), |database| {
            Connection::open(database)
                .expect("database")
                .execute("DELETE FROM agent_session_processes", [])
                .expect("no stored process");
        }),
    )
    .await;
    tokio::time::sleep(QUIET_WINDOW).await;

    let ceo = fixture.ceo.clone();
    let listed = fixture.listed_state(&ceo).await;

    assert_eq!(listed["state"], "may_still_run", "{listed}");
}

/// FR-005: only a CEO with the switch on has a state.
#[tokio::test]
async fn a_member_and_a_ceo_with_the_switch_off_have_no_state() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.office.clis.add("lead", KEEPS_RUNNING);
    let member = fixture
        .client
        .create_agent(&fixture.office, "Lead", "lead", None)
        .await;
    place(&fixture.office, &member, Role::Lead, Some(&fixture.ceo));
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;
    next_state_event(&mut watcher, &fixture.ceo, Some("awake")).await;
    assert_eq!(fixture.listed_state(&member).await, Value::Null);

    fixture.set_switch(false).await;

    next_state_event(&mut watcher, &fixture.ceo, None).await;
    let ceo = fixture.ceo.clone();
    assert_eq!(fixture.listed_state(&ceo).await, Value::Null);
}

/// FR-003 and 0013/FR-006: a keep-awake start that succeeds gives the person
/// no notice, and its `resume.result` events reach every client.
#[tokio::test]
async fn a_successful_keep_awake_start_has_its_results_and_no_notification() {
    let mut fixture = Fixture::open_continuing(options()).await;
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;

    let mut results = Vec::new();
    loop {
        let event = tokio::time::timeout(STATUS_WAIT, watcher.next_event("resume.result"))
            .await
            .expect("a resume result");
        if event["agent_id"] != fixture.ceo.as_str() {
            continue;
        }
        let is_final = event["is_final"] == true;
        results.push(event["result"].as_str().unwrap_or_default().to_owned());
        if is_final {
            break;
        }
    }

    assert_eq!(results, ["checking", "continued"]);
    for event in [
        "resume_hold",
        "keep_awake_waiting",
        "leftover_kept",
        "failed",
    ] {
        assert_eq!(fixture.notifications_of(event).await.len(), 0, "{event}");
    }
}

/// The next event of `kind` whose agent object is `agent` and has the
/// persona `persona`, which tells it from the events of earlier changes.
async fn next_agent_event(watcher: &mut Client, kind: &str, agent: &str, persona: &str) -> Value {
    tokio::time::timeout(STATUS_WAIT, async {
        loop {
            let event = watcher.next_event(kind).await;
            if event["agent"]["id"] == agent && event["agent"]["persona"] == persona {
                return event;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("no {kind} event of {agent}"))
}

/// The protocol: the agent events that carry an agent object carry its
/// `keep_awake_state` too, null for a member.
#[tokio::test]
async fn the_agent_events_carry_the_keep_awake_state() {
    let mut fixture = Fixture::open(KEEPS_RUNNING).await;
    fixture.office.clis.add("lead", KEEPS_RUNNING);
    let member = fixture
        .client
        .create_agent(&fixture.office, "Lead", "lead", None)
        .await;
    place(&fixture.office, &member, Role::Lead, Some(&fixture.ceo));
    let mut watcher = fixture.office.client().await;
    fixture.client.start(&fixture.ceo).await;
    next_state_event(&mut watcher, &fixture.ceo, Some("awake")).await;

    fixture.set_switch(false).await;
    next_state_event(&mut watcher, &fixture.ceo, None).await;
    fixture.set_switch(true).await;
    next_state_event(&mut watcher, &fixture.ceo, Some("awake")).await;
    for agent in [&fixture.ceo, &member] {
        ok(
            &mut fixture.client,
            "agent.persona.set",
            json!({"agent_id": agent, "persona": PERSONA}),
        )
        .await;
    }

    let kind = "agent.definition.changed";
    let ceo_event = next_agent_event(&mut watcher, kind, &fixture.ceo, PERSONA).await;
    assert_eq!(ceo_event["agent"]["keep_awake_state"]["state"], "awake");
    let member_event = next_agent_event(&mut watcher, kind, &member, PERSONA).await;
    assert_eq!(member_event["agent"]["keep_awake_state"], Value::Null);
    assert!(member_event["agent"].get("keep_awake_state").is_some());
}
