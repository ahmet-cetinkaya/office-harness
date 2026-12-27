// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The weekly review of a memory (0101/FR-010) through a real server with a
//! set clock: its schedule, its runs, and who may change it.

mod support;

use std::time::Duration;

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{ok, restore};
use support::fake_cli::FakeClis;
use support::memory_office::{Fixture, busy, entry_fields, member, open_review, ready, waiting};
use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::{actions_of, call, kind_entries};
use support::set_clock::SetClock;
use tokio::time::{sleep, timeout};

const LIMIT: Duration = Duration::from_secs(20);
const TICK: Duration = Duration::from_millis(50);
const MONDAY_AT_TEN: &str = "2026-03-02T10:00:00Z";
const MINUTES_TO_RUN: i64 = 5;
const MINUTES_OF_A_WEEK: i64 = 7 * 24 * 60;

fn options(clock: &'static SetClock) -> ServerOptions {
    ServerOptions {
        schedule_tick: TICK,
        schedule_time: Some(clock),
        ..ServerOptions::default()
    }
}

async fn open(clock: &'static SetClock) -> Fixture {
    let office = Box::pin(Office::open_with_options(FakeClis::new(), options(clock))).await;
    Box::pin(Fixture::in_office(office)).await
}

fn mondays() -> Value {
    json!({"kind": "weekly", "days": ["mon"], "time": "10:05"})
}

fn review_by(scope: &Value, agent: &str) -> Value {
    json!({"scope": scope, "agent_id": agent, "repeat": mondays(), "is_on": true})
}

fn team_scope(team: &str) -> Value {
    json!({"kind": "team", "id": team})
}

async fn set(client: &mut Client, fields: Value) {
    let answer = ok(client, "memory.weekly_review.set", fields).await;
    assert_eq!(answer, json!({}));
}

/// The setting as the Memory tab shows it.
async fn setting(client: &mut Client, scope: &Value) -> Value {
    let list = ok(client, "memory.list", json!({"scope": scope})).await;
    list["checks"]["weekly_review"].clone()
}

async fn schedules(client: &mut Client) -> Vec<Value> {
    let list = ok(client, "schedule.list", json!({})).await;
    list["schedules"].as_array().expect("schedules").clone()
}

/// Archives the agent and what is below it, as the window does after its
/// question.
async fn archive(client: &mut Client, agent: &str) {
    let first = json!({"agent_id": agent, "expected_agent_ids": [], "expected_temp_ids": [],
                       "expected_team_ids": []});
    let counted = client.ask("agent.archive", first).await;
    let counts = &counted["error"]["fields"];
    let archive = json!({"agent_id": agent, "expected_agent_ids": counts["agent_ids"],
                         "expected_temp_ids": counts["temp_ids"],
                         "expected_team_ids": counts["team_ids"]});
    ok(client, "agent.archive", archive).await;
}

/// The newest run of the schedule when the schedule has this many.
async fn run_number(client: &mut Client, schedule: &Value, number: usize) -> Value {
    let fields = json!({"schedule_id": schedule});
    timeout(LIMIT, async {
        loop {
            let history = ok(client, "schedule.history", fields.clone()).await;
            let runs = history["runs"].as_array().expect("runs");
            if runs.len() >= number && !runs[0]["result"].is_null() {
                return runs[0].clone();
            }
            sleep(TICK).await;
        }
    })
    .await
    .expect("a run in time")
}

