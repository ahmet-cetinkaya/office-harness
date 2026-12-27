// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Structure changes of a CEO agent (0074/FR-002, FR-003, FR-007) through a
//! real server, real agent sessions, and the real helper: a CEO creates a
//! project, a team with its lead, and members, and renames, moves, and
//! re-leads teams and moves members of its subtree, with one record entry and
//! one notification per kept change; a team lead, a target outside the
//! subtree, the rules of the contract, the holds, and the limit refuse with
//! the reason and a record, and change nothing.

mod support;

use std::time::Duration;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{ok, place, running_placed};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, actions_of, call, kind_entries, running_agent};
use tokio::time::timeout;

const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const STRUCTURE_LIMIT: usize = 20;
const LIMIT_NAME: &str = "structure changes by one agent";

/// A CEO over two teams: `Web` (running lead `Lead`, stopped members `Ann`
/// and `Ben`) and `Ops` (stopped lead `Olga`), and `Loner` with no place.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
    lead_id: String,
    lead: Caller,
    web: String,
    ops: String,
    olga: String,
    ann: String,
    ben: String,
    loner: String,
}

async fn stopped(office: &Office, client: &mut Client, name: &str) -> String {
    let command = name.to_lowercase();
    office.clis.add(&command, "sleep 60\n");
    client.create_agent(office, name, &command, None).await
}

async fn team_led_by(client: &mut Client, name: &str, lead: &str) -> String {
    let team = ok(
        client,
        "team.create",
        json!({"name": name, "lead_agent_id": lead}),
    )
    .await;
    team["id"].as_str().expect("team id").to_owned()
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) = running_agent(&office, &mut client, "lead").await;
    let web = team_led_by(&mut client, "Web", &lead_id).await;
    let ann = stopped(&office, &mut client, "Ann").await;
    place(&office, &ann, Role::Member, Some(&lead_id));
    let ben = stopped(&office, &mut client, "Ben").await;
    place(&office, &ben, Role::Member, Some(&lead_id));
    let olga = stopped(&office, &mut client, "Olga").await;
    let ops = team_led_by(&mut client, "Ops", &olga).await;
    let loner = stopped(&office, &mut client, "Loner").await;
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
        lead_id,
        lead,
        web,
        ops,
        olga,
        ann,
        ben,
        loner,
    }
}

async fn entries_of(client: &mut Client, agent_id: &str, kind: &str) -> usize {
    kind_entries(&actions_of(client, agent_id).await, kind).len()
}

async fn notices(client: &mut Client) -> Vec<Value> {
    let listed = client.ask("notification.list", json!({})).await;
    listed["result"]
        .as_array()
        .expect("notifications")
        .iter()
        .filter(|row| row["event"] == "structure_changed")
        .cloned()
        .collect()
}

fn team_of<'tree>(tree: &'tree Value, team_id: &str) -> &'tree Value {
    tree["teams"]
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["id"] == team_id)
        .expect("the team is in the tree")
}

fn member_ids(team: &Value) -> Vec<&str> {
    team["members"]
        .as_array()
        .expect("members")
        .iter()
        .map(|member| member["id"].as_str().expect("id"))
        .collect()
}

fn ok_result(answer: &Value) -> &Value {
    assert_eq!(answer["ok"], true, "{answer}");
    &answer["result"]
}

/// Waits until a window that reads the tree at each change event finds the
/// agent in the team, at most two seconds. The read also passes the events of
/// the change, so the next wait needs an event of its own.
async fn wait_until_shown(window: &mut Client, team_id: &str, agent_id: &str) {
    let shown = async {
        loop {
            window.next_event("hierarchy.changed").await;
            let tree = window.ask("hierarchy.tree", json!({})).await;
            let team = team_of(ok_result(&tree), team_id);
            if team["lead"]["id"] == agent_id || member_ids(team).contains(&agent_id) {
                return;
            }
        }
    };
    timeout(LIVE_UPDATE_LIMIT, shown)
        .await
        .expect("the window shows the agent within two seconds");
}

