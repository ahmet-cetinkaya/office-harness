// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The rename of a session (0102) through a real server, real agent
//! sessions, and the real helper: who may rename which session, what a
//! refusal leaves, that a working agent is not interrupted, and that the
//! name stays over a restart of the server.

mod support;

use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{busy_until, ok, running_placed};
use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::{Caller, actions_of, call, kind_entries, save};

const RENAME: &str = "session.rename";
const SWITCH: &str = "agents_change_structure";
const STRUCTURE_LIMIT: usize = 20;
const NO_FLAG: &str = "never-written";
const SECRET: &str = "secret-value-0102-abc";

/// A CEO over a lead over a member, all three at work.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
    lead_id: String,
    lead: Caller,
    member_id: String,
    member: Caller,
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let busy = busy_until(office.records_path(), NO_FLAG);
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), &busy).await;
    let (lead_id, lead) = running_placed(
        &office,
        &mut client,
        "lead",
        (Role::Lead, Some(&ceo_id)),
        &busy,
    )
    .await;
    let (member_id, member) = running_placed(
        &office,
        &mut client,
        "member",
        (Role::Member, Some(&lead_id)),
        &busy,
    )
    .await;
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
        lead_id,
        lead,
        member_id,
        member,
    }
}

impl Fixture {
    async fn person_renames(&mut self, agent_id: &str, name: Value) -> Value {
        self.client
            .ask(RENAME, json!({"agent_id": agent_id, "name": name}))
            .await
    }

    async fn refusals(&mut self, agent_id: &str) -> usize {
        kind_entries(&actions_of(&mut self.client, agent_id).await, "refused").len()
    }

    /// The rename is refused with a reason that holds `reason`, recorded for
    /// the caller, and changes no name.
    async fn expect_refused(&mut self, attempt: Attempt<'_>) {
        let before = self.refusals(attempt.caller_id).await;
        let name = name_of(&mut self.client, attempt.target).await;

        let answer = call(
            attempt.caller,
            RENAME,
            &json!({"agent_id": attempt.target, "name": "Taken over"}),
        )
        .await;

        let (code, message) = error_text(&answer);
        assert_eq!(code, "refused", "{answer}");
        assert!(message.contains(attempt.reason), "{answer}");
        assert_eq!(self.refusals(attempt.caller_id).await, before + 1);
        assert_eq!(name_of(&mut self.client, attempt.target).await, name);
    }
}

struct Attempt<'a> {
    caller: &'a Caller,
    caller_id: &'a str,
    target: &'a str,
    reason: &'a str,
}

async fn name_of(client: &mut Client, agent_id: &str) -> Value {
    client.sessions(agent_id).await[0]["session_name"].clone()
}

async fn renamed(caller: &Caller, agent_id: &str, name: &str) -> Value {
    let answer = call(caller, RENAME, &json!({"agent_id": agent_id, "name": name})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

/// SC-001: every one of 10 renames of a working agent shows in the next list
/// of the asking agent, and the turn goes on in the same session.
#[tokio::test]
async fn ten_renames_of_a_working_agent_all_show_and_interrupt_nothing() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    let session = fixture.client.sessions(&member).await[0]["id"].clone();

    for number in 0..10 {
        let name = format!("Fix login {number}");
        let result = renamed(&fixture.lead, &member, &name).await;
        assert_eq!(result["agent_id"], member.as_str());
        assert_eq!(result["session_name"], name);
        let list = call(&fixture.lead, "session.list", &json!({"agent_id": member})).await;
        let line = &list["result"]["sessions"][0];
        assert_eq!(line["session_name"], name, "{list}");
        assert_eq!(line["name_in_cli"], false, "{list}");
    }

    let lines = fixture.client.sessions(&member).await;
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["id"], session);
    assert_eq!(fixture.client.status_of(&member).await, "working");
    let actions = actions_of(&mut fixture.client, &member).await;
    let entries = kind_entries(&actions, "session_rename");
    assert_eq!(entries.len(), 10);
    assert_eq!(
        entries[9]["detail"],
        "from \"Fix login 8\" to \"Fix login 9\""
    );
    fixture.office.serving.stop().await;
}

