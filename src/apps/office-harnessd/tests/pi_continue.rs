// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0053 T5 at protocol level: a person's pick, a bulk resume, and a wake of
//! a `pi` session continue it by its id after the office checked that `pi`
//! still stores it, with the fake `pi` behind a real socket. A session that
//! is gone is refused or replaced, one that the check cannot judge goes on
//! with a note, and a slow check holds no status of other agents.

mod support;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::{AgentRepository, SharedConnection};
use office_harnessd::server::ServerOptions;
use rusqlite::Connection;
use serde_json::{Value, json};
use support::fake_cli::{FakeClis, PiScript};
use support::office_client::{Client, Office, wait_for};
use support::session_runs::runs_of;

/// "hi" and Enter (byte 13), the line that makes the fake store its session.
const TYPED_LINE: &str = "aGkN";
const CHECK_PERIOD: Duration = Duration::from_secs(2);
const KEEPS_RUNNING: &str = "echo ready; sleep 30";
const LOST_REASON_START: &str = "pi no longer stores session ";
/// The check of the fake's folder that cannot read a settings file.
const BROKEN_SETTINGS: &str = "{ not json";
const REPLACED_NOTE: &str = "pi no longer stores the earlier session, so a new session started";
const UNCHECKED_NOTE_START: &str = "the office could not check that pi still stores this session: ";
/// What a continue of a check that holds a whole 10 seconds must not hold:
/// the status of another agent.
const STATUS_WAIT_LIMIT: Duration = Duration::from_secs(1);
/// How long the presence check of the slow tests takes, as the limit of the
/// real check does (0053 D6).
const CHECK_TIME: Duration = Duration::from_secs(10);
const OPTIONS_THAT_PICK_A_SESSION: [&str; 3] = ["--session", "--continue", "--resume"];

async fn open_office() -> Office {
    let office = Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            resume_check_period: CHECK_PERIOD,
            ..ServerOptions::default()
        },
    )
    .await;
    office
        .clis
        .add_pi_cli(office.records_path(), &PiScript::default());
    office
}

/// A `pi` agent that ran once, took a line so that the fake stored its
/// session, and was stopped. Returns the agent and the session's id.
async fn agent_with_stored_session(
    client: &mut Client,
    office: &Office,
    name: &str,
) -> (String, String) {
    let agent = client.create_agent(office, name, "pi", None).await;
    let before = runs_of(office.records_path()).len();
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent, "data": TYPED_LINE}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
    let id = wait_for("the stored session id", || {
        runs_of(office.records_path())
            .get(before)
            .and_then(|run| run.cli_session_id.clone())
    })
    .await;
    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    (agent, id)
}

fn mark(office: &Office, agent: &str, status: AgentStatus) {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
    AgentRepository::new(SharedConnection::new(connection))
        .update_status(agent.parse().expect("agent id"), status)
        .expect("status");
}

