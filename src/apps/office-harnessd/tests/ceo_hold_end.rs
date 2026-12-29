// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! A start of a CEO by the person ends the hold that the office put on it
//! (0118), against a real server and real agent-call connections.

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::{AgentRepository, SharedConnection};
use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use support::archive_office::{actions_named, credential_body, ok, place};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::{Caller, call, caller_of};

const CEO_CLI: &str = "claude";
const LEAD_CLI: &str = "lead-cli";
const BY_OFFICE: &str = "office";
const BY_PERSON: &str = "user";
const HOLD_REASON: &str = "kept awake: stopped trying after 3 short runs";
const CEO_HELD: &str = "the agent Chief is on hold";
const OFFICE_HELD: &str = "the office is on hold";
const DIRECTIVE_LIMIT: usize = 1;
const REFUSALS_BEFORE_HOLD: usize = 3;
const WAIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(100);

fn options() -> ServerOptions {
    ServerOptions {
        resume_check_period: Duration::from_secs(1),
        keep_awake_tick: Duration::from_millis(100),
        ..ServerOptions::default()
    }
}

/// A CEO and the lead below it. Each start of an agent writes a new
/// credential file, so `run_lead` and `wait_until_the_ceo_runs` read the live one.
struct Fixture {
    office: Office,
    client: Client,
    ceo: String,
    lead: String,
}

impl Fixture {
    /// The CEO ran once; nothing is held.
    async fn open() -> Self {
        let office = Office::open_with_options(FakeClis::new(), options()).await;
        for command in [CEO_CLI, LEAD_CLI] {
            let body = credential_body(office.records_path(), command, "echo ready");
            office.clis.add(command, &body);
        }
        let mut client = office.client().await;
        let ceo = client.create_agent(&office, "Chief", CEO_CLI, None).await;
        place(&office, &ceo, Role::Ceo, None);
        let lead = client.create_agent(&office, "Lead", LEAD_CLI, None).await;
        place(&office, &lead, Role::Lead, Some(&ceo));
        client.start(&ceo).await;
        caller_of(office.records_path(), CEO_CLI).await;
        Self {
            office,
            client,
            ceo,
            lead,
        }
    }

    /// The same office after a restart, in which `set_by` holds `held` and the
    /// CEO has `status`. The office starts no CEO that is on hold.
    async fn restarted_with_hold(
        held: impl FnOnce(&Self) -> &str,
        set_by: &str,
        status: AgentStatus,
    ) -> Self {
        let fixture = Box::pin(Self::open()).await;
        let held = held(&fixture).to_owned();
        let Self {
            office,
            client,
            ceo,
            lead,
        } = fixture;
        drop(client);
        forget_credential(&office, CEO_CLI);
        let office = Box::pin(
            office.restart_editing(Leave::Normally, options(), |database| {
                store_hold(database, &held, set_by);
                set_status(database, &ceo, status);
            }),
        )
        .await;
        let client = office.client().await;
        Self {
            office,
            client,
            ceo,
            lead,
        }
    }

    async fn with_ceo_held_by(set_by: &str) -> Self {
        Box::pin(Self::restarted_with_hold(
            |fixture| &fixture.ceo,
            set_by,
            AgentStatus::Interrupted,
        ))
        .await
    }

    async fn run_lead(&mut self) -> Caller {
        self.client.start(&self.lead).await;
        caller_of(self.office.records_path(), LEAD_CLI).await
    }

    async fn held_agents(&mut self) -> Vec<Value> {
        ok(&mut self.client, "hold.list", json!({})).await["agents"]
            .as_array()
            .expect("holds")
            .clone()
    }

    /// `resume.start` answers before the CEO starts, so the end of the hold is
    /// waited for.
    async fn wait_until_no_agent_is_held(&mut self) {
        let deadline = Instant::now() + WAIT;
        while !self.held_agents().await.is_empty() {
            assert!(Instant::now() < deadline, "the hold never ended");
            tokio::time::sleep(POLL).await;
        }
    }

    /// The CEO breaks the limit of its directives until the office holds it.
    async fn break_the_limit(&mut self, ceo: &Caller) {
        let directive = json!({"target_agent_id": self.lead, "text": "go"});
        for _ in 0..DIRECTIVE_LIMIT + REFUSALS_BEFORE_HOLD {
            call(ceo, "directive.send", &directive).await;
        }
        let held = self.held_agents().await;
        assert_eq!(held.len(), 1, "{held:?}");
        let reason = held[0]["reason"].as_str().expect("reason");
        assert!(reason.contains("directives sent by one agent"), "{reason}");
    }

    async fn limit_notices(&mut self) -> usize {
        ok(&mut self.client, "notification.list", json!({}))
            .await
            .as_array()
            .expect("notifications")
            .iter()
            .filter(|notice| notice["event"] == "auto_hold" && notice["agent_id"] == self.ceo)
            .count()
    }

