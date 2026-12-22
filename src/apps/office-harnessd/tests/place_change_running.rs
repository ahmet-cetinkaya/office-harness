// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Place changes against running agents (0040): a move, a lead change, and a
//! team delete keep every CLI process and session, type nothing, withdraw
//! what waited on the old place, and keep each hold that covered an agent.

mod support;

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::{Role, TreeRow};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use serde_json::{Value, json};
use support::fake_cli::{OWN_PROCESS, host_pid};
use support::office_client::{Client, Office, wait_for};

/// The real server binary that the fake CLIs run as the helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");

/// How long a test watches for a restart or a typed byte after the changes.
const SETTLE: Duration = Duration::from_secs(1);

/// The rounds that SC-004 and SC-012 count.
const MOVE_ROUNDS: usize = 10;
const LEAD_CHANGE_ROUNDS: usize = 10;
const HOLD_ROUNDS: usize = 5;

/// The members of the team in SC-012, and the agents of the team in SC-010.
const LEAD_CHANGE_MEMBERS: usize = 3;
const DELETED_TEAM_MEMBERS: usize = 4;

const KEPT_REASON: &str = "kept on a change of place";
const WITHDRAWN: &str = "withdrawn before typing";

/// A fake CLI that notes its process id, hands its environment over, shows
/// an input line, and keeps the first byte typed into it: a restart notes a
/// second process id, and any typing leaves a `.typed` file.
fn watched_body(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "echo {OWN_PROCESS} >> {folder}/{name}.pids\nenv > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\necho ready\nstty raw echo\ndd bs=1 count=1 of={folder}/{name}.typed 2>/dev/null\nsleep 60\n"
    )
}

/// A fake CLI that hands its environment over and keeps writing until
/// `<records>/<name>.free` exists, so it stays `working` and a directive or
/// report to it waits; then it shows an input line and keeps the first byte
/// typed into it.
fn busy_body(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\nwhile [ ! -e {folder}/{name}.free ]; do n=$((n+1)); echo tick $n; sleep 0.1; done\necho ready\nstty raw echo\ndd bs=1 count=1 of={folder}/{name}.typed 2>/dev/null\nsleep 60\n"
    )
}

/// Lets a `busy_body` agent stop writing and show its input line.
fn free(records: &Path, name: &str) {
    fs::write(records.join(format!("{name}.free")), "").expect("flag");
}

/// A fake CLI that shows an input line and keeps the first `count` bytes
/// typed into it.
fn typed_capture_body(records: &Path, name: &str, count: usize) -> String {
    format!(
        "echo ready\nstty raw echo\ndd bs=1 count={count} of={}/{name}.typed 2>/dev/null\nsleep 60\n",
        records.display()
    )
}

fn store_of(office: &Office) -> Arc<dyn HierarchyStore> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ))
}

/// Places an agent through the same store the server built: the wire has no
/// placement request, so the test writes the place directly.
fn place(office: &Office, agent_id: &str, role: Role, parent: Option<&str>) {
    PlaceAgentHandler::new(store_of(office))
        .handle(PlaceAgentRequest {
            agent_id: agent_id.parse().expect("agent id"),
            role,
            parent_agent_id: parent.map(|id| id.parse().expect("agent id")),
            team_id: None,
        })
        .expect("placement");
}

