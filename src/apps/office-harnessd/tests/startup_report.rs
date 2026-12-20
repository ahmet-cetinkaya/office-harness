// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! The startup report (0088 FR-006, US4, SC-006): after a server start, the
//! first session of a CEO gets one queue entry that lists the interrupted and
//! asleep agents of its subtree, once the check period has passed.

mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::{AgentRepository, SharedConnection};
use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use rusqlite::Connection;
use serde_json::json;
use support::archive_office::{ok, place};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, wait_for};

const CHECK_PERIOD: Duration = Duration::from_secs(1);
const LONG_CHECK_PERIOD: Duration = Duration::from_secs(3);
/// Long enough for several keep-awake ticks and a full check period.
const QUIET_WINDOW: Duration = Duration::from_millis(2500);
const STATUS_WAIT: Duration = Duration::from_secs(20);
/// A typed report is written in pieces; this is longer than they take.
const TYPING_SETTLE: Duration = Duration::from_millis(700);
const RUNNING: [&str; 3] = ["starting", "working", "waiting_for_input"];
const REPORT_MARK: &str = "startup report:";
const REPORT_HEAD: &str = "[office] startup report: the server started; the office continues none of these agents by itself. Continue one with agent.resume, wake one with agent.wake.";
/// A line that an agent writes to its terminal, which no report may carry.
const TERMINAL_LINE: &str = "TERMINAL-LINE-OF-AGENT";
const MAX_LISTED: usize = 50;
const SECRET_NAME: &str = "REPORT_SECRET";
const SECRET_VALUE: &str = "s3cret-value-for-the-report";

fn options(check_period: Duration) -> ServerOptions {
    ServerOptions {
        resume_check_period: check_period,
        keep_awake_tick: Duration::from_millis(100),
        keep_awake_healthy_run: Duration::from_secs(60),
        ..ServerOptions::default()
    }
}

/// A CLI that writes what the office types into it to `typed`.
fn typing_body(typed: &Path) -> String {
    format!("echo ready\nstty raw echo\ncat >> {}\n", typed.display())
}

/// A CLI that keeps writing, so its agent never waits for input and nothing
/// is typed into it.
const BUSY_BODY: &str = "i=0; while :; do i=$((i+1)); echo \"tick $i\"; sleep 0.1; done";

fn running_body(runs: &Path) -> String {
    format!(
        "echo run >> {}\necho {TERMINAL_LINE}\nsleep 60",
        runs.display()
    )
}

fn set_status(database: &Path, agent: &str, status: AgentStatus) {
    let connection = Connection::open(database).expect("database");
    AgentRepository::new(SharedConnection::new(connection))
        .update_status(agent.parse().expect("agent id"), status)
        .expect("status");
}

/// A kept-awake CEO whose CLI types what the office types into a file, and
/// the agents of its office.
struct Fixture {
    office: Office,
    client: Client,
    ceo: String,
}

impl Fixture {
    async fn open(check_period: Duration) -> Self {
        let office = Office::open_with_options(FakeClis::new(), options(check_period)).await;
        office.clis.add(
            "ceo",
            &typing_body(&office.records_path().join("ceo.typed")),
        );
        let mut client = office.client().await;
        let ceo = client.create_agent(&office, "Ceo", "ceo", None).await;
        place(&office, &ceo, Role::Ceo, None);
        Self {
            office,
            client,
            ceo,
        }
    }

    fn records(&self) -> PathBuf {
        self.office.records_path().to_path_buf()
    }

    fn typed_of(&self, name: &str) -> String {
        std::fs::read_to_string(self.records().join(format!("{name}.typed")))
            .unwrap_or_default()
            .replace('\r', "\n")
    }

    fn ceo_typed(&self) -> String {
        self.typed_of("ceo")
    }

    fn reports_typed(&self) -> usize {
        self.ceo_typed().matches(REPORT_MARK).count()
    }

    /// A lead under the CEO, or a member under `parent`, that runs a CLI that
    /// writes `TERMINAL_LINE` and a line to its run log.
    async fn add_agent(&mut self, name: &str, role: Role, parent: &str, start: bool) -> String {
        let cli = format!("{}-cli", name.to_lowercase());
        let runs = self.records().join(format!("{name}.runs"));
        self.office.clis.add(&cli, &running_body(&runs));
        let agent = self
            .client
            .create_agent(&self.office, name, &cli, None)
            .await;
        place(&self.office, &agent, role, Some(parent));
        if start {
            self.client.start(&agent).await;
        }
        agent
    }