/// US1 and SC-001: a project, a team with a new lead, and two members, each
/// recorded with the CEO as actor, told to the person, and shown to a window
/// within two seconds.
#[tokio::test]
async fn a_ceo_builds_a_project_a_team_with_its_lead_and_two_members() {
    let mut fixture = fixture().await;
    let mut watcher = fixture.office.client().await;
    let ceo_id = fixture.ceo_id.clone();
    let folder = fixture.office.work_path();
    fixture.office.clis.add("cleo", "sleep 60\n");
    fixture.office.clis.add("dan", "sleep 60\n");

    let project = call(
        &fixture.ceo,
        "project.create",
        &json!({"name": "Shop", "folder": folder}),
    )
    .await;
    let project_id = ok_result(&project)["id"].as_str().expect("id").to_owned();
    let shown = timeout(LIVE_UPDATE_LIMIT, watcher.next_event("project.changed"))
        .await
        .expect("the window hears the new project within two seconds");
    assert_eq!(shown["project_id"], project_id.as_str(), "{shown}");
    let team = call(
        &fixture.ceo,
        "team.create",
        &json!({"name": "Checkout", "project_id": project_id,
                "lead": {"name": "Cleo", "command": "cleo"}}),
    )
    .await;
    let team = ok_result(&team);
    let team_id = team["id"].as_str().expect("team id").to_owned();
    let new_lead = team["lead_agent_id"].as_str().expect("lead").to_owned();
    wait_until_shown(&mut watcher, &team_id, &new_lead).await;
    let mut new_agents = vec![new_lead.clone()];
    for name in ["Dan", "Eve"] {
        let member = call(
            &fixture.ceo,
            "agent.create",
            &json!({"name": name, "command": "dan",
                    "role": {"kind": "member", "parent_agent_id": new_lead}}),
        )
        .await;
        let member_id = ok_result(&member)["id"].as_str().expect("id").to_owned();
        wait_until_shown(&mut watcher, &team_id, &member_id).await;
        new_agents.push(member_id);
    }

    let tree = ok_result(&fixture.client.ask("hierarchy.tree", json!({})).await).clone();
    let created = team_of(&tree, &team_id);
    assert_eq!(created["lead"]["id"], new_lead.as_str());
    assert_eq!(created["project_id"], project_id.as_str());
    assert_eq!(member_ids(created).len(), 2, "{created}");
    assert_eq!(
        entries_of(&mut fixture.client, &ceo_id, "structure_change").await,
        2,
        "the project and the team"
    );
    let ceo_as_actor = json!(format!("agent:{ceo_id}"));
    for agent_id in &new_agents {
        let actions = actions_of(&mut fixture.client, agent_id).await;
        let hire_entries = kind_entries(&actions, "create");
        assert_eq!(hire_entries.len(), 1, "{actions:?}");
        assert_eq!(hire_entries[0]["actor"], ceo_as_actor);
    }
    let notices = notices(&mut fixture.client).await;
    assert_eq!(notices.len(), 2, "{notices:?}");
    assert!(
        notices
            .iter()
            .all(|notice| !notice.to_string().contains("cleo")),
        "a notice names no command: {notices:?}"
    );
}

