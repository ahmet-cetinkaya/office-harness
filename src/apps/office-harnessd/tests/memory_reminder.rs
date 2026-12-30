// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The line that a `done` report gets back when its sender kept nothing in
//! the memory (0119/FR-005), through a real server.

mod support;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{ok, running_placed};
use support::memory_office::{
    Agent, Fixture, added, entry_fields, new_agent, replace_fields, started, temp_of,
};
use support::secret_agents::{Caller, call};

const REMINDER: &str = "You kept nothing in the memory since your last done report. \
     Add what you learned with memory.add, if it helps the next agent.";

/// Whether the answer to an accepted report of this kind has the line.
async fn is_reminded(caller: &Caller, kind: &str) -> bool {
    let fields = json!({"kind": kind, "text": "text of it", "for_person": true});
    let answer = call(caller, "report.send", &fields).await;
    assert_eq!(answer["ok"], true, "{answer}");
    let message = &answer["result"]["message"];
    if message.is_null() {
        return false;
    }
    assert_eq!(message, REMINDER);
    true
}

async fn kept(agent: &Agent, kind: &str, fields: &Value) {
    let answer = call(&agent.caller, kind, fields).await;
    assert_eq!(answer["ok"], true, "{answer}");
}

/// SC-004: a member, a lead, and a CEO without a write, and an agent without
/// an earlier report.
#[tokio::test]
async fn a_done_report_after_no_write_gets_the_line() {
    let mut fixture = Fixture::open().await;
    let (_, chief) = running_placed(
        &fixture.office,
        &mut fixture.client,
        "chief",
        (Role::Ceo, None),
        "",
    )
    .await;
    for caller in [&fixture.max.caller, &fixture.lea.caller, &chief] {
        assert!(is_reminded(caller, "done").await);
    }
    added(&fixture.max, "Port").await;
    assert!(!is_reminded(&fixture.max.caller, "done").await);
    assert!(is_reminded(&fixture.max.caller, "done").await);
    fixture.office.serving.stop().await;
}

/// SC-004: the nine others.
#[tokio::test]
async fn no_other_report_gets_the_line() {
    let mut fixture = Fixture::open().await;
    let max = &fixture.max;
    let port = added(max, "Port").await;
    assert!(!is_reminded(&max.caller, "done").await, "after an add");
    kept(max, "memory.replace", &replace_fields(&port, 1, "x")).await;
    assert!(!is_reminded(&max.caller, "done").await, "after a replace");
    let removal = json!({"entry_id": port, "version": 2, "reason": "old"});
    kept(max, "memory.propose_removal", &removal).await;
    assert!(!is_reminded(&max.caller, "done").await, "after a removal");
    let wide = entry_fields("Wide", &json!("project"));
    kept(max, "memory.add", &wide).await;
    assert!(!is_reminded(&max.caller, "done").await, "after a proposal");
    for kind in ["question", "blocked", "info"] {
        assert!(!is_reminded(&fixture.lea.caller, kind).await, "{kind}");
    }
    let tim = temp_of(&fixture.office, &fixture.lea, "tim").await;
    assert!(!is_reminded(&tim.caller, "done").await, "a temp");
    let office = &fixture.office;
    let nia = new_agent(office, &mut fixture.client, "nia", json!({})).await;
    assert!(!is_reminded(&nia.caller, "done").await, "no memory");
    fixture.office.serving.stop().await;
}

/// Stops the agent and starts it again.
async fn restarted(fixture: &mut Fixture, id: &str, name: &str) -> Agent {
    ok(&mut fixture.client, "agent.stop", json!({"agent_id": id})).await;
    let environment = fixture.office.records_path().join(format!("{name}.env"));
    std::fs::remove_file(environment).expect("the environment of the old session");
    started(&fixture.office, &mut fixture.client, id, name).await
}

/// Without an earlier report, a write counts in its own session. A continued
/// session is the same one.
#[tokio::test]
async fn a_write_counts_until_another_session_begins() {
    let mut fixture = Fixture::open().await;
    added(&fixture.max, "Port").await;
    added(&fixture.lea, "Host").await;
    let (max, lea) = (fixture.max.id.clone(), fixture.lea.id.clone());
    let max = restarted(&mut fixture, &max, "max").await;
    let lea = restarted(&mut fixture, &lea, "lea").await;
    // The test program cannot continue a session, so the record says it.
    let changed = fixture
        .database()
        .execute(
            "UPDATE audit_actions SET action = 'continue' WHERE id = \
             (SELECT MAX(id) FROM audit_actions WHERE target_agent_id = ?1 AND action = 'start')",
            [&max.id],
        )
        .expect("record");
    assert_eq!(changed, 1);
    assert!(!is_reminded(&max.caller, "done").await, "continued");
    assert!(is_reminded(&lea.caller, "done").await, "another session");
    fixture.office.serving.stop().await;
}