    async fn wait_until_the_ceo_runs(&self) -> Caller {
        caller_of(self.office.records_path(), CEO_CLI).await
    }

    /// The result of the newest run once the schedule has `count` runs.
    async fn wait_for_run(&mut self, schedule: &Value, count: usize) -> String {
        let deadline = Instant::now() + WAIT;
        loop {
            let history = ok(
                &mut self.client,
                "schedule.history",
                json!({"schedule_id": schedule}),
            )
            .await;
            let runs = history["runs"].as_array().expect("runs").clone();
            if runs.len() == count
                && let Some(result) = runs[0]["result"].as_str()
            {
                return result.to_owned();
            }
            assert!(Instant::now() < deadline, "no run {count}: {runs:?}");
            tokio::time::sleep(POLL).await;
        }
    }
}

fn forget_credential(office: &Office, command: &str) {
    std::fs::remove_file(office.records_path().join(format!("{command}.env")))
        .expect("the credential of the last session");
}

fn store_hold(database: &Path, agent: &str, set_by: &str) {
    Connection::open(database)
        .expect("database")
        .execute(
            "INSERT INTO hierarchy_holds (scope, set_by, reason, since) VALUES (?1, ?2, ?3, 1)",
            params![agent, set_by, HOLD_REASON],
        )
        .expect("hold");
}

fn stored_holds(office: &Office) -> i64 {
    Connection::open(office.serving.office.config.database_path())
        .expect("database")
        .query_row("SELECT count(*) FROM hierarchy_holds", [], |row| row.get(0))
        .expect("count")
}

fn set_status(database: &Path, agent: &str, status: AgentStatus) {
    let connection = Connection::open(database).expect("database");
    AgentRepository::new(SharedConnection::new(connection))
        .update_status(agent.parse().expect("agent id"), status)
        .expect("status");
}

fn report() -> Value {
    json!({"kind": "done", "text": "hello"})
}

fn refusal(answer: &Value) -> &str {
    let (code, message) = error_text(answer);
    assert_eq!(code, "refused", "{answer}");
    message
}

/// FR-001: the start ends the hold as a release of the person does, and the
/// CEO and the lead below it can send again.
async fn assert_ends_the_hold(mut fixture: Fixture, kind: &str, fields: Value) {
    let lead = fixture.run_lead().await;
    assert_eq!(fixture.held_agents().await.len(), 1, "a start of the lead");
    let refused = call(&lead, "board.list", &json!({})).await;
    assert_eq!(refusal(&refused), CEO_HELD);
    let mut watcher = fixture.office.client().await;

    ok(&mut fixture.client, kind, fields).await;
    fixture.wait_until_no_agent_is_held().await;

    assert_eq!(stored_holds(&fixture.office), 0);
    let changed = watcher.next_event("hold.changed").await;
    assert_eq!(changed["agents"], json!([]), "{changed}");
    let released = actions_named(&mut fixture.client, &fixture.ceo, "release").await;
    assert_eq!(released.len(), 1, "{released:?}");
    assert_eq!(released[0]["actor"], "user", "{released:?}");
    let ceo = fixture.wait_until_the_ceo_runs().await;
    let sent = call(&lead, "report.send", &report()).await;
    assert_eq!(sent["ok"], true, "{sent}");
    let directive = json!({"target_agent_id": fixture.lead, "text": "go"});
    let sent = call(&ceo, "directive.send", &directive).await;
    assert_eq!(sent["ok"], true, "{sent}");
}

#[tokio::test]
async fn a_start_ends_the_hold_of_the_office() {
    let fixture = Box::pin(Fixture::with_ceo_held_by(BY_OFFICE)).await;
    let fields = json!({"agent_id": fixture.ceo});
    Box::pin(assert_ends_the_hold(fixture, "agent.start", fields)).await;
}

#[tokio::test]
async fn a_continue_of_a_session_ends_the_hold_of_the_office() {
    let mut fixture = Box::pin(Fixture::with_ceo_held_by(BY_OFFICE)).await;
    let sessions = fixture.client.sessions(&fixture.ceo).await;
    let fields = json!({"session_id": sessions[0]["id"]});
    Box::pin(assert_ends_the_hold(fixture, "session.continue", fields)).await;
}

#[tokio::test]
async fn a_resume_of_the_interrupted_ceo_ends_the_hold_of_the_office() {
    let fixture = Box::pin(Fixture::with_ceo_held_by(BY_OFFICE)).await;
    let fields = json!({"agent_ids": [fixture.ceo]});
    Box::pin(assert_ends_the_hold(fixture, "resume.start", fields)).await;
}

