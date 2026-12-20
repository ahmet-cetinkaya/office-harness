// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The continue requests of a CEO agent (0074/FR-009, US4, SC-007) through a
//! real server, real agent sessions, and the real helper: `agent.resume` of an
//! interrupted descendant gives the result of the person's Resume on the same
//! fixture (continued, a new session with the reason, held), a running agent
//! and a stranger are refused and recorded, and `session.list` shows times
//! and task names, never terminal text.

mod support;

use std::time::Duration;

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::{AgentRepository, SharedConnection};
use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use support::archive_office::{place, running_placed};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, error_text, recording_body};
use support::secret_agents::{Caller, actions_of, call, kind_entries};

const CHECK_PERIOD: Duration = Duration::from_secs(2);
const RESULT_WAIT: Duration = Duration::from_secs(60);
const KEEPS_RUNNING: &str = "echo running; sleep 30";
const ENDS_AT_ONCE: &str = "echo 'the session cannot be continued'; exit 1";
const ALREADY_RUNNING: &str = "the agent is already running";
const NOT_INTERRUPTED: &str = "the agent is no longer interrupted";
const TASK_SESSION_ID: &str = "0b9d6b0e-6c9a-4d0e-9d3e-2f5a7a1c0001";
const TERMINAL_TEXT: &str = "terminal-line-0074";

/// The fake CLIs of a continue: `on_resume` runs for `--resume`, `on_new` for
/// a new session, and the first run of each agent ends at once so the test
/// can mark it interrupted.
struct Behavior<'a> {
    on_resume: &'a str,
    on_new: &'a str,
}

/// A running CEO whose descendants are made and resumed by the tests.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
}

/// What a resume came to: the names of its `resume.result` events, the reason
/// and the reason of the final one.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    names: Vec<String>,
    final_reason: Option<String>,
}

async fn fixture() -> Fixture {
    let office = Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            resume_check_period: CHECK_PERIOD,
            ..ServerOptions::default()
        },
    )
    .await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
    }
}

/// The body of the `claude` stand-in, which the adapters know as a CLI that
/// can continue. Each agent's first run is told apart by its call credential.
fn resumable_body(office: &Office, behavior: &Behavior) -> String {
    let records = office.records_path().display();
    recording_body(
        office.records_path(),
        &format!(
            "cd {records}\nagent=${{OFFICE_HARNESS_AGENT_TOKEN%%:*}}\nif [ ! -e done-$agent ]; then : > done-$agent; echo {TERMINAL_TEXT}; exit 0; fi\ncase \"$1\" in --resume) {};; *) {};; esac",
            behavior.on_resume, behavior.on_new
        ),
    )
}

fn mark_interrupted(office: &Office, agent: &str) {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
    AgentRepository::new(SharedConnection::new(connection))
        .update_status(agent.parse().expect("agent id"), AgentStatus::Interrupted)
        .expect("interrupted");
}

impl Fixture {
    /// A lead under the CEO whose first run has ended and that a restart
    /// left interrupted.
    async fn interrupted_member(&mut self, name: &str, behavior: &Behavior<'_>) -> String {
        self.office
            .clis
            .add("claude", &resumable_body(&self.office, behavior));
        let agent = self
            .client
            .create_agent(&self.office, name, "claude", None)
            .await;
        place(&self.office, &agent, Role::Lead, Some(&self.ceo_id));
        self.client.start(&agent).await;
        self.client.wait_for_status(&agent, "exited").await;
        mark_interrupted(&self.office, &agent);
        agent
    }

    /// The person's Resume of one agent, followed to its final result.
    async fn person_resumes(&mut self, agent: &str) -> Outcome {
        let request = self
            .client
            .send("resume.start", json!({"agent_ids": [agent]}))
            .await;
        let outcome = self.outcome_of(agent).await;
        let answer = self.client.answer_of(request).await;
        assert_eq!(answer["ok"], true, "{answer}");
        outcome
    }

