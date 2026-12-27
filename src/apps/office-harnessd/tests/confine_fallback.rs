// SPDX-License-Identifier: AGPL-3.0-or-later

//! A session that cannot start hidden still starts, not hidden, and the
//! office records why, once more when the reason comes late (0080/FR-009, D5 as amended). These tests need the
//! `confine-fault` feature, which makes the shim's stage fail on purpose.

#![cfg(all(target_os = "linux", feature = "confine-fault"))]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::fs;

use office_harnessd::bridges::{NotHiddenReason, Protection};
use office_harnessd::confine::cause::Cause;
use serde_json::{Value, json};
use support::office_client::{Client, Office, wait_for};

const NOT_HIDDEN: &str = "private_files_not_hidden";
const WAITING_CLI: &str = "waiting-cli";

fn write_fault(office: &Office, fault: &str) {
    let hooks = office.serving.office.config.hooks_folder_path();
    fs::write(hooks.join("confine-fault"), fault).expect("fault");
}

async fn actions_of(client: &mut Client, agent_id: &str) -> Vec<Value> {
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent_id}))
        .await;
    actions["result"].as_array().expect("entries").clone()
}

fn not_hidden_details(actions: &[Value]) -> Vec<String> {
    actions
        .iter()
        .filter(|entry| entry["action"] == NOT_HIDDEN)
        .map(|entry| entry["detail"].as_str().unwrap_or_default().to_owned())
        .collect()
}

fn command_line(pid: u32) -> String {
    let Ok(bytes) = fs::read(format!("/proc/{pid}/cmdline")) else {
        return String::new();
    };
    String::from_utf8_lossy(&bytes).replace('\0', " ")
}

/// Starts one agent and gives its id once its session runs.
async fn start_agent(office: &Office, client: &mut Client) -> String {
    start_named_agent(office, client, "Ana").await
}

/// Starts the agent `name` and gives its id once its session runs.
async fn start_named_agent(office: &Office, client: &mut Client, name: &str) -> String {
    office
        .clis
        .add(WAITING_CLI, "echo up\nwhile :; do sleep 0.2; done");
    let agent = client.create_agent(office, name, WAITING_CLI, None).await;
    client.start(&agent).await;
    let runtime = &office.serving.office.services.terminal.runtime;
    let agent_id = agent.parse().expect("agent id");
    wait_for("the session", || runtime.process_id(agent_id)).await;
    // The office learns how the session started off the start's own path.
    let confinement = &office.serving.office.services.confinement;
    wait_for("the protection of the session", || {
        confinement
            .running()
            .iter()
            .any(|(running, _)| *running == agent_id)
            .then_some(())
    })
    .await;
    agent
}

fn protection_of(office: &Office) -> Vec<Protection> {
    office
        .serving
        .office
        .services
        .confinement
        .running()
        .into_iter()
        .map(|(_, protection)| protection)
        .collect()
}

#[tokio::test]
async fn a_stage_that_fails_starts_the_agent_unhidden_with_the_same_pid_and_one_entry() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    write_fault(&office, Cause::MountRefused.name());
    let mut client = office.client().await;

    let agent = start_agent(&office, &mut client).await;

    let details = not_hidden_details(&actions_of(&mut client, &agent).await);
    assert_eq!(details.len(), 1, "{details:?}");
    assert!(details[0].contains("mount-refused"), "{details:?}");
    assert_eq!(
        protection_of(&office),
        [Protection::NotHidden(NotHiddenReason::SystemRefuses(
            Cause::MountRefused
        ))]
    );
    let runtime = &office.serving.office.services.terminal.runtime;
    let root = runtime
        .process_id(agent.parse().expect("id"))
        .expect("root");
    // The shim became the program: the terminal's own process runs it.
    assert!(
        !command_line(root).contains(" confine"),
        "{}",
        command_line(root)
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_status_that_never_comes_is_a_check_that_timed_out() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    write_fault(&office, "hang");
    let mut client = office.client().await;

    let agent = start_agent(&office, &mut client).await;

    let details = not_hidden_details(&actions_of(&mut client, &agent).await);
    assert_eq!(details.len(), 1, "{details:?}");
    assert!(details[0].contains("the check timed out"), "{details:?}");
    assert_eq!(
        protection_of(&office),
        [Protection::NotHidden(NotHiddenReason::CheckTimedOut)]
    );
    office.serving.stop().await;
}

/// Notes each request to end and goes on, so that a second one shows.
const CLI_THAT_COUNTS_ITS_STOPS: &str = "counting-cli";