#[tokio::test]
async fn a_new_task_ends_the_hold_of_the_office() {
    let fixture = Box::pin(Fixture::with_ceo_held_by(BY_OFFICE)).await;
    let fields = json!({"agent_id": fixture.ceo});
    Box::pin(assert_ends_the_hold(fixture, "agent.new_task", fields)).await;
}

#[tokio::test]
async fn a_wake_ends_the_hold_of_the_office() {
    let fixture = Box::pin(Fixture::restarted_with_hold(
        |fixture| &fixture.ceo,
        BY_OFFICE,
        AgentStatus::Asleep,
    ))
    .await;
    let fields = json!({"agent_id": fixture.ceo});
    Box::pin(assert_ends_the_hold(fixture, "wake.start", fields)).await;
}

/// FR-001: a hold that the person set ends only by the person's release.
#[tokio::test]
async fn a_hold_of_the_person_stays_when_the_person_starts_the_ceo() {
    let mut fixture = Box::pin(Fixture::with_ceo_held_by(BY_PERSON)).await;
    let lead = fixture.run_lead().await;

    fixture.client.start(&fixture.ceo).await;
    fixture.wait_until_the_ceo_runs().await;

    assert_eq!(fixture.held_agents().await.len(), 1);
    let refused = call(&lead, "report.send", &report()).await;
    assert_eq!(refusal(&refused), CEO_HELD);
}

/// FR-001: the hold of the whole office is the person's, so it stays too.
#[tokio::test]
async fn the_office_hold_stays_when_the_hold_of_the_ceo_ends() {
    let mut fixture = Box::pin(Fixture::with_ceo_held_by(BY_OFFICE)).await;
    let lead = fixture.run_lead().await;
    ok(&mut fixture.client, "hold.set", json!({})).await;

    fixture.client.start(&fixture.ceo).await;
    fixture.wait_until_the_ceo_runs().await;

    assert_eq!(fixture.held_agents().await, Vec::<Value>::new());
    let refused = call(&lead, "report.send", &report()).await;
    assert_eq!(refusal(&refused), OFFICE_HELD);
}

/// The rule is for a CEO: another agent that the office put on hold stays on
/// hold until the release.
#[tokio::test]
async fn a_start_of_a_lead_that_the_office_holds_leaves_its_hold() {
    let mut fixture = Box::pin(Fixture::restarted_with_hold(
        |fixture| &fixture.lead,
        BY_OFFICE,
        AgentStatus::Stopped,
    ))
    .await;

    fixture.run_lead().await;

    let held = fixture.held_agents().await;
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held[0]["agent_id"], json!(fixture.lead));
}

/// A run of a schedule for an agent below the CEO is refused under the hold
/// and passes after the start.
#[tokio::test]
async fn a_schedule_of_an_agent_below_runs_again_after_the_start() {
    let mut fixture = Box::pin(Fixture::with_ceo_held_by(BY_OFFICE)).await;
    fixture.run_lead().await;
    let schedule = ok(
        &mut fixture.client,
        "schedule.save",
        json!({"name": "nightly", "text": "go", "target_agent_id": fixture.lead,
               "repeat": {"kind": "daily", "time": "03:00"}, "on": true}),
    )
    .await["schedule"]["id"]
        .clone();
    let run_now = json!({"schedule_id": schedule});
    ok(&mut fixture.client, "schedule.run_now", run_now.clone()).await;
    assert_eq!(fixture.wait_for_run(&schedule, 1).await, "refused");

    fixture.client.start(&fixture.ceo).await;
    ok(&mut fixture.client, "schedule.run_now", run_now).await;

    assert_ne!(fixture.wait_for_run(&schedule, 2).await, "refused");
}

/// A start that the office refuses changes nothing, here because the CEO runs.
/// A new task ends the hold after three broken limits too, and the limit still
/// works after it: the CEO is held again, with a new notice.
#[tokio::test]
async fn a_ceo_that_breaks_a_limit_is_held_again_after_the_start() {
    let mut fixture = Box::pin(Fixture::open()).await;
    fixture.run_lead().await;
    let limit = DIRECTIVE_LIMIT.to_string();
    fixture
        .client
        .set_setting("limit_directives_per_agent", &limit)
        .await;
    let ceo = fixture.wait_until_the_ceo_runs().await;
    fixture.break_the_limit(&ceo).await;
    assert_eq!(fixture.limit_notices().await, 1);
    let on_ceo = json!({"agent_id": fixture.ceo});

    let refused = fixture.client.ask("agent.start", on_ceo.clone()).await;
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(fixture.held_agents().await.len(), 1);

    forget_credential(&fixture.office, CEO_CLI);
    ok(&mut fixture.client, "agent.new_task", on_ceo).await;
    assert_eq!(fixture.held_agents().await, Vec::<Value>::new());

    let ceo = fixture.wait_until_the_ceo_runs().await;
    fixture.break_the_limit(&ceo).await;
    assert_eq!(fixture.limit_notices().await, 2);
}
