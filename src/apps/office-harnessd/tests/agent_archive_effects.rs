// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What an archive does besides the tree (0044 D7, D13): the Needs you item
//! goes, the waiting directives and reports of the set are withdrawn and
//! recorded, the schedules that name the set go off and stay off, the holds
//! and the bulk resume leave out the archived, and the refusals name the
//! archive.

mod support;

use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{actions_named, office_with_team, ok, restore, running_placed};
use support::fake_cli::FakeClis;
use support::office_client::{Client, ENDLESS_TYPING_PAUSE, Office};
use support::secret_agents::{Caller, call};

const QUESTION: &str = "printf 'Do you want to proceed? (y/n)\\n'";
const WITHDRAWN: &str = "withdrawn before typing";
const ARCHIVED_REASON: &str = "the agent was archived";
const RECORD_READS: usize = 600;
const READ_PAUSE: std::time::Duration = std::time::Duration::from_millis(50);

/// An office in which a person's input holds the office's text back for the
/// whole test.
async fn office_that_waits_for_the_person() -> Office {
    Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            person_typing_pause: ENDLESS_TYPING_PAUSE,
            ..ServerOptions::default()
        },
    )
    .await
}

/// A CEO that a person just typed to, so a report to it waits, and a lead
/// under it that shows a question, so a directive to it waits and its item is
/// in Needs you. Neither wait depends on how fast a CLI writes.
/// Returns the CEO, its credential, the lead, and its credential.
async fn typed_to_ceo_over_asking_lead(
    office: &Office,
    client: &mut Client,
) -> (String, Caller, String, Caller) {
    let (ceo, ceo_caller) =
        running_placed(office, client, "ceo", (Role::Ceo, None), "echo ready").await;
    let (lead, lead_caller) = running_placed(
        office,
        client,
        "lead",
        (Role::Lead, Some(&ceo)),
        &format!("{QUESTION}\nsleep 300"),
    )
    .await;
    client.press_enter(&ceo).await;
    client.wait_for_status(&lead, "waiting_for_input").await;
    (ceo, ceo_caller, lead, lead_caller)
}

