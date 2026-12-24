// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Nothing acts by or on an archived agent (0044 D10, D11): the person, a
//! bulk resume, an agent in its session, a request in the name of an archived
//! agent, a board assign, and a status hook post. Each refusal says that the
//! agent is archived, and an agent's refusal is on the record.

mod support;

use std::time::Instant;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{
    actions_named, mark_archived, ok, place, running_placed, status_of_archived,
};
use support::hook_client::HookPoster;
use support::office_client::{Client, Office};
use support::secret_agents::{Caller, call, grant, running_agent, save};

const ARCHIVED_REASON: &str = "archived";
const TRIES: usize = 10;
/// The reports a session may post in one second (0024), written out here so
/// that a change of the limit is a change of this test.
const REPORTS_PER_SECOND: usize = 50;
/// Far above the limit of the seconds that posting them takes.
const FLOOD: usize = 300;
const SECRET_VALUE: &str = "guarded-value-0044";
/// "hi" as base64.
const TYPED_TEXT: &str = "aGk=";

fn assert_refused_as_archived(answer: &Value) {
    assert_eq!(answer["error"]["code"], "refused", "{answer}");
    assert_eq!(
        answer["error"]["fields"]["reason"], ARCHIVED_REASON,
        "{answer}"
    );
    assert!(
        answer["error"]["message"]
            .as_str()
            .expect("message")
            .contains("archived"),
        "{answer}"
    );
}

/// The refusals in the record of `agent_id` whose text holds `needle`.
async fn refusals_with(client: &mut Client, agent_id: &str, needle: &str) -> usize {
    actions_named(client, agent_id, "refused")
        .await
        .iter()
        .filter(|entry| {
            entry["result"]
                .as_str()
                .is_some_and(|result| result.contains(needle))
        })
        .count()
}

/// An agent that has run once and ended, with its session, archived. It
/// returns after the exit was handled, which revokes every hook secret of the
/// agent, so a secret that a test issues later stays valid.
async fn archived_agent_with_session(office: &Office, client: &mut Client) -> (String, String) {
    office.clis.add("worker", "echo ready; sleep 30");
    let agent = client.create_agent(office, "Ana", "worker", None).await;
    let session = client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    let archived = client.archive(&agent).await;
    assert_eq!(archived["ok"], true, "{archived}");
    client.wait_for_session_end(&agent).await;
    (agent, session["id"].as_str().expect("session").to_owned())
}

#[tokio::test]
async fn the_person_cannot_start_continue_give_a_task_or_type_into_an_archived_agent() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, session) = archived_agent_with_session(&office, &mut client).await;

    let refused = [
        client.ask("agent.start", json!({"agent_id": agent})).await,
        client
            .ask("agent.new_task", json!({"agent_id": agent}))
            .await,
        client
            .ask("session.continue", json!({"session_id": session}))
            .await,
        client
            .ask(
                "terminal.input",
                json!({"agent_id": agent, "data": TYPED_TEXT}),
            )
            .await,
    ];

    for answer in &refused {
        assert_refused_as_archived(answer);
    }
    assert_eq!(client.sessions(&agent).await.len(), 1, "no session started");
    assert_eq!(status_of_archived(&mut client, &agent).await, "stopped");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_wake_of_an_archived_agent_that_was_asleep_is_refused_as_archived() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, _session) = archived_agent_with_session(&office, &mut client).await;
    set_stored_status(&office, &agent, "asleep");

    let request = client.send("wake.start", json!({"agent_id": agent})).await;

    let answer = client.answer_of(request).await;
    assert_eq!(answer["ok"], false, "{answer}");
    assert!(answer.to_string().contains("archived"), "{answer}");
    assert_eq!(client.sessions(&agent).await.len(), 1, "no session started");
    office.serving.stop().await;
}

fn set_stored_status(office: &Office, agent_id: &str, status: &str) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .execute(
            "UPDATE agent_agents SET status = ?2 WHERE id = ?1",
            [agent_id, status],
        )
        .expect("the status");
}

