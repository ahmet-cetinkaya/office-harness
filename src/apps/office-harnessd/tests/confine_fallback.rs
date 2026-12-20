// SPDX-License-Identifier: AGPL-3.0-or-later

//! A session that cannot start hidden still starts, not hidden, and the
//! office records why (0080/FR-009, D5 as amended). These tests need the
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

#[tokio::test]
async fn a_hidden_start_records_nothing_and_names_the_program_not_the_shim() {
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

/// The state that the event and then the request tell, once both agree.
async fn protection_after_change(
    listener: &mut Client,
    client: &mut Client,
    wanted: &str,
) -> Value {
    loop {
        let event = listener.next_event("protection.changed").await;
        if event["state"] == wanted {
            let answer = protection_of_office(client).await;
            assert_eq!(answer["state"], wanted, "{answer}");
            assert_eq!(answer["reason"], event["reason"], "{answer} {event}");
            return answer;
        }
    }
}

#[tokio::test]
async fn the_card_state_follows_a_not_hidden_and_a_hidden_session_and_no_session() {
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