async fn ok(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

/// An agent whose CLI is `body`, created under `name`, not started.
async fn agent(office: &Office, client: &mut Client, name: &str, body: &str) -> String {
    office.clis.add(name, body);
    client.create_agent(office, name, name, None).await
}

async fn ceo(office: &Office, client: &mut Client) -> String {
    let ceo = agent(office, client, "chief", "sleep 60").await;
    place(office, &ceo, Role::Ceo, None);
    ceo
}

/// A team named `name` led by `lead`, made over the wire.
async fn team(client: &mut Client, name: &str, lead: &str) -> String {
    let created = ok(
        client,
        "team.create",
        json!({"name": name, "lead_agent_id": lead}),
    )
    .await;
    created["id"].as_str().expect("team id").to_owned()
}

async fn tree(client: &mut Client) -> Value {
    ok(client, "hierarchy.tree", json!({})).await
}

fn all_agents(tree: &Value) -> Vec<&Value> {
    let teams = tree["teams"].as_array().expect("teams");
    let team_agents = teams.iter().flat_map(|team| {
        std::iter::once(&team["lead"]).chain(team["members"].as_array().expect("members"))
    });
    tree["ceo"]
        .as_object()
        .map(|_| &tree["ceo"])
        .into_iter()
        .chain(team_agents)
        .chain(tree["unassigned"].as_array().expect("unassigned"))
        .collect()
}

fn agent_in(tree: &Value, agent_id: &str) -> Value {
    all_agents(tree)
        .into_iter()
        .find(|agent| agent["id"] == agent_id)
        .expect("the agent is in the tree")
        .clone()
}

fn team_in<'tree>(tree: &'tree Value, team_id: &str) -> &'tree Value {
    tree["teams"]
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["id"] == team_id)
        .expect("the team is in the tree")
}

/// Moves `agent_id` into `team_id`, with the place the tree shows now as the
/// expected one.
async fn move_agent(client: &mut Client, agent_id: &str, team_id: &str) -> Value {
    let now = agent_in(&tree(client).await, agent_id);
    ok(
        client,
        "agent.move",
        json!({"agent_id": agent_id, "team_id": team_id,
               "expected_team_id": now["team_id"], "expected_role": now["role"]}),
    )
    .await
}

async fn change_lead(client: &mut Client, team_id: &str, old_lead: &str, new_lead: &str) -> Value {
    ok(
        client,
        "team.change_lead",
        json!({"team_id": team_id, "new_lead_id": new_lead,
               "old_lead_stays": true, "expected_lead_id": old_lead}),
    )
    .await
}

async fn held_agents(client: &mut Client) -> HashSet<String> {
    let holds = ok(client, "hold.list", json!({})).await;
    holds["agents"]
        .as_array()
        .expect("agent holds")
        .iter()
        .map(|hold| hold["agent_id"].as_str().expect("agent id").to_owned())
        .collect()
}

async fn actions_of(client: &mut Client, agent_id: &str) -> Vec<Value> {
    let answer = ok(client, "agent.actions", json!({"agent_id": agent_id})).await;
    answer.as_array().expect("entries").clone()
}

async fn place_changes_of(client: &mut Client, agent_id: &str) -> Vec<Value> {
    actions_of(client, agent_id)
        .await
        .into_iter()
        .filter(|entry| entry["action"] == "place_change")
        .collect()
}

async fn first_process_id(records: &Path, name: &str) -> String {
    let path = records.join(format!("{name}.pids"));
    wait_for("the process id", || {
        fs::read_to_string(&path)
            .ok()
            .and_then(|ids| ids.lines().next().map(str::to_owned))
    })
    .await
}

fn is_process_running(process_id: &str) -> bool {
    let Some(pid) = host_pid(process_id) else {
        return false;
    };
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .status()
        .is_ok_and(|status| status.success())
}

/// The agent still runs its first CLI process, started no second one, and
/// got nothing typed.
fn assert_kept_and_untouched(records: &Path, name: &str, process_id: &str) {
    let ids = fs::read_to_string(records.join(format!("{name}.pids"))).expect("process ids");
    assert_eq!(ids.lines().collect::<Vec<_>>(), [process_id], "{name}");
    assert!(is_process_running(process_id), "{name}");
    let typed = fs::read(records.join(format!("{name}.typed"))).unwrap_or_default();
    assert_eq!(typed, Vec::<u8>::new(), "{name}");
}

/// Starts each named agent and waits until its CLI noted its process id.
async fn start_watched(
    client: &mut Client,
    records: &Path,
    agents: &[(&str, &str)],
) -> Vec<String> {
    let mut process_ids = Vec::new();
    for (name, agent_id) in agents {
        client.start(agent_id).await;
        process_ids.push(first_process_id(records, name).await);
    }
    process_ids
}