    /// The CEO's continue of one agent, followed to its final result.
    async fn ceo_resumes(&mut self, agent: &str) -> Outcome {
        let answer = call(&self.ceo, "agent.resume", &json!({"agent_id": agent})).await;
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["result"]["order"], json!([agent]), "{answer}");
        self.outcome_of(agent).await
    }

    async fn outcome_of(&mut self, agent: &str) -> Outcome {
        let mut names = Vec::new();
        loop {
            let event = tokio::time::timeout(RESULT_WAIT, self.client.next_event("resume.result"))
                .await
                .expect("a resume result");
            if event["agent_id"] != agent {
                continue;
            }
            names.push(event["result"].as_str().expect("result").to_owned());
            if event["is_final"] == true {
                return Outcome {
                    names,
                    final_reason: event["reason"].as_str().map(str::to_owned),
                };
            }
        }
    }

    async fn holds_of(&mut self, agent: &str) -> usize {
        let holds = self.client.ask("hold.list", json!({})).await;
        holds["result"]["agents"]
            .as_array()
            .expect("holds")
            .iter()
            .filter(|hold| hold["agent_id"] == agent)
            .count()
    }

    async fn refusals(&mut self) -> Vec<Value> {
        let entries = actions_of(&mut self.client, &self.ceo_id).await;
        kind_entries(&entries, "refused")
            .into_iter()
            .cloned()
            .collect()
    }
}

/// SC-007, continued: the CEO's continue and the person's Resume both
/// continue the last session.
#[tokio::test]
async fn a_continue_of_the_ceo_gives_the_result_of_the_persons_resume_when_the_session_continues() {
    let mut fixture = fixture().await;
    let behavior = Behavior {
        on_resume: KEEPS_RUNNING,
        on_new: KEEPS_RUNNING,
    };
    let by_person = fixture.interrupted_member("Ana", &behavior).await;
    let by_ceo = fixture.interrupted_member("Bo", &behavior).await;

    let person = fixture.person_resumes(&by_person).await;
    let ceo = fixture.ceo_resumes(&by_ceo).await;

    assert_eq!(person.names, ["checking", "continued"]);
    assert_eq!(ceo, person);
    let entries = actions_of(&mut fixture.client, &by_ceo).await;
    let continued = kind_entries(&entries, "continue");
    assert_eq!(continued.len(), 1, "{entries:?}");
    assert_eq!(continued[0]["actor"], format!("agent:{}", fixture.ceo_id));
    fixture.office.serving.stop().await;
}

/// SC-007, new session: a refused continue gives one new session with the
/// same reason as the person's Resume.
#[tokio::test]
async fn a_refused_continue_of_the_ceo_starts_a_new_session_with_the_reason_of_the_persons_resume()
{
    let mut fixture = fixture().await;
    let behavior = Behavior {
        on_resume: ENDS_AT_ONCE,
        on_new: KEEPS_RUNNING,
    };
    let by_person = fixture.interrupted_member("Ana", &behavior).await;
    let by_ceo = fixture.interrupted_member("Bo", &behavior).await;

    let person = fixture.person_resumes(&by_person).await;
    let ceo = fixture.ceo_resumes(&by_ceo).await;

    assert_eq!(person.names, ["checking", "checking", "new_session"]);
    assert!(
        person
            .final_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("the CLI ended")),
        "{person:?}"
    );
    assert_eq!(ceo, person);
    let status = fixture.client.status_of(&by_ceo).await;
    assert!(
        ["starting", "working", "waiting_for_input"].contains(&status.as_str()),
        "{status}"
    );
    fixture.office.serving.stop().await;
}

/// SC-007, held: a new session that fails too holds the agent as it does for
/// the person's Resume.
#[tokio::test]
async fn a_continue_of_the_ceo_that_fails_twice_holds_the_agent_as_the_persons_resume_does() {
    let mut fixture = fixture().await;
    let behavior = Behavior {
        on_resume: ENDS_AT_ONCE,
        on_new: ENDS_AT_ONCE,
    };
    let by_person = fixture.interrupted_member("Ana", &behavior).await;
    let by_ceo = fixture.interrupted_member("Bo", &behavior).await;

    let person = fixture.person_resumes(&by_person).await;
    let ceo = fixture.ceo_resumes(&by_ceo).await;

    assert_eq!(person.names, ["checking", "checking", "held"]);
    assert_eq!(ceo.names, person.names);
    assert_eq!(fixture.holds_of(&by_person).await, 1);
    assert_eq!(fixture.holds_of(&by_ceo).await, 1);
    fixture.office.serving.stop().await;
}

