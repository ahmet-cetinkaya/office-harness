// SPDX-License-Identifier: AGPL-3.0-or-later

//! Behind the shim and a wrapper shell, the office records the first
//! process that is not a step of the shim as the agent's program, and a stop
//! reaches the program behind the wrapper exactly once (0080 D5, D7).

#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::fs;
use std::path::Path;

use rusqlite::Connection;
use serde_json::json;
use support::office_client::{Office, wait_for};

const WRAPPED_CLI: &str = "wrapped-cli";

/// A wrapper shell that starts the program as its child, as a package
/// manager's launcher does. The wrapper waits for the program at a stop and
/// sends it nothing; the program writes one line for each stop it gets.
fn wrapper_body(records: &Path) -> String {
    let folder = records.display();
    format!(
        "echo $$ > {folder}/wrapper-pid\n\
         sh -c 'trap \"echo stop >> {folder}/stops; exit 0\" TERM; echo $$ > {folder}/program-pid; while :; do sleep 0.05; done' &\n\
         program=$!\n\
         trap 'wait $program; exit 0' TERM\n\
         wait $program"
    )
}

fn pid_in(file: &Path) -> Option<u32> {
    fs::read_to_string(file).ok()?.trim().parse().ok()
}

/// The pid of a process in its own PID namespace: the shell inside the
/// session writes that number, not the one the office sees.
fn inner_pid_of(pid: u32) -> Option<u32> {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let line = status.lines().find(|line| line.starts_with("NSpid:"))?;
    line.split_whitespace().last()?.parse().ok()
}

/// The process the office recorded as the agent's program.
fn recorded_program(office: &Office) -> Option<u32> {
    let database = Connection::open(office.serving.office.config.database_path()).ok()?;
    database
        .query_row(
            "SELECT pid FROM agent_session_processes WHERE kind = 'cli'",
            [],
            |row| row.get(0),
        )
        .ok()
}

#[tokio::test]
async fn the_wrapper_is_the_recorded_program_and_a_stop_reaches_the_program_behind_it_once() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let records = office.records_path();
    office.clis.add(WRAPPED_CLI, &wrapper_body(records));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", WRAPPED_CLI, None).await;
    client.start(&agent).await;

    let wrapper = wait_for("the wrapper", || pid_in(&records.join("wrapper-pid"))).await;
    wait_for("the program", || pid_in(&records.join("program-pid"))).await;
    let recorded = wait_for("the recorded program", || recorded_program(&office)).await;
    assert_eq!(inner_pid_of(recorded), Some(wrapper));

    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    let stops = fs::read_to_string(records.join("stops")).unwrap_or_default();
    assert_eq!(stops.lines().count(), 1, "{stops:?}");
    office.serving.stop().await;
}