async fn needs_you_agents(client: &mut Client) -> Vec<String> {
    let listed = ok(client, "needs_you.list", json!({})).await;
    listed["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|item| item["agent_id"].as_str().map(str::to_owned))
        .collect()
}

/// Waits until the agent has an item in Needs you.
async fn wait_for_item(client: &mut Client, agent_id: &str) {
    for _ in 0..RECORD_READS {
        if needs_you_agents(client)
            .await
            .iter()
            .any(|id| id == agent_id)
        {
            return;
        }
        tokio::time::sleep(READ_PAUSE).await;
    }
    panic!("no Needs you item for {agent_id}");
}

/// The entry of `action` in the record of the agent whose result holds
/// `needle`, read back until the delivery thread has written it.
async fn entry_with(client: &mut Client, agent_id: &str, action: &str, needle: &str) -> Value {
    for _ in 0..RECORD_READS {
        let found = actions_named(client, agent_id, action)
            .await
            .into_iter()
            .find(|entry| {
                entry["result"]
                    .as_str()
                    .is_some_and(|result| result.contains(needle))
            });
        if let Some(entry) = found {
            return entry;
        }
        tokio::time::sleep(READ_PAUSE).await;
    }
    panic!("no {action} entry of {agent_id} holds {needle:?}");
}

#[tokio::test]
async fn an_archive_removes_the_item_and_withdraws_and_records_the_directive_and_the_report() {
    let office = office_that_waits_for_the_person().await;
    let mut client = office.client().await;
    let (ceo, ceo_caller, lead, lead_caller) =
        typed_to_ceo_over_asking_lead(&office, &mut client).await;
    wait_for_item(&mut client, &lead).await;
    let directive = call(
        &ceo_caller,
        "directive.send",
        &json!({"target_agent_id": lead, "text": "check the build"}),
    )
    .await;
    assert_eq!(directive["result"]["delivery"], "waiting", "{directive}");
    let report = call(
        &lead_caller,
        "report.send",
        &json!({"kind": "info", "text": "half done"}),
    )
    .await;
    assert_eq!(report["result"]["delivery"], "waiting", "{report}");

    let archived = client.archive(&lead).await;

    assert_eq!(archived["ok"], true, "{archived}");
    assert!(
        !needs_you_agents(&mut client).await.contains(&lead),
        "the item of the archived agent is gone"
    );
    for agent in [&lead, &ceo] {
        entry_with(&mut client, agent, "directive", WITHDRAWN).await;
        let report = entry_with(&mut client, agent, "report", WITHDRAWN).await;
        assert!(
            report["result"]
                .as_str()
                .expect("result")
                .contains(ARCHIVED_REASON),
            "a report that the set sent is withdrawn for the archive: {report}"
        );
    }
    office.serving.stop().await;
}

/// How each task delivery ended, in the order the office accepted them; a
/// delivery that has not ended reads `None`.
fn delivery_end_reasons(office: &Office) -> Vec<Option<String>> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .prepare("SELECT end_reason FROM agent_task_deliveries ORDER BY accepted_at, rowid")
        .expect("prepare")
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

#[tokio::test]
async fn an_archive_withdraws_a_waiting_task_directive_and_ends_its_delivery_as_withdrawn() {
    let office = office_that_waits_for_the_person().await;
    let mut client = office.client().await;
    let (ceo, ceo_caller, lead, _lead_caller) =
        typed_to_ceo_over_asking_lead(&office, &mut client).await;
    wait_for_item(&mut client, &lead).await;
    let task = call(
        &ceo_caller,
        "directive.send",
        &json!({"target_agent_id": lead, "text": "fix the login form", "task_name": "fix login"}),
    )
    .await;
    assert_eq!(task["result"]["task_id"], "T-1", "{task}");
    assert_eq!(task["result"]["delivery"], "waiting", "{task}");
    assert_eq!(
        delivery_end_reasons(&office),
        [None],
        "the delivery is open"
    );

    let archived = client.archive(&lead).await;

    assert_eq!(archived["ok"], true, "{archived}");
    for agent in [&lead, &ceo] {
        let entry = entry_with(&mut client, agent, "directive", WITHDRAWN).await;
        assert!(
            entry["result"]
                .as_str()
                .expect("result")
                .contains(ARCHIVED_REASON),
            "{entry}"
        );
    }
    assert_eq!(
        delivery_end_reasons(&office),
        [Some("withdrawn".to_owned())]
    );
    office.serving.stop().await;
}

/// Three schedules of one lead's subtree: the person's for a member, the
/// person's new-temp schedule under the lead, and the lead's own for another
/// member. Returns the lead, its members, and the ids of the three.
struct ScheduledSubtree {
    lead: String,
    members: Vec<String>,
    schedules: Vec<String>,
}

fn every_four_hours() -> Value {
    json!({"kind": "every_hours", "hours": 4})
}

fn save_fields(name: &str, target: &str) -> Value {
    json!({"name": name, "text": "run the tests", "target_agent_id": target,
           "repeat": every_four_hours(), "on": true})
}

async fn scheduled_subtree(office: &Office, client: &mut Client) -> ScheduledSubtree {
    let (ceo, _) = running_placed(office, client, "ceo", (Role::Ceo, None), "").await;
    let (lead, lead_caller) =
        running_placed(office, client, "lead", (Role::Lead, Some(&ceo)), "").await;
    let mut members = Vec::new();
    for name in ["Ana", "Ben"] {
        let member = client.create_agent(office, name, "claude", None).await;
        support::archive_office::place(office, &member, Role::Member, Some(&lead));
        members.push(member);
    }
    let by_person = ok(
        client,
        "schedule.save",
        save_fields("by the person", &members[0]),
    )
    .await;
    let new_temp = ok(
        client,
        "schedule.save",
        json!({"name": "a new temp", "text": "check", "target_kind": "new_temp",
               "parent_agent_id": lead, "cli_command": "claude",
               "working_folder": office.work_path(), "own_worktree": false,
               "repeat": every_four_hours(), "on": true}),
    )
    .await;
    let by_lead = call(
        &lead_caller,
        "schedule.save",
        &save_fields("by the lead", &members[1]),
    )
    .await;
    assert_eq!(by_lead["ok"], true, "{by_lead}");
    let schedules = [&by_person, &new_temp, &by_lead["result"]]
        .iter()
        .map(|saved| saved["schedule"]["id"].as_str().expect("id").to_owned())
        .collect();
    ScheduledSubtree {
        lead,
        members,
        schedules,
    }
}

async fn schedules_of(client: &mut Client) -> Vec<Value> {
    ok(client, "schedule.list", json!({})).await["schedules"]
        .as_array()
        .expect("schedules")
        .clone()
}

fn assert_off_for_the_archive(schedules: &[Value], ids: &[String]) {
    for id in ids {
        let schedule = schedules
            .iter()
            .find(|schedule| schedule["id"] == json!(id))
            .expect("the schedule is listed");
        assert_eq!(schedule["on"], false, "{schedule}");
        assert_eq!(schedule["off_reason"], "agent_archived", "{schedule}");
    }
}

#[tokio::test]
async fn an_archive_switches_off_the_target_the_new_temp_parent_and_the_maker_schedules_for_good() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let subtree = scheduled_subtree(&office, &mut client).await;

    let archived = client.archive(&subtree.lead).await;

    assert_eq!(archived["ok"], true, "{archived}");
    assert_off_for_the_archive(&schedules_of(&mut client).await, &subtree.schedules);
    let saved = client
        .ask("schedule.save", save_fields("again", &subtree.members[0]))
        .await;
    assert_eq!(saved["ok"], false, "{saved}");
    assert!(saved.to_string().contains("target_archived"), "{saved}");
    let temp_saved = client
        .ask(
            "schedule.save",
            json!({"name": "temp again", "text": "check", "target_kind": "new_temp",
                   "parent_agent_id": subtree.lead, "cli_command": "claude",
                   "working_folder": office.work_path(), "own_worktree": false,
                   "repeat": every_four_hours(), "on": true}),
        )
        .await;
    assert_eq!(temp_saved["ok"], false, "{temp_saved}");
    assert!(
        temp_saved.to_string().contains("parent_archived"),
        "{temp_saved}"
    );
    let switched = client
        .ask(
            "schedule.switch",
            json!({"schedule_id": subtree.schedules[0], "on": true}),
        )
        .await;
    assert_eq!(switched["ok"], false, "{switched}");

    let restored = restore(&mut client, &subtree.lead).await;

    assert_eq!(restored["ok"], true, "{restored}");
    assert_off_for_the_archive(&schedules_of(&mut client).await, &subtree.schedules);
    office.serving.stop().await;
}