/// A held target is refused by the lifecycle hold of the caller's request.
#[tokio::test]
async fn a_continue_of_a_held_agent_is_refused_by_the_hold_and_recorded() {
    let mut fixture = fixture().await;
    let behavior = Behavior {
        on_resume: KEEPS_RUNNING,
        on_new: KEEPS_RUNNING,
    };
    let agent = fixture.interrupted_member("Ana", &behavior).await;
    let held = fixture
        .client
        .ask("hold.set", json!({"agent_id": agent}))
        .await;
    assert_eq!(held["ok"], true, "{held}");

    let answer = call(&fixture.ceo, "agent.resume", &json!({"agent_id": agent})).await;

    let (code, message) = error_text(&answer);
    assert_eq!(code, "refused", "{answer}");
    assert!(message.contains("hold"), "{message}");
    assert_eq!(fixture.refusals().await.len(), 1);
    assert_eq!(fixture.client.status_of(&agent).await, "interrupted");
    fixture.office.serving.stop().await;
}

/// A running descendant is refused as already running, and the refusal is
/// recorded with the CEO as actor.
#[tokio::test]
async fn a_continue_of_a_running_descendant_is_refused_as_already_running() {
    let mut fixture = fixture().await;
    let (running, _) = running_placed(
        &fixture.office,
        &mut fixture.client,
        "runner",
        (Role::Lead, Some(&fixture.ceo_id)),
        "",
    )
    .await;

    let answer = call(&fixture.ceo, "agent.resume", &json!({"agent_id": running})).await;

    let (code, message) = error_text(&answer);
    assert_eq!(code, "refused", "{answer}");
    assert_eq!(message, ALREADY_RUNNING);
    let refusals = fixture.refusals().await;
    assert!(
        refusals.iter().any(|entry| entry["result"]
            .as_str()
            .is_some_and(|text| text.contains(ALREADY_RUNNING))),
        "{refusals:?}"
    );
    fixture.office.serving.stop().await;
}

/// DV-3: a continue works only on an interrupted descendant; a stopped one is
/// refused on the agent route with the reason and the refusal is recorded.
#[tokio::test]
async fn a_continue_of_a_stopped_descendant_is_refused_as_no_longer_interrupted() {
    let mut fixture = fixture().await;
    fixture.office.clis.add("sleeper", "sleep 60\n");
    let stopped = fixture
        .client
        .create_agent(&fixture.office, "Sleeper", "sleeper", None)
        .await;
    place(&fixture.office, &stopped, Role::Lead, Some(&fixture.ceo_id));

    let answer = call(&fixture.ceo, "agent.resume", &json!({"agent_id": stopped})).await;

    let (code, message) = error_text(&answer);
    assert_eq!(code, "refused", "{answer}");
    assert_eq!(message, NOT_INTERRUPTED);
    let refusals = fixture.refusals().await;
    assert!(
        refusals.iter().any(|entry| entry["result"]
            .as_str()
            .is_some_and(|text| text.contains(NOT_INTERRUPTED))),
        "{refusals:?}"
    );
    fixture.office.serving.stop().await;
}