    async fn add_lead(&mut self, name: &str, start: bool) -> String {
        let ceo = self.ceo.clone();
        self.add_agent(name, Role::Lead, &ceo, start).await
    }

    fn runs_of(&self, name: &str) -> usize {
        std::fs::read_to_string(self.records().join(format!("{name}.runs")))
            .map_or(0, |runs| runs.lines().count())
    }

    async fn wait_running(&mut self, agent: &str) {
        let deadline = Instant::now() + STATUS_WAIT;
        while !RUNNING.contains(&self.client.status_of(agent).await.as_str()) {
            assert!(Instant::now() < deadline, "the agent never ran");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    async fn start_ceo(&mut self) {
        let ceo = self.ceo.clone();
        self.client.start(&ceo).await;
        self.wait_running(&ceo).await;
    }

    async fn restart(self, check_period: Duration, edit: impl FnOnce(&Path)) -> Self {
        let Self {
            office,
            client,
            ceo,
        } = self;
        drop(client);
        let office = Box::pin(office.restart_editing(
            support::office_client::Leave::Normally,
            options(check_period),
            edit,
        ))
        .await;
        let client = office.client().await;
        Self {
            office,
            client,
            ceo,
        }
    }

    /// The typed text once the report began to arrive and the typing settled.
    async fn wait_for_report(&self) -> String {
        wait_for("the startup report", || {
            (self.reports_typed() > 0).then_some(())
        })
        .await;
        tokio::time::sleep(TYPING_SETTLE).await;
        self.ceo_typed()
    }

    async fn status(&mut self, agent: &str) -> String {
        self.client.status_of(agent).await
    }
}

/// The lines of the report that list an agent.
fn agent_lines(typed: &str) -> Vec<String> {
    typed
        .lines()
        .filter(|line| line.starts_with("- "))
        .map(str::to_owned)
        .collect()
}

/// SC-006, US4/S3: three interrupted agents and one asleep agent give one
/// report with every field, no terminal line, and no start.
#[tokio::test]
async fn three_interrupted_and_one_asleep_agent_give_one_report_and_no_start() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    let mut agents = Vec::new();
    for name in ["Ana", "Ben", "Cy", "Dee"] {
        agents.push(fixture.add_lead(name, true).await);
    }
    for agent in &agents {
        fixture.wait_running(agent).await;
    }
    fixture.start_ceo().await;
    ok(
        &mut fixture.client,
        "hold.set",
        json!({"agent_id": agents[1]}),
    )
    .await;
    assert_eq!(fixture.reports_typed(), 0, "nothing to report yet");
    let asleep = agents[3].clone();

    let mut fixture = fixture
        .restart(CHECK_PERIOD, |database| {
            set_status(database, &asleep, AgentStatus::Asleep);
        })
        .await;
    let typed = fixture.wait_for_report().await;
    tokio::time::sleep(QUIET_WINDOW).await;

    let typed_now = fixture.ceo_typed();
    assert_eq!(typed_now.matches(REPORT_MARK).count(), 1, "{typed_now}");
    assert!(typed.contains(REPORT_HEAD), "{typed}");
    let lines = agent_lines(&typed_now);
    assert_eq!(lines.len(), 4, "{typed_now}");
    for (line, (name, status)) in lines.iter().zip([
        ("Ana", "interrupted"),
        ("Ben", "interrupted"),
        ("Cy", "interrupted"),
        ("Dee", "asleep"),
    ]) {
        assert!(
            line.starts_with(&format!(
                "- {name} (lead), {status}, task: no task, last session started 20"
            )),
            "{line}"
        );
        assert!(line.contains("Z, can continue: no, on hold: "), "{line}");
        assert!(
            line.ends_with(", waiting directives and reports: 0"),
            "{line}"
        );
    }
    assert!(lines[1].contains("on hold: yes"), "{}", lines[1]);
    assert!(lines[0].contains("on hold: no"), "{}", lines[0]);
    assert!(!typed_now.contains(TERMINAL_LINE), "{typed_now}");
    for (name, agent) in ["Ana", "Ben", "Cy", "Dee"].iter().zip(&agents) {
        assert_eq!(fixture.runs_of(name), 1, "{name} was started again");
        let status = fixture.status(agent).await;
        assert!(
            ["interrupted", "asleep"].contains(&status.as_str()),
            "{name}: {status}"
        );
    }
    fixture.office.serving.stop().await;
}

/// The report waits for the check period of the CEO's first session.
#[tokio::test]
async fn the_report_comes_only_after_the_check_period_of_the_first_session() {
    let mut fixture = Fixture::open(LONG_CHECK_PERIOD).await;
    fixture.add_lead("Ana", true).await;
    fixture.start_ceo().await;
    let mut fixture = fixture.restart(LONG_CHECK_PERIOD, |_| {}).await;
    let ceo = fixture.ceo.clone();
    fixture.wait_running(&ceo).await;

    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        fixture.reports_typed(),
        0,
        "the check period has not passed"
    );