fn held_agents(held: &Value) -> Vec<&str> {
    held["agents"]
        .as_array()
        .expect("held")
        .iter()
        .filter_map(|hold| hold["agent_id"].as_str())
        .collect()
}

#[tokio::test]
async fn a_held_archived_agent_is_not_listed_as_held_and_is_again_after_the_restore() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (_ceo, team_agents, _team) = office_with_team(&mut client, &office).await;
    let lead = &team_agents[0];
    ok(&mut client, "hold.set", json!({"agent_id": lead})).await;
    assert!(held_agents(&ok(&mut client, "hold.list", json!({})).await).contains(&lead.as_str()));

    let archived = client.archive(lead).await;

    assert_eq!(archived["ok"], true, "{archived}");
    let held = ok(&mut client, "hold.list", json!({})).await;
    assert!(
        !held_agents(&held).contains(&lead.as_str()),
        "the archived agent is not on the list: {held}"
    );
    let restored = restore(&mut client, lead).await;
    assert_eq!(restored["ok"], true, "{restored}");
    let held = ok(&mut client, "hold.list", json!({})).await;
    assert!(held_agents(&held).contains(&lead.as_str()), "{held}");
    office.serving.stop().await;
}

fn mark_interrupted(office: &Office, agent_id: &str) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .execute(
            "UPDATE agent_agents SET status = 'interrupted' WHERE id = ?1",
            [agent_id],
        )
        .expect("the status");
}