#[tokio::test]
async fn ten_moves_of_a_running_member_keep_its_process_and_type_nothing() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let records = office.records_path().to_owned();
    ceo(&office, &mut client).await;
    let web_lead = agent(
        &office,
        &mut client,
        "web-lead",
        &watched_body(&records, "web-lead"),
    )
    .await;
    let api_lead = agent(
        &office,
        &mut client,
        "api-lead",
        &watched_body(&records, "api-lead"),
    )
    .await;
    let web = team(&mut client, "Web", &web_lead).await;
    let api = team(&mut client, "Api", &api_lead).await;
    let member = agent(
        &office,
        &mut client,
        "member",
        &watched_body(&records, "member"),
    )
    .await;
    place(&office, &member, Role::Member, Some(&web_lead));
    let watched = [
        ("web-lead", web_lead.as_str()),
        ("api-lead", api_lead.as_str()),
        ("member", member.as_str()),
    ];
    let process_ids = start_watched(&mut client, &records, &watched).await;

    for round in 0..MOVE_ROUNDS {
        let (to, lead) = if round % 2 == 0 {
            (&api, &api_lead)
        } else {
            (&web, &web_lead)
        };
        let moved = move_agent(&mut client, &member, to).await;
        assert_eq!(moved["changed"][0]["new_team_id"], json!(to), "{moved}");
        assert_eq!(moved["changed"][0]["new_parent_id"], json!(lead), "{moved}");
    }
    tokio::time::sleep(SETTLE).await;

    for ((name, _), process_id) in watched.iter().zip(&process_ids) {
        assert_kept_and_untouched(&records, name, process_id);
    }
    assert_eq!(
        agent_in(&tree(&mut client).await, &member)["team_id"],
        json!(web)
    );
    assert_eq!(
        place_changes_of(&mut client, &member).await.len(),
        MOVE_ROUNDS
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn five_moves_out_from_under_a_held_lead_keep_the_member_held_by_its_own_hold() {
    let office = Office::open().await;
    let mut client = office.client().await;
    ceo(&office, &mut client).await;
    let web_lead = agent(&office, &mut client, "web-lead", "sleep 60").await;
    let api_lead = agent(&office, &mut client, "api-lead", "sleep 60").await;
    let web = team(&mut client, "Web", &web_lead).await;
    let api = team(&mut client, "Api", &api_lead).await;
    let member = agent(&office, &mut client, "member", "sleep 60").await;
    place(&office, &member, Role::Member, Some(&web_lead));
    ok(&mut client, "hold.set", json!({"agent_id": web_lead})).await;

    for _ in 0..HOLD_ROUNDS {
        let moved = move_agent(&mut client, &member, &api).await;

        assert_eq!(
            moved["kept_holds"],
            json!([{"agent_id": member, "set_by": "user", "reason": KEPT_REASON}]),
            "{moved}"
        );
        assert!(held_agents(&mut client).await.contains(&member));
        let entry = place_changes_of(&mut client, &member)
            .await
            .pop()
            .expect("entry");
        assert!(
            entry["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains(KEPT_REASON)),
            "{entry}"
        );
        ok(&mut client, "hold.release", json!({"agent_id": member})).await;
        move_agent(&mut client, &member, &web).await;
    }
    office.serving.stop().await;
}

/// The lead, then the members, of a team whose agents all run.
struct RunningTeam {
    team_id: String,
    agents: Vec<(String, String)>,
    process_ids: Vec<String>,
}

async fn running_team(office: &Office, client: &mut Client, member_count: usize) -> RunningTeam {
    let records = office.records_path().to_owned();
    let mut agents = Vec::new();
    for index in 0..=member_count {
        let name = format!("agent-{index}");
        let agent_id = agent(office, client, &name, &watched_body(&records, &name)).await;
        agents.push((name, agent_id));
    }
    let lead = agents[0].1.clone();
    let team_id = team(client, "Squad", &lead).await;
    for (_, member) in &agents[1..] {
        place(office, member, Role::Member, Some(&lead));
    }
    let named: Vec<(&str, &str)> = agents
        .iter()
        .map(|(name, agent_id)| (name.as_str(), agent_id.as_str()))
        .collect();
    let process_ids = start_watched(client, &records, &named).await;
    RunningTeam {
        team_id,
        agents,
        process_ids,
    }
}

impl RunningTeam {
    fn assert_kept_and_untouched(&self, records: &Path) {
        for ((name, _), process_id) in self.agents.iter().zip(&self.process_ids) {
            assert_kept_and_untouched(records, name, process_id);
        }
    }

    fn ids(&self) -> Vec<&str> {
        self.agents
            .iter()
            .map(|(_, agent_id)| agent_id.as_str())
            .collect()
    }
}

#[tokio::test]
async fn ten_lead_changes_of_a_running_team_keep_every_process_and_reparent_the_team() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let records = office.records_path().to_owned();
    let ceo = ceo(&office, &mut client).await;
    let squad = running_team(&office, &mut client, LEAD_CHANGE_MEMBERS).await;
    let ids = squad.ids();
    let mut lead = ids[0];
    let mut changed_entries = 0;

    for round in 1..=LEAD_CHANGE_ROUNDS {
        let new_lead = ids[round % ids.len()];
        let changed = change_lead(&mut client, &squad.team_id, lead, new_lead).await;
        changed_entries += changed["changed"].as_array().expect("changed").len();
        let tree = tree(&mut client).await;
        let team = team_in(&tree, &squad.team_id);
        assert_eq!(team["lead"]["id"], new_lead, "{tree}");
        let members: HashSet<&str> = team["members"]
            .as_array()
            .expect("members")
            .iter()
            .map(|member| member["id"].as_str().expect("id"))
            .collect();
        let others: HashSet<&str> = ids.iter().copied().filter(|id| *id != new_lead).collect();
        assert_eq!(members, others, "{tree}");
        for entry in changed["changed"].as_array().expect("changed") {
            let parent = if entry["agent_id"] == new_lead {
                &ceo
            } else {
                new_lead
            };
            assert_eq!(entry["new_parent_id"], json!(parent), "{changed}");
        }
        lead = new_lead;
    }
    tokio::time::sleep(SETTLE).await;

    squad.assert_kept_and_untouched(&records);
    let mut recorded = 0;
    for agent_id in &ids {
        let entries = place_changes_of(&mut client, agent_id).await;
        assert!(
            entries.iter().all(|entry| entry["actor"] == "user"),
            "{entries:?}"
        );
        recorded += entries.len();
    }
    assert_eq!(recorded, changed_entries);
    office.serving.stop().await;
}

#[tokio::test]
async fn five_lead_changes_with_the_old_lead_held_keep_every_held_agent_held() {
    let office = Office::open().await;
    let mut client = office.client().await;
    ceo(&office, &mut client).await;
    let mut ids = Vec::new();
    for index in 0..=LEAD_CHANGE_MEMBERS {
        ids.push(agent(&office, &mut client, &format!("agent-{index}"), "sleep 60").await);
    }
    let team_id = team(&mut client, "Squad", &ids[0]).await;
    for member in &ids[1..] {
        place(&office, member, Role::Member, Some(&ids[0]));
    }
    let mut lead = ids[0].clone();

    for round in 1..=HOLD_ROUNDS {
        if !held_agents(&mut client).await.contains(&lead) {
            ok(&mut client, "hold.set", json!({"agent_id": lead})).await;
        }
        let new_lead = ids[round % ids.len()].clone();
        change_lead(&mut client, &team_id, &lead, &new_lead).await;

        let held = held_agents(&mut client).await;
        assert!(
            held.contains(&lead),
            "the old lead keeps its hold: {held:?}"
        );
        assert!(
            held.contains(&new_lead),
            "the new lead keeps the cover: {held:?}"
        );
        lead = new_lead;
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_team_delete_keeps_five_running_agents_running_with_no_team() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let records = office.records_path().to_owned();
    ceo(&office, &mut client).await;
    let squad = running_team(&office, &mut client, DELETED_TEAM_MEMBERS).await;

    let cancelled = client
        .ask(
            "team.delete",
            json!({"team_id": squad.team_id, "confirm": false}),
        )
        .await;
    assert_eq!(cancelled["ok"], false, "{cancelled}");
    team_in(&tree(&mut client).await, &squad.team_id);
    ok(
        &mut client,
        "team.delete",
        json!({"team_id": squad.team_id, "confirm": true}),
    )
    .await;
    tokio::time::sleep(SETTLE).await;

    squad.assert_kept_and_untouched(&records);
    // An agent with no place is left out of the tree; the client shows it in
    // the No team group of its project.
    let tree = tree(&mut client).await;
    let placed: HashSet<&str> = all_agents(&tree)
        .into_iter()
        .filter_map(|agent| agent["id"].as_str())
        .collect();
    for agent_id in squad.ids() {
        assert!(!placed.contains(agent_id), "{tree}");
    }
    office.serving.stop().await;
}

/// The call credential and server file of an agent's live session.
struct Sender {
    credential: String,
    server_file: String,
}

async fn sender_of(records: &Path, name: &str) -> Sender {
    let path = records.join(format!("{name}.env"));
    let env = wait_for("the sender's environment", || {
        fs::read_to_string(&path).ok()
    })
    .await;
    let value = |variable: &str| {
        env.lines()
            .find_map(|line| line.strip_prefix(&format!("{variable}=")))
            .expect(variable)
            .to_owned()
    };
    Sender {
        credential: value("OFFICE_HARNESS_AGENT_TOKEN"),
        server_file: value("OFFICE_HARNESS_SERVER_FILE"),
    }
}

async fn call(sender: &Sender, kind: &str, fields: &Value) -> Value {
    let (kind, fields) = (kind.to_owned(), fields.to_string());
    let (credential, server_file) = (sender.credential.clone(), sender.server_file.clone());
    let output = tokio::task::spawn_blocking(move || {
        Command::new(HELPER)
            .args(["agent-call", &kind, &fields])
            .env("OFFICE_HARNESS_AGENT_TOKEN", credential)
            .env("OFFICE_HARNESS_SERVER_FILE", server_file)
            .output()
            .expect("helper")
    })
    .await
    .expect("helper task");
    serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json")
}

/// The entry of `action` in the record of `agent_id` whose result names a
/// withdrawal, once it is there.
async fn withdrawal_of(client: &mut Client, agent_id: &str, action: &str) -> Value {
    for _ in 0..600 {
        let found = actions_of(client, agent_id)
            .await
            .into_iter()
            .find(|entry| {
                entry["action"] == action
                    && entry["result"]
                        .as_str()
                        .is_some_and(|result| result.contains(WITHDRAWN))
            });
        if let Some(entry) = found {
            return entry;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no {action} entry of {agent_id} names a withdrawal");
}

/// The report line that the office types into the parent's terminal, with
/// the Enter that follows it (0015 contract).
fn report_line(name: &str, sender: &str, kind: &str, text: &str) -> String {
    format!("[report from {name} ({sender}): {kind}] {text}\r")
}

#[tokio::test]
async fn a_move_withdraws_what_waited_on_the_old_lead_and_the_next_report_goes_to_the_new_one() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let records = office.records_path().to_owned();
    ceo(&office, &mut client).await;
    let web_lead = agent(
        &office,
        &mut client,
        "web-lead",
        &busy_body(&records, "web-lead"),
    )
    .await;
    let member = agent(
        &office,
        &mut client,
        "member",
        &busy_body(&records, "member"),
    )
    .await;
    let next_report = "on the new team";
    let line = report_line("member", &member, "done", next_report);
    let api_lead = agent(
        &office,
        &mut client,
        "api-lead",
        &typed_capture_body(&records, "api-lead", line.len()),
    )
    .await;
    team(&mut client, "Web", &web_lead).await;
    let api = team(&mut client, "Api", &api_lead).await;
    place(&office, &member, Role::Member, Some(&web_lead));
    for agent_id in [&web_lead, &member, &api_lead] {
        client.start(agent_id).await;
    }
    client.wait_for_status(&web_lead, "working").await;
    client.wait_for_status(&member, "working").await;
    client.wait_for_status(&api_lead, "waiting_for_input").await;
    let (lead_session, member_session) = (
        sender_of(&records, "web-lead").await,
        sender_of(&records, "member").await,
    );
    let directive = call(
        &lead_session,
        "directive.send",
        &json!({"target_agent_id": member, "text": "keep going"}),
    )
    .await;
    assert_eq!(directive["result"]["delivery"], "waiting", "{directive}");
    let report = call(
        &member_session,
        "report.send",
        &json!({"kind": "done", "text": "for the old lead"}),
    )
    .await;
    assert_eq!(report["result"]["delivery"], "waiting", "{report}");

    move_agent(&mut client, &member, &api).await;
    // A waiting item is checked against the tree again right before it would
    // be typed, so each target must get ready for its withdrawal.
    free(&records, "member");
    free(&records, "web-lead");

    let withdrawn_directive = withdrawal_of(&mut client, &web_lead, "directive").await;
    assert_eq!(
        withdrawn_directive["actor"],
        json!(format!("agent:{web_lead}"))
    );
    let withdrawn_report = withdrawal_of(&mut client, &member, "report").await;
    assert_eq!(withdrawn_report["actor"], json!(format!("agent:{member}")));
    let next = call(
        &member_session,
        "report.send",
        &json!({"kind": "done", "text": next_report}),
    )
    .await;
    assert_eq!(next["ok"], true, "{next}");
    let typed_path = records.join("api-lead.typed");
    let typed = wait_for("the report line", || {
        fs::read(&typed_path)
            .ok()
            .filter(|bytes| bytes.len() == line.len())
    })
    .await;
    assert_eq!(String::from_utf8(typed).expect("utf-8"), line);
    for name in ["member", "web-lead"] {
        let typed = fs::read(records.join(format!("{name}.typed"))).unwrap_or_default();
        assert_eq!(typed, Vec::<u8>::new(), "{name}");
    }
    office.serving.stop().await;
}

/// The stored place of an agent: its role, parent, and team.
fn stored_row(office: &Office, agent_id: &str) -> TreeRow {
    let agent_id = agent_id.parse().expect("agent id");
    store_of(office)
        .snapshot()
        .expect("tree")
        .rows
        .into_iter()
        .find(|row| row.agent_id == agent_id)
        .expect("the agent has a place")
}

#[tokio::test]
async fn a_temp_stays_under_its_parent_through_a_lead_change_and_a_team_delete() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let records = office.records_path().to_owned();
    ceo(&office, &mut client).await;
    let lead = agent(
        &office,
        &mut client,
        "web-lead",
        &watched_body(&records, "web-lead"),
    )
    .await;
    let member = agent(&office, &mut client, "member", "sleep 60").await;
    let team_id = team(&mut client, "Web", &lead).await;
    place(&office, &member, Role::Member, Some(&lead));
    client.start(&lead).await;
    let lead_session = sender_of(&records, "web-lead").await;
    office.clis.add("helper", "sleep 60");
    let created = call(
        &lead_session,
        "agent.create",
        &json!({"name": "helper", "command": "helper", "working_folder": office.work_path(),
               "temp": true, "objective": "check the build"}),
    )
    .await;
    assert_eq!(created["ok"], true, "{created}");
    let temp = created["result"]["id"]
        .as_str()
        .expect("temp id")
        .to_owned();
    let temp_place = stored_row(&office, &temp);
    assert_eq!(
        temp_place.parent_agent_id,
        Some(lead.parse().expect("agent id"))
    );

    change_lead(&mut client, &team_id, &lead, &member).await;
    assert_eq!(stored_row(&office, &temp), temp_place);
    ok(
        &mut client,
        "team.delete",
        json!({"team_id": team_id, "confirm": true}),
    )
    .await;

    let after_delete = stored_row(&office, &temp);
    assert_eq!(after_delete.parent_agent_id, temp_place.parent_agent_id);
    assert_eq!(after_delete.team_id, None);
    office.serving.stop().await;
}