    fixture.wait_for_report().await;
    fixture.office.serving.stop().await;
}

/// The trigger does not depend on who started the session: here the person
/// started it, with the keep-awake switch off.
#[tokio::test]
async fn the_report_also_comes_when_the_person_started_the_session() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    fixture.add_lead("Ana", true).await;
    fixture.start_ceo().await;
    let ceo = fixture.ceo.clone();
    ok(
        &mut fixture.client,
        "agent.keep_awake.set",
        json!({"agent_id": ceo, "on": false}),
    )
    .await;
    let mut fixture = fixture.restart(CHECK_PERIOD, |_| {}).await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.reports_typed(), 0, "the CEO did not run");

    fixture.start_ceo().await;

    let typed = fixture.wait_for_report().await;
    assert!(typed.contains("- Ana (lead), interrupted"), "{typed}");
    fixture.office.serving.stop().await;
}

/// One report for each server start, also when the CEO runs again.
#[tokio::test]
async fn no_second_report_comes_for_the_same_server_start() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    fixture.add_lead("Ana", true).await;
    fixture.start_ceo().await;
    let mut fixture = fixture.restart(CHECK_PERIOD, |_| {}).await;
    fixture.wait_for_report().await;
    let ceo = fixture.ceo.clone();

    let stopped = fixture
        .client
        .ask("agent.stop", json!({"agent_id": ceo}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    fixture.client.start(&ceo).await;
    fixture.wait_running(&ceo).await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.reports_typed(), 1, "{}", fixture.ceo_typed());
    fixture.office.serving.stop().await;
}

/// A report that no delivery typed is dropped by a server restart, and the
/// new start makes its own.
#[tokio::test]
async fn a_report_that_was_not_delivered_is_dropped_by_a_restart_and_a_new_one_comes() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    fixture.office.clis.add("ceo", BUSY_BODY);
    fixture.add_lead("Ana", true).await;
    fixture.start_ceo().await;
    let mut fixture = fixture.restart(CHECK_PERIOD, |_| {}).await;
    let ceo = fixture.ceo.clone();
    let waiting = wait_for_waiting_report(&mut fixture, &ceo).await;
    assert_eq!(waiting, 1);
    assert_eq!(fixture.reports_typed(), 0);

    let typing = typing_body(&fixture.records().join("ceo.typed"));
    fixture.office.clis.add("ceo", &typing);
    let fixture = fixture.restart(CHECK_PERIOD, |_| {}).await;

    fixture.wait_for_report().await;
    tokio::time::sleep(QUIET_WINDOW).await;
    assert_eq!(fixture.reports_typed(), 1, "{}", fixture.ceo_typed());
    fixture.office.serving.stop().await;
}