/// SC-009, first part: a run opens a review, and the report ends it.
#[tokio::test]
async fn a_weekly_run_asks_the_agent_for_a_review() {
    let clock = SetClock::leak_at(MONDAY_AT_TEN);
    let mut fixture = open(clock).await;
    let scope = team_scope(&fixture.web);
    let rex = member(&mut fixture, "rex", ready).await;
    let client = &mut fixture.client;
    assert!(setting(client, &scope).await.is_null());

    set(client, review_by(&scope, &rex.id)).await;
    let shown = setting(client, &scope).await;
    assert_eq!(
        (&shown["agent_name"], &shown["repeat"], &shown["is_on"]),
        (&json!("rex"), &mondays(), &json!(true))
    );
    let schedule = schedules(client).await.remove(0);
    assert_eq!(schedule["id"], shown["schedule_id"]);
    assert_eq!(schedule["memory_scope"]["name"], "Web");

    clock.pass_minutes(MINUTES_TO_RUN);
    let run = run_number(client, &shown["schedule_id"], 1).await;
    assert_ne!(run["result"], "skipped", "{run}");
    assert_eq!(open_review(client, &scope).await["agent_id"], rex.id);
    let fields = entry_fields("Found", &json!("team"));
    let write = call(&rex.caller, "memory.add", &fields).await;
    assert_eq!(write["result"]["status"], "waits_for_person", "{write}");

    timeout(LIMIT, async {
        while !waiting(client, &rex.id).await.is_empty() {
            sleep(TICK).await;
        }
    })
    .await
    .expect("the request is typed");
    let done = json!({"kind": "done", "text": "reviewed"});
    assert_eq!(call(&rex.caller, "report.send", &done).await["ok"], true);
    assert!(open_review(client, &scope).await.is_null());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_run_starts_no_second_review_and_none_for_an_agent_without_the_memory() {
    let clock = SetClock::leak_at(MONDAY_AT_TEN);
    let mut fixture = open(clock).await;
    let scope = team_scope(&fixture.web);
    let bea = member(&mut fixture, "bea", busy).await;
    let lea = fixture.lea.id.clone();
    let client = &mut fixture.client;
    set(client, review_by(&scope, &bea.id)).await;
    let schedule = setting(client, &scope).await["schedule_id"].clone();
    let start = json!({"scope": scope, "agent_id": lea});
    let review = ok(client, "memory.review.start", start).await;

    clock.pass_minutes(MINUTES_TO_RUN);
    let run = run_number(client, &schedule, 1).await;
    assert_eq!(run["result"], "skipped", "{run}");
    let reason = run["reason"].as_str().expect("reason");
    assert!(reason.contains("review"), "{run}");
    assert_eq!(open_review(client, &scope).await["agent_id"], lea);
    ok(client, "memory.review.end", review).await;

    let moved = json!({"agent_id": bea.id, "team_id": fixture.ops,
                       "expected_team_id": fixture.web, "expected_role": "member"});
    ok(client, "agent.move", moved).await;
    clock.pass_minutes(MINUTES_OF_A_WEEK);
    let run = run_number(client, &schedule, 2).await;
    assert_eq!(run["result"], "skipped", "{run}");
    assert_eq!(run["reason"], "the agent can no longer read this memory");
    assert!(open_review(client, &scope).await.is_null());
    assert_eq!(waiting(client, &bea.id).await, Vec::<Value>::new());
    fixture.office.serving.stop().await;
}

/// The end of the person takes the request of the run back, and so does a
/// start of the server.
#[tokio::test]
async fn a_request_that_waits_goes_with_its_review() {
    let clock = SetClock::leak_at(MONDAY_AT_TEN);
    let mut fixture = open(clock).await;
    let scope = team_scope(&fixture.web);
    let bea = member(&mut fixture, "bea", busy).await;
    let client = &mut fixture.client;
    set(client, review_by(&scope, &bea.id)).await;
    let schedule = setting(client, &scope).await["schedule_id"].clone();

    clock.pass_minutes(MINUTES_TO_RUN);
    run_number(client, &schedule, 1).await;
    let entries = waiting(client, &bea.id).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["editable"], false, "{entries:?}");
    let edit = json!({"agent_id": bea.id, "entry_id": entries[0]["entry_id"],
                      "version": entries[0]["version"], "text": "do something else"});
    let refused = client.ask("directive.waiting.edit", edit).await;
    assert_eq!(refused["result"]["edited"], false, "{refused}");
    let review = open_review(client, &scope).await["review_id"].clone();
    ok(client, "memory.review.end", json!({"review_id": review})).await;
    assert_eq!(waiting(client, &bea.id).await, Vec::<Value>::new());
    let run = run_number(client, &schedule, 1).await;
    assert_ne!(run["result"], "waiting", "{run}");

    clock.pass_minutes(MINUTES_OF_A_WEEK);
    run_number(client, &schedule, 2).await;
    assert_eq!(waiting(client, &bea.id).await.len(), 1);
    let restart = fixture
        .office
        .restart_editing(Leave::Normally, options(clock), |_| {});
    let office = Box::pin(restart).await;
    let mut client = office.client().await;
    assert!(open_review(&mut client, &scope).await.is_null());
    assert_eq!(waiting(&mut client, &bea.id).await, Vec::<Value>::new());
    let run = run_number(&mut client, &schedule, 2).await;
    assert_ne!(run["result"], "waiting", "{run}");
    office.serving.stop().await;
}