#[tokio::test]
async fn a_late_start_status_makes_the_session_hidden_and_a_stop_ask_it_once() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let stops = office.records_path().join("stops");
    office.clis.add(
        CLI_THAT_COUNTS_ITS_STOPS,
        &format!(
            "trap 'echo stop >> {}' TERM\necho up\nwhile :; do sleep 0.2; done",
            stops.display()
        ),
    );
    write_fault(&office, "slow");
    let mut client = office.client().await;
    let mut listener = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", CLI_THAT_COUNTS_ITS_STOPS, None)
        .await;
    client.start(&agent).await;
    // The late status can come before a request could ask for this state.
    let timed_out = protection_event(&mut listener, "not_hidden").await;
    assert_eq!(timed_out["reason"], "the check timed out");

    let answer = protection_after_change(&mut listener, &mut client, "hidden_file_reads").await;

    assert_eq!(answer["reason"], Value::Null);
    assert_eq!(protection_of(&office), [Protection::Hidden]);
    client.wait_for_status(&agent, "waiting_for_input").await;
    stop(&mut client, &agent).await;
    let noted = fs::read_to_string(&stops).expect("stops");
    assert_eq!(noted.lines().count(), 1, "{noted}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_late_refusal_shows_and_records_its_reason_as_one_in_time_does() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    write_fault(&office, "slow mount-refused");
    let mut client = office.client().await;
    let mut listener = office.client().await;
    let agent = start_agent(&office, &mut client).await;
    // The late status can come before a request could ask for this state.
    let timed_out = protection_event(&mut listener, "not_hidden").await;
    assert_eq!(timed_out["reason"], "the check timed out");

    let answer = protection_after_change(&mut listener, &mut client, "not_hidden").await;

    assert_eq!(answer["reason"], "this system does not allow it");
    let details = not_hidden_details(&actions_of(&mut client, &agent).await);
    assert_eq!(details.len(), 2, "{details:?}");
    assert!(
        details
            .iter()
            .any(|detail| detail.contains("mount-refused")),
        "{details:?}"
    );
    office.serving.stop().await;
}

/// The status address on the command line of the session's shim.
fn status_address_of(root: u32) -> Option<String> {
    let line = command_line(root);
    let mut words = line.split(' ');
    words.find(|word| *word == "--status-socket")?;
    words.next().map(str::to_owned)
}