/// The number of startup reports in the waiting list of `agent`, once one
/// waits.
async fn wait_for_waiting_report(fixture: &mut Fixture, agent: &str) -> usize {
    let deadline = Instant::now() + STATUS_WAIT;
    loop {
        let listed = fixture
            .client
            .ask("directive.waiting.list", json!({"agent_id": agent}))
            .await;
        let count = listed["result"]["entries"].as_array().map_or(0, |entries| {
            entries
                .iter()
                .filter(|entry| entry["kind"] == "startup_report")
                .count()
        });
        if count > 0 || Instant::now() >= deadline {
            return count;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// 51 agents give 50 lines and "and 1 more".
#[tokio::test]
async fn fifty_one_agents_give_fifty_lines_and_one_more() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    let mut agents = Vec::new();
    for number in 0..=MAX_LISTED {
        let name = format!("Agent{number:02}");
        agents.push(fixture.add_lead(&name, false).await);
    }
    fixture.start_ceo().await;

    let fixture = fixture
        .restart(CHECK_PERIOD, |database| {
            for agent in &agents {
                set_status(database, agent, AgentStatus::Interrupted);
            }
        })
        .await;
    fixture.wait_for_report().await;
    tokio::time::sleep(QUIET_WINDOW).await;

    let lines = agent_lines(&fixture.ceo_typed());
    assert_eq!(lines.len(), MAX_LISTED + 1, "{lines:?}");
    assert_eq!(lines.last().map(String::as_str), Some("- and 1 more"));
    assert!(
        lines[0].contains("last session started never"),
        "{}",
        lines[0]
    );
    fixture.office.serving.stop().await;
}

/// A secret value in a task name is replaced in the report.
#[tokio::test]
async fn a_secret_value_in_a_task_name_is_replaced() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    let agent = fixture.add_lead("Ana", true).await;
    fixture.wait_running(&agent).await;
    fixture.start_ceo().await;
    let saved = support::secret_agents::save(&mut fixture.client, SECRET_NAME, SECRET_VALUE).await;
    assert_eq!(saved["ok"], true, "{saved}");

    let task_agent = agent.clone();
    let fixture = fixture
        .restart(CHECK_PERIOD, move |database| {
            insert_task(database, &task_agent, &format!("deploy {SECRET_VALUE}"));
        })
        .await;
    let typed = fixture.wait_for_report().await;
    tokio::time::sleep(QUIET_WINDOW).await;

    let typed = fixture.ceo_typed().max(typed);
    assert!(typed.contains("task: deploy "), "{typed}");
    assert!(!typed.contains(SECRET_VALUE), "{typed}");
    fixture.office.serving.stop().await;
}

fn insert_task(database: &Path, agent: &str, name: &str) {
    let connection = Connection::open(database).expect("database");
    connection
        .execute(
            "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', ?1, 1)",
            [name],
        )
        .expect("task");
    connection
        .execute(
            "INSERT INTO agent_task_sessions \
             (id, agent_id, task_id, session_name, name_in_cli, can_reopen, started_at, last_used_at) \
             VALUES ('7d2f1c9e-3a4b-4c5d-8e6f-0a1b2c3d4e5f', ?1, 'T-1', 'task', 0, 0, 1, 1)",
            [agent],
        )
        .expect("task session");
}

/// No interrupted or asleep agent in the subtree: no report.
#[tokio::test]
async fn no_report_comes_when_no_agent_is_interrupted_or_asleep() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    fixture.start_ceo().await;
    let mut fixture = fixture.restart(CHECK_PERIOD, |_| {}).await;
    let ceo = fixture.ceo.clone();
    fixture.wait_running(&ceo).await;

    tokio::time::sleep(QUIET_WINDOW).await;

    assert_eq!(fixture.reports_typed(), 0, "{}", fixture.ceo_typed());
    fixture.office.serving.stop().await;
}

/// The report goes to the CEO whose subtree it lists, and lists only that
/// subtree: a lead whose own member is interrupted gets none, and an agent
/// outside the tree is not listed.
#[tokio::test]
async fn a_report_goes_only_to_the_ceo_and_lists_only_its_subtree() {
    let mut fixture = Fixture::open(CHECK_PERIOD).await;
    let lead_cli_typed = fixture.records().join("lead.typed");
    fixture
        .office
        .clis
        .add("lead-cli", &typing_body(&lead_cli_typed));
    let ceo = fixture.ceo.clone();
    let lead = fixture
        .client
        .create_agent(&fixture.office, "Lead", "lead-cli", None)
        .await;
    place(&fixture.office, &lead, Role::Lead, Some(&ceo));
    fixture.add_agent("Mia", Role::Member, &lead, true).await;
    let stranger = fixture
        .client
        .create_agent(&fixture.office, "Stranger", "ceo", None)
        .await;
    fixture.start_ceo().await;
    let stranger_id = stranger.clone();

    let mut fixture = fixture
        .restart(CHECK_PERIOD, |database| {
            set_status(database, &stranger_id, AgentStatus::Interrupted);
        })
        .await;
    fixture.client.start(&lead).await;
    fixture.wait_running(&lead).await;
    let typed = fixture.wait_for_report().await;
    tokio::time::sleep(QUIET_WINDOW).await;

    assert!(typed.contains("- Mia (member), interrupted"), "{typed}");
    assert!(!fixture.ceo_typed().contains("Stranger"), "{typed}");
    assert!(!fixture.typed_of("lead").contains(REPORT_MARK));
    fixture.office.serving.stop().await;
}