/// SC-004: a stranger to the subtree, the caller itself, a member, the
/// switch, a hold, and the name of the person each refuse the rename.
#[tokio::test]
async fn an_agent_that_may_not_rename_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let (ceo_id, lead_id, member_id) = (
        fixture.ceo_id.clone(),
        fixture.lead_id.clone(),
        fixture.member_id.clone(),
    );
    let lead = Caller {
        credential: fixture.lead.credential.clone(),
        server_file: fixture.lead.server_file.clone(),
    };
    let member = Caller {
        credential: fixture.member.credential.clone(),
        server_file: fixture.member.server_file.clone(),
    };
    let by_lead = |target, reason| Attempt {
        caller: &lead,
        caller_id: &lead_id,
        target,
        reason,
    };

    fixture
        .expect_refused(by_lead(&ceo_id, "is not a descendant of"))
        .await;
    fixture
        .expect_refused(by_lead(&lead_id, "is not a descendant of"))
        .await;
    fixture
        .expect_refused(Attempt {
            caller: &member,
            caller_id: &member_id,
            target: &member_id,
            reason: "this agent is a member",
        })
        .await;

    fixture.client.set_setting(SWITCH, "off").await;
    fixture
        .expect_refused(by_lead(&member_id, "the person switched off"))
        .await;
    fixture.client.set_setting(SWITCH, "on").await;

    let hold = json!({"agent_id": member_id});
    ok(&mut fixture.client, "hold.set", hold.clone()).await;
    fixture.expect_refused(by_lead(&member_id, "on hold")).await;
    ok(&mut fixture.client, "hold.release", hold).await;

    let named = fixture.person_renames(&member_id, json!("Mine")).await;
    assert_eq!(named["ok"], true, "{named}");
    fixture
        .expect_refused(by_lead(&member_id, "the person named this session"))
        .await;
    let cleared = fixture.person_renames(&member_id, Value::Null).await;
    assert_eq!(cleared["result"]["session_name"], Value::Null, "{cleared}");
    renamed(&fixture.lead, &member_id, "Theirs").await;
    fixture.office.serving.stop().await;
}

/// SC-004: a kept rename takes a slot of the structure limit, a refused one
/// gives it back.
#[tokio::test]
async fn a_rename_counts_as_a_structure_change_and_a_refused_one_does_not() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    let bad = call(
        &fixture.lead,
        RENAME,
        &json!({"agent_id": member, "name": "a\nb"}),
    )
    .await;
    assert_eq!(error_text(&bad).0, "invalid", "{bad}");
    for number in 0..STRUCTURE_LIMIT {
        renamed(&fixture.lead, &member, &format!("Name {number}")).await;
    }

    let lead_id = fixture.lead_id.clone();
    let lead = Caller {
        credential: fixture.lead.credential.clone(),
        server_file: fixture.lead.server_file.clone(),
    };
    fixture
        .expect_refused(Attempt {
            caller: &lead,
            caller_id: &lead_id,
            target: &member,
            reason: "structure changes by one agent",
        })
        .await;
    fixture.office.serving.stop().await;
}

/// FR-008: a secret that is saved after the rename changes the stored name,
/// and an open window learns it.
#[tokio::test]
async fn a_later_secret_changes_the_stored_name_and_tells_the_windows() {
    let mut fixture = fixture().await;
    let lead_id = fixture.lead_id.clone();
    renamed(&fixture.ceo, &lead_id, &format!("Use {SECRET}")).await;
    let mut window = fixture.office.client().await;

    assert_eq!(save(&mut fixture.client, "KEY", SECRET).await["ok"], true);

    let event = window.next_event("agent.session_names.changed").await;
    assert_eq!(event["agent_id"], lead_id);
    assert_eq!(
        name_of(&mut fixture.client, &lead_id).await,
        "Use [secret KEY]"
    );
    fixture.office.serving.stop().await;
}

/// SC-006, SC-007: a stored secret value is in neither the answer, the list,
/// nor the record, and the name is still there after a restart.
#[tokio::test]
async fn a_name_holds_no_secret_value_and_stays_over_a_restart() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    let lead_id = fixture.lead_id.clone();
    assert_eq!(save(&mut fixture.client, "KEY", SECRET).await["ok"], true);

    let result = renamed(&fixture.ceo, &lead_id, &format!("Use {SECRET}")).await;

    assert_eq!(result["session_name"], "Use [secret KEY]");
    let actions = actions_of(&mut fixture.client, &lead_id).await;
    let recorded = kind_entries(&actions, "session_rename")[0].to_string();
    assert!(!recorded.contains(SECRET), "{recorded}");
    assert_eq!(fixture.refusals(&ceo_id).await, 0);

    let Fixture { office, client, .. } = fixture;
    drop(client);
    let office =
        Box::pin(office.restart_editing(Leave::ByCrash, ServerOptions::default(), |_| {})).await;
    let mut client = office.client().await;
    assert_eq!(name_of(&mut client, &lead_id).await, "Use [secret KEY]");
    office.serving.stop().await;
}