/// US2/S1, S2: renames and moves of a team, a lead change, and a move of a
/// member between two teams of the subtree; two renames of one team keep the
/// later one, both recorded.
#[tokio::test]
async fn a_ceo_renames_moves_and_re_leads_teams_and_moves_a_member() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    let project = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Site", "folder": fixture.office.work_path()}),
    )
    .await;
    let project_id = project["id"].as_str().expect("id").to_owned();
    let web = fixture.web.clone();
    let ops = fixture.ops.clone();

    for (name, expected) in [("Front", "Web"), ("Frontend", "Front")] {
        let renamed = call(
            &fixture.ceo,
            "team.rename",
            &json!({"team_id": web, "name": name, "expected_name": expected}),
        )
        .await;
        ok_result(&renamed);
    }
    let moved = call(
        &fixture.ceo,
        "team.move",
        &json!({"team_id": web, "project_id": project_id, "expected_project_id": null}),
    )
    .await;
    ok_result(&moved);
    let (ann, ben, lead_id) = (
        fixture.ann.clone(),
        fixture.ben.clone(),
        fixture.lead_id.clone(),
    );
    let re_led = call(
        &fixture.ceo,
        "team.change_lead",
        &json!({"team_id": web, "new_lead_id": ann, "old_lead_stays": true,
                "expected_lead_id": lead_id}),
    )
    .await;
    ok_result(&re_led);
    let member_moved = call(
        &fixture.ceo,
        "agent.move",
        &json!({"agent_id": ben, "team_id": ops, "expected_team_id": web,
                "expected_role": "member"}),
    )
    .await;
    ok_result(&member_moved);

    let tree = ok_result(&fixture.client.ask("hierarchy.tree", json!({})).await).clone();
    assert!(tree.to_string().contains("Frontend"), "{tree}");
    let front = team_of(&tree, &web);
    assert_eq!(front["project_id"], project_id.as_str(), "{front}");
    assert_eq!(front["lead"]["id"], ann.as_str(), "{front}");
    assert!(member_ids(front).contains(&lead_id.as_str()), "{front}");
    let ops_team = team_of(&tree, &ops);
    assert!(member_ids(ops_team).contains(&ben.as_str()), "{ops_team}");
    assert_eq!(
        entries_of(&mut fixture.client, &ceo_id, "structure_change").await,
        5
    );
    assert_eq!(notices(&mut fixture.client).await.len(), 5);
    for moved in [&ann, &ben] {
        let actions = actions_of(&mut fixture.client, moved).await;
        let place_changes = kind_entries(&actions, "place_change");
        assert!(!place_changes.is_empty(), "{actions:?}");
        for entry in place_changes {
            assert_eq!(entry["actor"], format!("agent:{ceo_id}"), "{entry}");
        }
    }
}

/// PB-3 of 0040 as modified, FR-003 rules: the refusals of the route, each
/// recorded for the caller, and nothing changes.
#[tokio::test]
async fn the_rules_of_the_contract_refuse_and_record_and_change_nothing() {
    let mut fixture = fixture().await;
    let (web, ops, ann, loner, ceo_id) = (
        fixture.web.clone(),
        fixture.ops.clone(),
        fixture.ann.clone(),
        fixture.loner.clone(),
        fixture.ceo_id.clone(),
    );
    let tree_before = fixture.client.ask("hierarchy.tree", json!({})).await["result"].clone();
    let lead_id = fixture.lead_id.clone();
    let lead_cases = [
        (
            "team.rename",
            json!({"team_id": web, "name": "X", "expected_name": "Web"}),
        ),
        (
            "project.create",
            json!({"name": "Mine", "folder": fixture.office.work_path()}),
        ),
    ];
    for (kind, fields) in lead_cases {
        let before = entries_of(&mut fixture.client, &lead_id, "refused").await;
        let answer = call(&fixture.lead, kind, &fields).await;
        let (code, message) = error_text(&answer);
        assert_eq!(code, "refused", "{kind}: {answer}");
        assert!(message.contains("team lead"), "{kind}: {answer}");
        assert_eq!(
            entries_of(&mut fixture.client, &lead_id, "refused").await,
            before + 1
        );
    }
    let ceo_cases = [
        (
            "agent.move",
            json!({"agent_id": ann, "team_id": null, "expected_team_id": web,
                    "expected_role": "member"}),
            "refused",
        ),
        (
            "agent.move",
            json!({"agent_id": loner, "team_id": ops, "expected_team_id": null,
                    "expected_role": null}),
            "refused",
        ),
        (
            "team.create",
            json!({"name": "Rogue", "lead_agent_id": ann}),
            "refused",
        ),
        (
            "team.change_lead",
            json!({"team_id": ops, "new_lead_id": ceo_id, "old_lead_stays": true,
                    "expected_lead_id": fixture.olga}),
            "refused",
        ),
        (
            "team.change_lead",
            json!({"team_id": ops, "new_lead_id": ann, "expected_lead_id": fixture.olga}),
            "invalid",
        ),
        (
            "team.rename",
            json!({"team_id": "00000000-0000-4000-8000-000000000074", "name": "X",
                    "expected_name": "Y"}),
            "not_found",
        ),
    ];
    for (kind, fields, wanted) in ceo_cases {
        let before = entries_of(&mut fixture.client, &ceo_id, "refused").await;
        let answer = call(&fixture.ceo, kind, &fields).await;
        let (code, _) = error_text(&answer);
        assert_eq!(code, wanted, "{kind}: {answer}");
        assert_eq!(
            entries_of(&mut fixture.client, &ceo_id, "refused").await,
            before + 1,
            "{kind}: {answer}"
        );
    }
    let tree_after = fixture.client.ask("hierarchy.tree", json!({})).await["result"].clone();
    assert_eq!(tree_after, tree_before);
    assert_eq!(
        entries_of(&mut fixture.client, &ceo_id, "structure_change").await,
        0
    );
}

