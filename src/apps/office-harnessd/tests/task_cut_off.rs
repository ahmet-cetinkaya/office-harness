// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The cut-off pass of 0052 D13 at each server start: a delivery that a crash
//! left open ends with `cut_off`, and the sender's and the target's action
//! records say so with the task id (US4 scenario 7).

mod support;

use kernel::AgentId;
use office_harnessd::bootstrap;
use office_harnessd::config::Config;
use office_harnessd::server::{Server, ServerOptions};
use rusqlite::{Connection, params};
use support::{agent_named, config_in};

const TASK_ID: &str = "T-7";
const DELIVERY_ID: &str = "6f0c3d52-3b1e-4c6f-9a55-0d2f8a9a7c11";
const SEEDED_AT: i64 = 1_700_000_000_000;

fn start_server_state(config: &Config) -> bootstrap::Services {
    let log = bootstrap::open_log(config).expect("log");
    bootstrap::start(config, &log).expect("start")
}

/// A start that runs the start step of the kept entries too, which cuts off
/// the open deliveries (0063/D9 step 8): the bind of the server.
async fn bind_server_state(config: &Config) -> (bootstrap::Services, Server) {
    let log = bootstrap::open_log(config).expect("log");
    let services = bootstrap::start(config, &log).expect("start");
    let server = Box::pin(Server::bind(
        config,
        &services,
        &log,
        ServerOptions::default(),
    ))
    .await
    .expect("bind");
    (services, server)
}

fn open_office(config: &Config) -> Connection {
    Connection::open(config.database_path()).expect("database")
}

/// An open delivery of `TASK_ID` from `sender` to `target`, as a crash leaves
/// it.
fn seed_open_delivery(config: &Config, sender: AgentId, target: AgentId) {
    let connection = open_office(config);
    connection
        .execute(
            "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES (?1, 'search', ?2)",
            params![TASK_ID, SEEDED_AT],
        )
        .expect("task");
    connection
        .execute(
            "INSERT INTO agent_task_deliveries \
             (id, task_id, sender_agent_id, target_agent_id, accepted_at) \
             VALUES (?5, ?1, ?2, ?3, ?4)",
            params![
                TASK_ID,
                sender.to_string(),
                target.to_string(),
                SEEDED_AT,
                DELIVERY_ID
            ],
        )
        .expect("delivery");
}

fn end_reason(config: &Config) -> Option<String> {
    open_office(config)
        .query_row(
            "SELECT end_reason FROM agent_task_deliveries WHERE id = ?1",
            [DELIVERY_ID],
            |row| row.get(0),
        )
        .expect("delivery row")
}

/// The actor and the detail of each `task_cut_off` entry of `agent`.
fn cut_off_entries(config: &Config, agent: AgentId) -> Vec<(String, Option<String>)> {
    open_office(config)
        .prepare(
            "SELECT actor, detail FROM audit_actions \
             WHERE target_agent_id = ?1 AND action = 'task_cut_off' ORDER BY id",
        )
        .expect("prepare")
        .query_map([agent.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

#[tokio::test]
async fn a_start_ends_an_open_delivery_as_cut_off_and_records_it_for_both_agents() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let first = start_server_state(&config);
    let sender = agent_named(first.machine.id, "Lead");
    let target = agent_named(first.machine.id, "Worker");
    first.agents.insert(&sender).expect("sender");
    first.agents.insert(&target).expect("target");
    seed_open_delivery(&config, sender.id, target.id);
    drop(first);

    let _second = bind_server_state(&config).await;

    assert_eq!(end_reason(&config).as_deref(), Some("cut_off"));
    let expected_detail = Some(format!("task {TASK_ID}"));
    let sender_entries = cut_off_entries(&config, sender.id);
    let target_entries = cut_off_entries(&config, target.id);
    assert_eq!(sender_entries.len(), 1);
    assert_eq!(sender_entries[0].1, expected_detail);
    assert_eq!(target_entries.len(), 1);
    assert_eq!(target_entries[0], sender_entries[0]);
    assert!(sender_entries[0].0.contains(&sender.id.to_string()));
}

#[tokio::test]
async fn a_second_start_cuts_nothing_off_again() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let first = start_server_state(&config);
    let sender = agent_named(first.machine.id, "Lead");
    let target = agent_named(first.machine.id, "Worker");
    first.agents.insert(&sender).expect("sender");
    first.agents.insert(&target).expect("target");
    seed_open_delivery(&config, sender.id, target.id);
    drop(first);
    drop(bind_server_state(&config).await);

    let _third = bind_server_state(&config).await;

    assert_eq!(cut_off_entries(&config, sender.id).len(), 1);
}