async fn latest_session_of(client: &mut Client, agent: &str) -> String {
    let sessions = client.sessions(agent).await;
    sessions[0]["id"].as_str().expect("session id").to_owned()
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

/// The hook state of `agent` once its latest start holds a note: the state
/// is made right after the start that the fake CLI records.
async fn hook_with_note_of(client: &mut Client, agent: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let hook = hook_of(client, agent).await;
        if !hook["note"].is_null() || Instant::now() >= deadline {
            return hook;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn actions_of(client: &mut Client, agent: &str) -> Vec<Value> {
    let answer = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    answer["result"].as_array().expect("entries").clone()
}

/// The newest entry of `action` in the agent's record.
async fn last_entry_of(client: &mut Client, agent: &str, action: &str) -> Value {
    actions_of(client, agent)
        .await
        .into_iter()
        .rfind(|entry| entry["action"] == action)
        .expect("an entry of the action")
}

/// The ids that the starts so far continued or stored, newest last.
fn started_ids(office: &Office) -> Vec<Option<String>> {
    runs_of(office.records_path())
        .iter()
        .map(|run| run.argument_after("--session-id").map(str::to_owned))
        .collect()
}

/// Waits until the fake has started `count` times.
async fn wait_for_starts(office: &Office, count: usize) {
    wait_for("the starts", || {
        (runs_of(office.records_path()).len() >= count).then_some(())
    })
    .await;
}

/// The fake `pi` has forgotten the session, as when a person deletes it.
fn lose_session(office: &Office, id: &str) {
    office.clis.delete_session(id);
}

fn break_settings(office: &Office) {
    let folder = Path::new(office.work_path()).join(".pi");
    fs::create_dir_all(&folder).expect("the settings folder");
    fs::write(folder.join("settings.json"), BROKEN_SETTINGS).expect("settings");
}

#[tokio::test]
async fn a_pick_continues_the_recorded_id_after_the_check_and_adds_no_note() {
    let office = open_office().await;
    let mut client = office.client().await;
    let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;
    let session = latest_session_of(&mut client, &agent).await;

    let answer = client
        .ask("session.continue", json!({"session_id": session}))
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    wait_for_starts(&office, 2).await;
    assert_eq!(started_ids(&office), [Some(id.clone()), Some(id)]);
    assert_eq!(hook_of(&mut client, &agent).await["note"], Value::Null);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_pick_of_a_session_that_pi_lost_is_refused_and_starts_nothing() {
    let office = open_office().await;
    let mut client = office.client().await;
    let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;
    let session = latest_session_of(&mut client, &agent).await;
    lose_session(&office, &id);

    let answer = client
        .ask("session.continue", json!({"session_id": session}))
        .await;

    assert_eq!(answer["ok"], false, "{answer}");
    let message = answer["error"]["message"].as_str().expect("message");
    assert!(
        message.starts_with(&format!("cannot be continued: {LOST_REASON_START}{id}")),
        "{message}"
    );
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(runs_of(office.records_path()).len(), 1);
    assert_eq!(client.status_of(&agent).await, "stopped");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_resume_of_a_session_that_pi_lost_starts_a_new_session_with_the_note_and_the_reason() {
    let office = open_office().await;
    let mut client = office.client().await;
    let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;
    mark(&office, &agent, AgentStatus::Interrupted);
    lose_session(&office, &id);

    let answer = client.ask("agent.resume", json!({"agent_id": agent})).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["continued"], false, "{answer}");
    wait_for_starts(&office, 2).await;
    let ids = started_ids(&office);
    assert!(ids[1].is_some() && ids[1] != Some(id.clone()), "{ids:?}");
    assert_eq!(
        hook_with_note_of(&mut client, &agent).await["note"],
        REPLACED_NOTE
    );
    let entry = last_entry_of(&mut client, &agent, "start").await;
    let detail = entry["detail"].as_str().expect("detail");
    assert!(
        detail.starts_with(&format!("new session: {LOST_REASON_START}{id}")),
        "{detail}"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_bulk_resume_of_a_session_that_pi_lost_starts_a_new_session_with_the_note() {
    let office = open_office().await;
    let mut client = office.client().await;
    let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;
    mark(&office, &agent, AgentStatus::Interrupted);
    lose_session(&office, &id);

    let request = client
        .send("resume.start", json!({"agent_ids": [agent]}))
        .await;
    let answer = client.answer_of(request).await;

    assert_eq!(answer["ok"], true, "{answer}");
    wait_for_starts(&office, 2).await;
    let ids = started_ids(&office);
    assert!(ids[1].is_some() && ids[1] != Some(id), "{ids:?}");
    assert_eq!(
        hook_with_note_of(&mut client, &agent).await["note"],
        REPLACED_NOTE
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_wake_of_a_session_that_pi_lost_starts_a_new_session_with_the_note_and_the_reason() {
    let office = open_office().await;
    let mut client = office.client().await;
    let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;
    mark(&office, &agent, AgentStatus::Asleep);
    lose_session(&office, &id);

    let request = client.send("wake.start", json!({"agent_id": agent})).await;
    let answer = client.answer_of(request).await;

    assert_eq!(answer["ok"], true, "{answer}");
    wait_for_starts(&office, 2).await;
    assert_eq!(
        hook_with_note_of(&mut client, &agent).await["note"],
        REPLACED_NOTE
    );
    let entry = last_entry_of(&mut client, &agent, "wake").await;
    let detail = entry["detail"].as_str().expect("detail");
    assert!(detail.starts_with("new session: "), "{detail}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_session_that_the_check_cannot_judge_is_continued_with_the_note_by_every_path() {
    for continuing in [Continuing::Pick, Continuing::Resume, Continuing::Wake] {
        let path = continuing.name();
        let office = open_office().await;
        let mut client = office.client().await;
        let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;
        break_settings(&office);
        let request = continuing.request_for(&mut client, &office, &agent).await;
        let answer = client.answer_of(request).await;

        assert_eq!(answer["ok"], true, "{path}: {answer}");
        wait_for_starts(&office, 2).await;
        assert_eq!(started_ids(&office)[1], Some(id), "{path}");
        let hook = hook_with_note_of(&mut client, &agent).await;
        let note = hook["note"].as_str().expect("a note");
        assert!(note.starts_with(UNCHECKED_NOTE_START), "{path}: {note}");
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn a_command_edited_to_choose_its_own_session_cannot_continue_and_says_why() {
    let office = open_office().await;
    let mut client = office.client().await;
    let (agent, _) = agent_with_stored_session(&mut client, &office, "Ana").await;
    let session = latest_session_of(&mut client, &agent).await;
    let edited = client
        .ask(
            "agent.update",
            json!({"agent_id": agent, "command": "pi --continue"}),
        )
        .await;
    assert_eq!(edited["ok"], true, "{edited}");

    let answer = client
        .ask("session.continue", json!({"session_id": session}))
        .await;

    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(
        answer["error"]["message"],
        "cannot be continued: the command chooses its own pi session, so the office cannot \
         continue it"
    );
    assert_eq!(runs_of(office.records_path()).len(), 1);
    office.serving.stop().await;
}

/// How a request that continues a session is sent.
#[derive(Clone, Copy)]
enum Continuing {
    Pick,
    Resume,
    BulkResume,
    Wake,
}

impl Continuing {
    fn name(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Resume => "resume",
            Self::BulkResume => "bulk resume",
            Self::Wake => "wake",
        }
    }
}

impl Continuing {
    /// The request that continues the stored session of `agent`, after the
    /// agent was put in the status that the request starts from.
    async fn request_for(self, client: &mut Client, office: &Office, agent: &str) -> u32 {
        match self {
            Self::Pick => {
                let session = latest_session_of(client, agent).await;
                client
                    .send("session.continue", json!({"session_id": session}))
                    .await
            }
            Self::Resume => {
                mark(office, agent, AgentStatus::Interrupted);
                client
                    .send("agent.resume", json!({"agent_id": agent}))
                    .await
            }
            Self::BulkResume => {
                mark(office, agent, AgentStatus::Interrupted);
                client
                    .send("resume.start", json!({"agent_ids": [agent]}))
                    .await
            }
            Self::Wake => {
                mark(office, agent, AgentStatus::Asleep);
                client.send("wake.start", json!({"agent_id": agent})).await
            }
        }
    }
}

/// The status of another agent is applied within a second while a continue
/// waits for a presence check that takes `CHECK_TIME` (SC-003).
async fn other_status_is_not_held_by(continuing: Continuing) {
    let office = Office::open_with_options(
        FakeClis::new().with_presence_delay(CHECK_TIME),
        ServerOptions {
            resume_check_period: CHECK_PERIOD,
            ..ServerOptions::default()
        },
    )
    .await;
    office
        .clis
        .add_pi_cli(office.records_path(), &PiScript::default());
    office.clis.add("worker", KEEPS_RUNNING);
    let mut client = office.client().await;
    let mut other_client = office.client().await;
    let (agent, _) = agent_with_stored_session(&mut client, &office, "Ana").await;
    let worker = client.create_agent(&office, "Bo", "worker", None).await;
    client.start(&worker).await;

    let began = Instant::now();
    let pending = continuing.request_for(&mut client, &office, &agent).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let stop_began = Instant::now();
    let stopped = other_client
        .ask("agent.stop", json!({"agent_id": worker}))
        .await;

    assert_eq!(stopped["ok"], true, "{stopped}");
    assert!(
        stop_began.elapsed() < STATUS_WAIT_LIMIT,
        "{:?}",
        stop_began.elapsed()
    );
    let answer = client.answer_of(pending).await;
    assert_eq!(answer["ok"], true, "{answer}");
    // A bulk resume answers before its starts, so the second start is the
    // end of the wait.
    wait_for_starts(&office, 2).await;
    assert!(began.elapsed() >= CHECK_TIME, "{:?}", began.elapsed());
    // One check of that time, not one under the status order and a second
    // one in place.
    assert!(began.elapsed() < 2 * CHECK_TIME, "{:?}", began.elapsed());
    office.serving.stop().await;
}

#[tokio::test]
async fn a_slow_check_of_a_pick_holds_no_status_change_of_another_agent() {
    Box::pin(other_status_is_not_held_by(Continuing::Pick)).await;
}

#[tokio::test]
async fn a_slow_check_of_a_resume_holds_no_status_change_of_another_agent() {
    Box::pin(other_status_is_not_held_by(Continuing::Resume)).await;
}

#[tokio::test]
async fn a_slow_check_of_a_bulk_resume_holds_no_status_change_of_another_agent() {
    Box::pin(other_status_is_not_held_by(Continuing::BulkResume)).await;
}

#[tokio::test]
async fn a_slow_check_of_a_wake_holds_no_status_change_of_another_agent() {
    Box::pin(other_status_is_not_held_by(Continuing::Wake)).await;
}

#[tokio::test]
async fn ten_new_sessions_get_ten_ids_and_ten_continues_each_keep_their_own() {
    const AGENTS: usize = 10;
    let office = open_office().await;
    let mut client = office.client().await;
    let mut stored = Vec::new();
    for number in 0..AGENTS {
        stored.push(agent_with_stored_session(&mut client, &office, &format!("Pi {number}")).await);
    }
    let mut ids: Vec<&String> = stored.iter().map(|(_, id)| id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), AGENTS, "ten different ids");

    // Five picks, three resumes, and two wakes.
    for (number, (agent, _)) in stored.iter().enumerate() {
        let continuing = match number {
            0..5 => Continuing::Pick,
            5..8 => Continuing::Resume,
            _ => Continuing::Wake,
        };
        let request = continuing.request_for(&mut client, &office, agent).await;
        let answer = client.answer_of(request).await;
        assert_eq!(answer["ok"], true, "{number}: {answer}");
    }

    wait_for_starts(&office, 2 * AGENTS).await;
    let runs = runs_of(office.records_path());
    for (_, id) in &stored {
        let continues: Vec<_> = runs[AGENTS..]
            .iter()
            .filter(|run| run.arguments.contains(id))
            .collect();
        assert_eq!(continues.len(), 1, "{id}: {runs:?}");
        assert_eq!(continues[0].arguments, ["--session-id", id.as_str()]);
    }
    for run in &runs {
        let hold_session_option = run
            .arguments
            .iter()
            .any(|argument| OPTIONS_THAT_PICK_A_SESSION.contains(&argument.as_str()));
        assert!(!hold_session_option, "{:?}", run.arguments);
        assert!(!run.arguments.contains(&"--name".to_owned()));
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn after_a_working_folder_change_the_old_session_is_never_continued_in_either_folder() {
    let office = open_office().await;
    let mut client = office.client().await;
    let (agent, id) = agent_with_stored_session(&mut client, &office, "Ana").await;
    let session = latest_session_of(&mut client, &agent).await;
    let new_folder = tempfile::tempdir().expect("the new working folder");
    let edited = client
        .ask(
            "agent.update",
            json!({"agent_id": agent, "working_folder": new_folder.path()}),
        )
        .await;
    assert_eq!(edited["ok"], true, "{edited}");

    let pick = client
        .ask("session.continue", json!({"session_id": session}))
        .await;
    mark(&office, &agent, AgentStatus::Interrupted);
    let resume = client.ask("agent.resume", json!({"agent_id": agent})).await;

    assert_eq!(pick["ok"], false, "{pick}");
    assert!(
        pick["error"]["message"]
            .as_str()
            .is_some_and(|text| text.contains("another command or folder")),
        "{pick}"
    );
    assert_eq!(resume["ok"], true, "{resume}");
    assert_eq!(resume["result"]["continued"], false, "{resume}");
    wait_for_starts(&office, 2).await;
    let ids = started_ids(&office);
    assert!(ids[1].is_some() && ids[1] != Some(id), "{ids:?}");
    office.serving.stop().await;
}