#[tokio::test]
async fn a_started_claim_of_another_process_does_not_make_a_session_hidden() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    // The stage hangs, so the shim says nothing in time; another process of
    // the user claims the start while the server waits (0080/FR-005).
    write_fault(&office, "hang");
    office
        .clis
        .add(WAITING_CLI, "echo up\nwhile :; do sleep 0.2; done");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", WAITING_CLI, None).await;
    // Its answer is read later: the claim has to come while the server waits.
    let start = client.send("agent.start", json!({"agent_id": agent})).await;
    let runtime = &office.serving.office.services.terminal.runtime;
    let agent_id = agent.parse().expect("agent id");
    let root = wait_for("the session", || runtime.process_id(agent_id)).await;
    let address = wait_for("the status address", || status_address_of(root)).await;
    office_harnessd::confine::status_channel::send(&address, "started");
    let confinement = &office.serving.office.services.confinement;
    assert!(
        confinement.running().is_empty(),
        "the claim came after the server stopped waiting"
    );
    let claims = std::thread::spawn(move || {
        for _ in 0..20 {
            office_harnessd::confine::status_channel::send(&address, "started");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    let answer = client.answer_of(start).await;
    assert_eq!(answer["ok"], true, "{answer}");
    wait_for("the protection of the session", || {
        (!confinement.running().is_empty()).then_some(())
    })
    .await;
    claims.join().expect("claims");

    assert_eq!(
        protection_of(&office),
        [Protection::NotHidden(NotHiddenReason::CheckTimedOut)]
    );
    assert_eq!(
        protection_of_office(&mut client).await["state"],
        "not_hidden"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_hidden_start_records_nothing_and_names_the_program_not_the_shim() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let mut client = office.client().await;

    let agent = start_agent(&office, &mut client).await;

    assert_eq!(
        not_hidden_details(&actions_of(&mut client, &agent).await),
        Vec::<String>::new()
    );
    assert_eq!(protection_of(&office), [Protection::Hidden]);
    let services = &office.serving.office.services;
    let agent_id = agent.parse().expect("id");
    let root = services
        .terminal
        .runtime
        .process_id(agent_id)
        .expect("root");
    assert!(
        command_line(root).contains(" confine "),
        "{}",
        command_line(root)
    );
    office.serving.stop().await;
}

async fn protection_of_office(client: &mut Client) -> Value {
    let answer = client.ask("office.protection", json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

async fn stop(client: &mut Client, agent: &str) {
    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    client.wait_for_status(agent, "stopped").await;
}

async fn protection_event(listener: &mut Client, wanted: &str) -> Value {
    loop {
        let event = listener.next_event("protection.changed").await;
        if event["state"] == wanted {
            return event;
        }
    }
}

/// The state that the event and then the request tell. Only for a state that
/// stays until the test itself changes it.
async fn protection_after_change(
    listener: &mut Client,
    client: &mut Client,
    wanted: &str,
) -> Value {
    let event = protection_event(listener, wanted).await;
    let answer = protection_of_office(client).await;
    assert_eq!(answer["state"], wanted, "{answer}");
    assert_eq!(answer["reason"], event["reason"], "{answer} {event}");
    answer
}

#[tokio::test]
async fn the_card_state_follows_a_not_hidden_and_a_hidden_session_and_no_session() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut listener = office.client().await;
    assert_eq!(
        protection_of_office(&mut client).await,
        json!({"state": "no_session", "reason": null})
    );

    write_fault(&office, Cause::MountRefused.name());
    let not_hidden = start_named_agent(&office, &mut client, "Ana").await;
    protection_after_change(&mut listener, &mut client, "not_hidden").await;
    fs::remove_file(
        office
            .serving
            .office
            .config
            .hooks_folder_path()
            .join("confine-fault"),
    )
    .expect("fault removed");
    let hidden = start_named_agent(&office, &mut client, "Raj").await;

    // One session not hidden: the card says so, with the reason.
    assert_eq!(
        protection_of_office(&mut client).await,
        json!({"state": "not_hidden", "reason": "this system does not allow it"})
    );
    assert_eq!(
        not_hidden_details(&actions_of(&mut client, &hidden).await),
        Vec::<String>::new()
    );

    stop(&mut client, &not_hidden).await;
    let answer = protection_after_change(&mut listener, &mut client, "hidden_file_reads").await;
    assert_eq!(answer["reason"], Value::Null);

    stop(&mut client, &hidden).await;
    let answer = protection_after_change(&mut listener, &mut client, "no_session").await;
    assert_eq!(answer["reason"], Value::Null);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_helper_that_cannot_run_hidden_does_not_run_and_the_start_goes_on() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let records = office.records_path().join("helpers");
    office.clis.add_raw(
        "claude",
        &format!(
            "case \"$1 $2\" in\n'--version '|'auth status') echo run >> '{}';;\n*) echo ready; sleep 30;;\nesac",
            records.display()
        ),
    );
    write_fault(&office, "namespace-limit");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;

    client.start(&agent).await;

    client.wait_for_status(&agent, "working").await;
    assert!(
        !records.exists(),
        "a helper ran while it could not be hidden"
    );
}

#[tokio::test]
async fn a_worktree_that_git_cannot_make_hidden_names_the_cause_and_works_later() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    office.clis.add(WAITING_CLI, "sleep 30");
    let environment = std::env::vars().collect();
    let git_program = agent_infrastructure::services::find_program(
        "git",
        &environment,
        std::path::Path::new("/"),
    )
    .expect("git is installed");
    office
        .clis
        .add_raw("git", &format!("exec '{}' \"$@\"", git_program.display()));
    let repository = tempfile::tempdir().expect("repository");
    for arguments in [
        &["init", "--quiet", "--initial-branch=main"][..],
        &["commit", "--quiet", "--allow-empty", "-m", "first"],
    ] {
        let status = std::process::Command::new("git")
            .args(["-c", "commit.gpgsign=false", "-c", "user.name=Test"])
            .args(["-c", "user.email=test@example.com", "-C"])
            .arg(repository.path())
            .args(arguments)
            .status()
            .expect("git");
        assert!(status.success());
    }
    let fields = json!({
        "name": "Ana",
        "command": WAITING_CLI,
        "working_folder": repository.path(),
        "own_worktree": true,
    });
    write_fault(&office, "namespace-limit");
    let mut client = office.client().await;

    let refused = client.ask("agent.create", fields.clone()).await;
    fs::remove_file(
        office
            .serving
            .office
            .config
            .hooks_folder_path()
            .join("confine-fault"),
    )
    .expect("fault removed");
    let made = client.ask("agent.create", fields).await;

    assert_eq!(refused["ok"], false, "{refused}");
    assert!(
        refused.to_string().contains("cannot be hidden"),
        "{refused}"
    );
    assert_eq!(made["ok"], true, "{made}");
}

#[tokio::test]
async fn a_model_list_that_cannot_run_hidden_does_not_run_and_says_so() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let runs = office.records_path().join("list-runs");
    office.clis.add_raw(
        "opencode",
        &format!("echo run >> '{}'; echo own/m-1", runs.display()),
    );
    let fault = office
        .serving
        .office
        .config
        .hooks_folder_path()
        .join("confine-fault");
    let mut client = office.client().await;
    let request = json!({"preset": "opencode", "refresh": true});

    write_fault(&office, "namespace-limit");
    let refused_by_the_check = client.ask("agent.model_list", request.clone()).await;
    assert!(!runs.exists(), "the program ran while it was not hidden");
    fs::remove_file(&fault).expect("fault removed");
    let known = client.ask("agent.model_list", request.clone()).await;
    write_fault(&office, "namespace-limit");
    let refused_by_the_run = client.ask("agent.model_list", request).await;

    assert_eq!(
        refused_by_the_check["result"],
        json!({"failure": "not_hidden"})
    );
    assert_eq!(known["result"]["models"][0]["name"], "own/m-1");
    assert_eq!(refused_by_the_run["result"]["failure"], "not_hidden");
    assert_eq!(
        refused_by_the_run["result"]["models"],
        known["result"]["models"]
    );
    let run_count = fs::read_to_string(&runs).expect("runs").lines().count();
    assert_eq!(run_count, 1);
    office.serving.stop().await;
}