/// An agent outside the subtree is refused with the subtree reason and the
/// refusal is recorded, for a continue and for the session list.
#[tokio::test]
async fn a_stranger_is_refused_for_a_continue_and_for_the_session_list() {
    let mut fixture = fixture().await;
    fixture.office.clis.add("stranger", "sleep 60\n");
    let stranger = fixture
        .client
        .create_agent(&fixture.office, "Stranger", "stranger", None)
        .await;
    let before = fixture.refusals().await.len();

    for kind in ["agent.resume", "session.list"] {
        let answer = call(&fixture.ceo, kind, &json!({"agent_id": stranger})).await;
        let (code, message) = error_text(&answer);
        assert_eq!(code, "refused", "{kind}: {answer}");
        assert!(
            message.contains("is not a descendant of"),
            "{kind}: {message}"
        );
    }

    assert_eq!(fixture.refusals().await.len(), before + 2);
    fixture.office.serving.stop().await;
}

/// The session list holds the times, the task name, and `can_reopen` of each
/// session, and no terminal text.
#[tokio::test]
async fn the_session_list_shows_times_task_names_and_can_reopen_and_no_terminal_text() {
    let mut fixture = fixture().await;
    let behavior = Behavior {
        on_resume: KEEPS_RUNNING,
        on_new: KEEPS_RUNNING,
    };
    let agent = fixture.interrupted_member("Ana", &behavior).await;
    attach_task_session(&fixture.office, &agent, "fix login");

    let answer = call(&fixture.ceo, "session.list", &json!({"agent_id": agent})).await;

    assert_eq!(answer["ok"], true, "{answer}");
    let sessions = answer["result"]["sessions"].as_array().expect("sessions");
    assert_eq!(sessions.len(), 1, "{answer}");
    let session = &sessions[0];
    assert!(session["started_at"].is_i64(), "{session}");
    assert!(session["ended_at"].is_i64(), "{session}");
    assert_eq!(session["task_id"], "T-1");
    assert_eq!(session["task_name"], "fix login");
    assert_eq!(session["can_reopen"], true);
    assert!(session["can_continue"].is_boolean(), "{session}");
    let text = answer.to_string();
    for forbidden in [
        "cli_session_id",
        "exit_result",
        "additions_snapshot",
        TERMINAL_TEXT,
    ] {
        assert!(!text.contains(forbidden), "{forbidden}: {text}");
    }
    fixture.office.serving.stop().await;
}

/// Gives the agent's only session a task session, as a task directive does.
fn attach_task_session(office: &Office, agent: &str, task_name: &str) {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .execute(
            "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', ?1, 1)",
            params![task_name],
        )
        .expect("task");
    connection
        .execute(
            "INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, name_in_cli, can_reopen, started_at, last_used_at) \
             VALUES (?1, ?2, 'T-1', 'task T-1', 0, 1, 1, 1)",
            params![TASK_SESSION_ID, agent],
        )
        .expect("task session");
    connection
        .execute(
            "UPDATE agent_sessions SET task_session_id = ?1 WHERE agent_id = ?2",
            params![TASK_SESSION_ID, agent],
        )
        .expect("link");
}

/// L1 of the security gate: the session list is refused under the office
/// hold and under a hold on the caller, as the board and schedule reads are.
#[tokio::test]
async fn a_session_list_under_the_office_hold_or_a_hold_on_the_caller_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let behavior = Behavior {
        on_resume: KEEPS_RUNNING,
        on_new: KEEPS_RUNNING,
    };
    let agent = fixture.interrupted_member("Ana", &behavior).await;
    let ceo_id = fixture.ceo_id.clone();

    for hold in [json!({}), json!({"agent_id": ceo_id})] {
        let set = fixture.client.ask("hold.set", hold.clone()).await;
        assert_eq!(set["ok"], true, "{set}");
        let before = fixture.refusals().await.len();

        let answer = call(&fixture.ceo, "session.list", &json!({"agent_id": agent})).await;

        let (code, message) = error_text(&answer);
        assert_eq!(code, "refused", "{hold}: {answer}");
        assert!(message.contains("on hold"), "{hold}: {message}");
        assert_eq!(fixture.refusals().await.len(), before + 1);
        let released = fixture.client.ask("hold.release", hold).await;
        assert_eq!(released["ok"], true, "{released}");
    }
    let answer = call(&fixture.ceo, "session.list", &json!({"agent_id": agent})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    fixture.office.serving.stop().await;
}