#[tokio::test]
async fn a_bulk_resume_skips_an_archived_agent_with_the_archive_reason() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, _session) = archived_agent_with_session(&office, &mut client).await;
    set_stored_status(&office, &agent, "interrupted");

    client
        .send("resume.start", json!({"agent_ids": [agent]}))
        .await;

    let result = loop {
        let event = client.next_event("resume.result").await;
        if event["agent_id"] == json!(agent) {
            break event;
        }
    };
    assert_eq!(result["result"], "skipped", "{result}");
    assert!(
        result["reason"]
            .as_str()
            .expect("reason")
            .contains("archived"),
        "{result}"
    );
    assert_eq!(client.sessions(&agent).await.len(), 1, "no session started");
    office.serving.stop().await;
}

/// A CEO and two leads under it, each lead with one archived member, and the
/// credential of the CEO and of each lead.
struct Archived {
    ceo: Caller,
    lead: Caller,
    lead_id: String,
    member: String,
    other_member: String,
}

async fn leads_with_archived_members(office: &Office, client: &mut Client) -> Archived {
    let (ceo_id, ceo) = running_placed(office, client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) =
        running_placed(office, client, "lead", (Role::Lead, Some(&ceo_id)), "").await;
    let (other_lead_id, _other_lead) =
        running_placed(office, client, "other", (Role::Lead, Some(&ceo_id)), "").await;
    let mut members = Vec::new();
    for (name, parent) in [("Ana", &lead_id), ("Ben", &other_lead_id)] {
        let member = client.create_agent(office, name, "claude", None).await;
        place(office, &member, Role::Member, Some(parent));
        let archived = client.archive(&member).await;
        assert_eq!(archived["ok"], true, "{archived}");
        members.push(member);
    }
    Archived {
        ceo,
        lead,
        lead_id,
        member: members[0].clone(),
        other_member: members[1].clone(),
    }
}

#[tokio::test]
async fn ten_actions_on_an_archived_agent_that_a_lead_may_act_on_are_refused_as_archived_and_recorded()
 {
    let office = Office::open().await;
    let mut client = office.client().await;
    let archived = leads_with_archived_members(&office, &mut client).await;
    let requests = [
        ("agent.start", json!({"agent_id": archived.member})),
        (
            "directive.send",
            json!({"target_agent_id": archived.member, "text": "hello"}),
        ),
        ("agent.new_task", json!({"agent_id": archived.member})),
        ("agent.stop", json!({"agent_id": archived.member})),
    ];

    for number in 0..TRIES {
        let (kind, fields) = &requests[number % requests.len()];
        let answer = call(&archived.lead, kind, fields).await;
        assert_refused_as_archived(&answer);
    }

    let recorded = refusals_with(&mut client, &archived.lead_id, "archived").await;
    assert_eq!(recorded, TRIES, "each refusal is on the record");
    office.serving.stop().await;
}

/// A full commit id, which the file view reads before it reads the agent.
const FULL_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