#[tokio::test]
async fn the_resume_plan_omits_an_interrupted_archived_agent() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo, team_agents, _team) = office_with_team(&mut client, &office).await;
    let lead = &team_agents[0];
    let archived = client.archive(lead).await;
    assert_eq!(archived["ok"], true, "{archived}");
    mark_interrupted(&office, lead);
    mark_interrupted(&office, &ceo);

    let plan = loop {
        let plan = ok(&mut client, "resume.plan", json!({})).await;
        if plan["sweeping"] == false {
            break plan;
        }
        tokio::time::sleep(READ_PAUSE).await;
    };

    let listed: Vec<&str> = plan["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .filter_map(|entry| entry["agent_id"].as_str())
        .collect();
    assert_eq!(listed, [ceo.as_str()], "only the active agent is planned");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_project_used_only_by_archived_agents_and_teams_is_refused_with_their_names_as_archived()
{
    let office = Office::open().await;
    office.clis.add("fake-cli", "echo up; sleep 30");
    let mut client = office.client().await;
    let project = ok(
        &mut client,
        "project.create",
        json!({"name": "Docs", "folder": office.work_path()}),
    )
    .await;
    let team = ok(
        &mut client,
        "team.create",
        json!({
            "name": "Web",
            "project_id": project["id"],
            "lead": {"name": "Lea", "command": "fake-cli", "working_folder": office.work_path()},
        }),
    )
    .await;
    let lead = team["lead_agent_id"].as_str().expect("lead").to_owned();
    let archived = client.archive(&lead).await;
    assert_eq!(archived["ok"], true, "{archived}");

    let refused = client
        .ask("project.delete", json!({"project_id": project["id"]}))
        .await;

    assert_eq!(refused["error"]["code"], "conflict", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "project Docs is still used by the agents Lea (archived) and the teams Web (archived)"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_new_agent_or_team_with_an_archived_name_is_refused_with_the_archive_as_the_reason() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo, team_agents, _team) = office_with_team(&mut client, &office).await;
    let archived = client.archive(&team_agents[0]).await;
    assert_eq!(archived["ok"], true, "{archived}");

    let agent = client
        .ask(
            "agent.create",
            json!({"name": "Web-lead", "command": "claude", "working_folder": office.work_path()}),
        )
        .await;
    let renamed = client
        .ask("agent.update", json!({"agent_id": ceo, "name": "Web-lead"}))
        .await;
    let team = client
        .ask(
            "team.create",
            json!({"name": "web", "lead": {"name": "Other", "command": "claude",
                   "working_folder": office.work_path()}}),
        )
        .await;

    assert_eq!(agent["error"]["code"], "conflict", "{agent}");
    assert!(
        agent["error"]["message"]
            .as_str()
            .expect("message")
            .contains("archived"),
        "{agent}"
    );
    assert_eq!(renamed["ok"], false, "{renamed}");
    assert_eq!(renamed["error"]["fields"][0]["field"], "name", "{renamed}");
    assert!(
        renamed
            .to_string()
            .contains("an archived agent already has this name"),
        "{renamed}"
    );
    assert_eq!(team["error"]["code"], "conflict", "{team}");
    assert!(
        team["error"]["message"]
            .as_str()
            .expect("message")
            .contains("archived"),
        "{team}"
    );
    office.serving.stop().await;
}