#[tokio::test]
async fn only_the_person_changes_the_schedule_of_a_review_and_only_its_agent_and_time() {
    let clock = SetClock::leak_at(MONDAY_AT_TEN);
    let mut fixture = open(clock).await;
    let scope = team_scope(&fixture.web);
    let (max, lea) = (fixture.max.id.clone(), fixture.lea.id.clone());
    set(&mut fixture.client, review_by(&scope, &max)).await;
    let schedule = schedules(&mut fixture.client).await.remove(0);
    let id = &schedule["id"];
    let edit = json!({"schedule_id": id, "name": "Review", "text": schedule["text"],
                      "target_agent_id": max, "repeat": mondays(), "on": true});

    let by_agent = [
        ("schedule.save", edit.clone()),
        ("schedule.switch", json!({"schedule_id": id, "on": false})),
        ("schedule.delete", json!({"schedule_id": id})),
    ];
    for (kind, mut fields) in by_agent {
        fields["expected_version"] = schedule["version"].clone();
        let answer = call(&fixture.lea.caller, kind, &fields).await;
        assert_eq!(error_text(&answer).0, "refused", "{kind}: {answer}");
    }
    let refused = actions_of(&mut fixture.client, &lea).await;
    assert_eq!(kind_entries(&refused, "refused").len(), 3);
    let client = &mut fixture.client;
    assert_eq!(schedules(client).await, std::slice::from_ref(&schedule));

    let broken = [
        ("text", json!("other words")),
        ("repeat", json!({"kind": "every_hours", "hours": 4})),
        (
            "repeat",
            json!({"kind": "weekly", "days": ["mon", "tue"], "time": "10:05"}),
        ),
    ];
    for (field, value) in broken {
        let mut fields = edit.clone();
        fields[field] = value;
        let answer = client.ask("schedule.save", fields).await;
        assert_eq!(error_text(&answer).0, "invalid", "{field}: {answer}");
    }
    let outside = json!({"kind": "team", "id": fixture.ops});
    let answer = client
        .ask("memory.weekly_review.set", review_by(&outside, &max))
        .await;
    assert_eq!(
        answer["error"]["fields"][0]["field"], "agent_id",
        "{answer}"
    );
    let gone = team_scope("00000000-0000-4000-8000-000000000000");
    let answer = client
        .ask("memory.weekly_review.set", review_by(&gone, &max))
        .await;
    assert_eq!(error_text(&answer).0, "not_found", "{answer}");

    let mut moved = edit.clone();
    moved["target_agent_id"] = json!(lea);
    ok(client, "schedule.save", moved).await;
    assert_eq!(setting(client, &scope).await["agent_name"], "lea");
    set(client, json!({"scope": scope, "is_on": false})).await;
    assert!(setting(client, &scope).await.is_null());
    assert_eq!(schedules(client).await, Vec::<Value>::new());
    fixture.office.serving.stop().await;
}

/// Each change of the tree looks for reviews of deleted memories, also while
/// a restore moves the team back.
#[tokio::test]
async fn a_restore_beside_other_changes_never_deletes_the_weekly_review() {
    const ROUNDS: usize = 10;
    const RENAMES: usize = 5;
    let mut fixture = Box::pin(open(SetClock::leak_at(MONDAY_AT_TEN))).await;
    let web = team_scope(&fixture.web);
    let (max, lea) = (fixture.max.id.clone(), fixture.lea.id.clone());
    set(&mut fixture.client, review_by(&web, &max)).await;
    let mut other = fixture.office.client().await;
    let mut name = "Ops".to_owned();
    for _ in 0..ROUNDS {
        archive(&mut fixture.client, &lea).await;
        let renames = async {
            for _ in 0..RENAMES {
                let new_name = format!("{name}+");
                let rename = json!({"team_id": fixture.ops, "name": new_name,
                                    "expected_name": name});
                ok(&mut other, "team.rename", rename).await;
                name = new_name;
            }
        };
        let (restored, ()) = tokio::join!(restore(&mut fixture.client, &lea), renames);
        assert_eq!(restored["ok"], true, "{restored}");
        assert_eq!(schedules(&mut fixture.client).await.len(), 1);
    }
    fixture.office.serving.stop().await;
}

/// The schedule is off while the team is archived, and goes with a team and a
/// project.
#[tokio::test]
async fn a_weekly_review_follows_its_team_and_its_project() {
    let clock = SetClock::leak_at(MONDAY_AT_TEN);
    let mut fixture = open(clock).await;
    let web = team_scope(&fixture.web);
    let project = json!({"kind": "project", "id": fixture.project});
    let (max, lea) = (fixture.max.id.clone(), fixture.lea.id.clone());
    let client = &mut fixture.client;
    set(client, review_by(&web, &max)).await;
    set(client, review_by(&project, &lea)).await;
    archive(client, &lea).await;

    let shown = schedules(client).await;
    let of_web = shown
        .iter()
        .find(|schedule| schedule["memory_scope"]["kind"] == "team")
        .expect("the review of the team");
    assert_eq!(of_web["off_reason"], "scope_archived", "{of_web}");
    let switch = json!({"schedule_id": of_web["id"], "on": true});
    let refused = client.ask("schedule.switch", switch).await;
    assert_eq!(refused["ok"], false, "{refused}");

    let delete = json!({"agent_id": lea, "include_descendants": true, "descendant_count": 1});
    ok(client, "agent.delete", delete).await;
    let delete = json!({"project_id": fixture.project, "confirm": true,
                        "expected_memory_entries": 0});
    ok(client, "project.delete", delete).await;
    assert_eq!(schedules(client).await, Vec::<Value>::new());
    fixture.office.serving.stop().await;
}