/// The person's own rule decides a taken project name, recorded for the CEO.
#[tokio::test]
async fn a_taken_project_name_is_refused_by_the_person_rule_and_recorded() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    let folder = fixture.office.work_path();
    ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Taken", "folder": folder}),
    )
    .await;
    let before = entries_of(&mut fixture.client, &ceo_id, "refused").await;

    let answer = call(
        &fixture.ceo,
        "project.create",
        &json!({"name": "Taken", "folder": folder}),
    )
    .await;

    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(
        entries_of(&mut fixture.client, &ceo_id, "refused").await,
        before + 1
    );
    assert_eq!(notices(&mut fixture.client).await, Vec::<Value>::new());
}

/// 0007: a hold of the office or of the target refuses a change.
#[tokio::test]
async fn a_hold_of_the_office_or_of_a_target_lead_refuses_a_change() {
    let mut fixture = fixture().await;
    let web = fixture.web.clone();
    let lead_id = fixture.lead_id.clone();
    let rename = json!({"team_id": web, "name": "Held", "expected_name": "Web"});

    ok(
        &mut fixture.client,
        "hold.set",
        json!({"agent_id": lead_id}),
    )
    .await;
    let answer = call(&fixture.ceo, "team.rename", &rename).await;
    assert_eq!(error_text(&answer).0, "refused", "{answer}");
    ok(
        &mut fixture.client,
        "hold.release",
        json!({"agent_id": lead_id}),
    )
    .await;
    ok(&mut fixture.client, "hold.set", json!({})).await;
    let answer = call(&fixture.ceo, "team.rename", &rename).await;
    assert_eq!(error_text(&answer).0, "refused", "{answer}");
}

/// SC-006: the 21st kept change in 60 seconds is refused with the limit.
#[tokio::test]
async fn the_twenty_first_structure_change_in_a_minute_is_refused_with_the_limit() {
    let fixture = fixture().await;
    let folder = fixture.office.work_path();
    for index in 0..STRUCTURE_LIMIT {
        let answer = call(
            &fixture.ceo,
            "project.create",
            &json!({"name": format!("P{index}"), "folder": folder}),
        )
        .await;
        assert_eq!(answer["ok"], true, "{index}: {answer}");
    }

    let answer = call(
        &fixture.ceo,
        "project.create",
        &json!({"name": "One too many", "folder": folder}),
    )
    .await;

    let (code, message) = error_text(&answer);
    assert_eq!(code, "refused", "{answer}");
    assert!(message.contains(LIMIT_NAME), "{answer}");
}