#[tokio::test]
async fn the_person_cannot_edit_the_definition_task_additions_or_commit_view_of_an_archived_agent()
{
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, _session) = archived_agent_with_session(&office, &mut client).await;

    let refused = [
        client
            .ask(
                "agent.update",
                json!({"agent_id": agent, "name": "Renamed"}),
            )
            .await,
        client
            .ask(
                "agent.task.set",
                json!({"agent_id": agent, "text": "new task"}),
            )
            .await,
        client
            .ask(
                "agent.additions.set",
                json!({"agent_id": agent, "additions": {"startup_prompt": "hello"}}),
            )
            .await,
        client
            .ask(
                "agent.files.commit",
                json!({"agent_id": agent, "commit": FULL_COMMIT}),
            )
            .await,
    ];

    for answer in &refused {
        assert_refused_as_archived(answer);
    }
    let archived = ok(&mut client, "agent.list_archived", json!({})).await;
    assert_eq!(archived[0]["name"], "Ana", "{archived}");
    assert_eq!(archived[0]["task"], Value::Null, "{archived}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_definition_change_or_a_schedule_of_an_archived_agent_that_a_lead_may_reach_is_refused_as_archived()
 {
    let office = Office::open().await;
    let mut client = office.client().await;
    let archived = leads_with_archived_members(&office, &mut client).await;

    let update = call(
        &archived.lead,
        "agent.update",
        &json!({"agent_id": archived.member, "name": "Renamed"}),
    )
    .await;
    let schedule = call(
        &archived.lead,
        "schedule.save",
        &json!({"name": "nightly", "text": "run the tests", "target_agent_id": archived.member,
                "repeat": {"kind": "every_hours", "hours": 4}, "on": true}),
    )
    .await;

    assert_refused_as_archived(&update);
    assert_refused_as_archived(&schedule);
    let listed = ok(&mut client, "schedule.list", json!({})).await;
    assert_eq!(listed["schedules"], json!([]), "{listed}");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_action_on_an_archived_agent_outside_the_subtree_gets_the_subtree_reason() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let archived = leads_with_archived_members(&office, &mut client).await;

    let answer = call(
        &archived.lead,
        "agent.start",
        &json!({"agent_id": archived.other_member}),
    )
    .await;

    assert_eq!(answer["error"]["code"], "refused", "{answer}");
    assert!(
        answer["error"]["message"]
            .as_str()
            .expect("message")
            .contains("not a descendant"),
        "{answer}"
    );
    assert!(answer["error"].get("fields").is_none(), "{answer}");
    office.serving.stop().await;
}

#[tokio::test]
async fn the_subtree_answer_of_an_agent_lists_no_archived_agent() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let archived = leads_with_archived_members(&office, &mut client).await;

    let subtree = call(&archived.ceo, "agent.subtree", &json!({})).await;

    let listed: Vec<&str> = subtree["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter_map(|entry| entry["agent_id"].as_str())
        .collect();
    assert!(listed.contains(&archived.lead_id.as_str()), "{subtree}");
    assert!(!listed.contains(&archived.member.as_str()), "{subtree}");
    assert!(
        !listed.contains(&archived.other_member.as_str()),
        "{subtree}"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_request_in_the_name_of_an_archived_agent_is_refused_and_recorded_and_a_secret_read_gets_no_value()
 {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, caller) = running_agent(&office, &mut client, "worker").await;
    let (_other, other_caller) = running_agent(&office, &mut client, "bystander").await;
    assert_eq!(save(&mut client, "API_KEY", SECRET_VALUE).await["ok"], true);
    assert_eq!(grant(&mut client, "API_KEY", &agent).await["ok"], true);
    let before = call(&caller, "secret.get", &json!({"name": "API_KEY"})).await;
    assert_eq!(before["result"]["value"], SECRET_VALUE, "{before}");
    let never_granted = call(&other_caller, "secret.get", &json!({"name": "API_KEY"})).await;
    mark_archived(&office, &agent);

    let report = call(
        &caller,
        "report.send",
        &json!({"kind": "info", "text": "hi"}),
    )
    .await;
    let list = call(&caller, "secret.available", &json!({})).await;
    let read = call(&caller, "secret.get", &json!({"name": "API_KEY"})).await;

    assert_refused_as_archived(&report);
    assert_refused_as_archived(&list);
    assert_eq!(read["error"], never_granted["error"], "{read}");
    assert!(!read.to_string().contains(SECRET_VALUE), "{read}");
    assert!(refusals_with(&mut client, &agent, "archived").await >= 2);
    office.serving.stop().await;
}

/// How many tasks and task deliveries the office keeps.
fn task_rows(office: &Office) -> (i64, i64) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let count = |table: &str| {
        connection
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .expect("count")
    };
    (count("agent_tasks"), count("agent_task_deliveries"))
}

#[tokio::test]
async fn a_task_directive_to_an_archived_agent_is_refused_as_archived_and_keeps_no_task() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let archived = leads_with_archived_members(&office, &mut client).await;

    let answer = call(
        &archived.lead,
        "directive.send",
        &json!({"target_agent_id": archived.member, "text": "fix it", "task_name": "fix login"}),
    )
    .await;

    assert_refused_as_archived(&answer);
    assert_eq!(
        refusals_with(&mut client, &archived.lead_id, "archived").await,
        1
    );
    assert_eq!(task_rows(&office), (0, 0), "no task and no delivery");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_task_directive_in_the_name_of_an_archived_agent_is_refused_as_archived_and_keeps_no_task()
 {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, caller) = running_agent(&office, &mut client, "worker").await;
    let (bystander, _bystander_caller) = running_agent(&office, &mut client, "bystander").await;
    mark_archived(&office, &agent);

    let answer = call(
        &caller,
        "directive.send",
        &json!({"target_agent_id": bystander, "text": "fix it", "task_name": "fix login"}),
    )
    .await;

    assert_refused_as_archived(&answer);
    assert_eq!(refusals_with(&mut client, &agent, "archived").await, 1);
    assert_eq!(task_rows(&office), (0, 0), "no task and no delivery");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_board_card_that_an_agent_assigns_to_an_archived_agent_is_refused_and_recorded() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let archived = client.create_agent(&office, "Ana", "claude", None).await;
    let archived_answer = client.archive(&archived).await;
    assert_eq!(archived_answer["ok"], true, "{archived_answer}");

    let refused = call(
        &ceo,
        "board.create",
        &json!({"title": "review", "note": "", "status": "todo", "request_key": "one",
                "assignee_id": archived}),
    )
    .await;
    let kept = call(
        &ceo,
        "board.create",
        &json!({"title": "own", "note": "", "status": "todo", "request_key": "two",
                "assignee_id": ceo_id}),
    )
    .await;

    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .expect("message")
            .contains("archived"),
        "{refused}"
    );
    assert_eq!(
        kept["ok"], true,
        "an active assignee is still accepted: {kept}"
    );
    let cards = ok(&mut client, "board.list", json!({})).await;
    assert_eq!(
        cards["cards"].as_array().expect("cards").len(),
        1,
        "{cards}"
    );
    assert_eq!(refusals_with(&mut client, &ceo_id, "archived").await, 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_status_hook_post_for_an_archived_agent_changes_nothing() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, _session) = archived_agent_with_session(&office, &mut client).await;
    let poster = HookPoster::for_agent(&office, &agent);

    let status = poster.report("UserPromptSubmit", "").await;

    assert_eq!(status, 404, "the post is refused");
    assert_eq!(status_of_archived(&mut client, &agent).await, "stopped");
    assert_eq!(refusals_with(&mut client, &agent, "archived").await, 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_flood_of_status_reports_for_an_archived_agent_is_rate_limited_before_it_is_recorded() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (agent, _session) = archived_agent_with_session(&office, &mut client).await;
    let poster = HookPoster::for_agent(&office, &agent);

    let started = Instant::now();
    for _ in 0..FLOOD {
        poster.report("UserPromptSubmit", "").await;
    }
    // A busy machine posts for longer, and each second admits its own reports.
    let seconds = usize::try_from(started.elapsed().as_secs()).expect("seconds") + 1;

    let recorded = refusals_with(&mut client, &agent, "archived").await;
    assert!(
        recorded <= seconds * REPORTS_PER_SECOND,
        "{recorded} of {FLOOD} reports were recorded in {seconds} s"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn from_the_confirm_to_the_write_every_agent_made_action_by_or_on_the_set_is_refused() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) = running_placed(
        &office,
        &mut client,
        "lead",
        (Role::Lead, Some(&ceo_id)),
        "",
    )
    .await;
    let in_set = [lead_id.parse().expect("agent id")];

    let archiving = office
        .serving
        .office
        .services
        .hierarchy
        .archiving
        .begin(&in_set);
    let by_the_set = call(&lead, "report.send", &json!({"kind": "info", "text": "hi"})).await;
    let on_the_set = call(
        &ceo,
        "directive.send",
        &json!({"target_agent_id": lead_id, "text": "hello"}),
    )
    .await;
    drop(archiving);
    let after = call(
        &ceo,
        "directive.send",
        &json!({"target_agent_id": lead_id, "text": "hello"}),
    )
    .await;

    assert_refused_as_archived(&by_the_set);
    assert_refused_as_archived(&on_the_set);
    assert_ne!(
        after["error"]["fields"]["reason"], ARCHIVED_REASON,
        "the list is empty again: {after}"
    );
    office.serving.stop().await;
}
