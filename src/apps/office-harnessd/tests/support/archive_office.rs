// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What the archive tests share (0044): an office with a CEO and the team
//! `Web`, the two-step archive and restore of the person, and reads of the
//! record.

use std::path::Path;
use std::sync::Arc;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use serde_json::{Value, json};

use super::office_client::{Client, Office};
use super::secret_agents::{Caller, caller_of};

pub const TEAM_NAME: &str = "Web";
pub const MEMBERS_PER_TEAM: u64 = 2;
pub const AGENTS_PER_TEAM: usize = 3;

/// Sends a request that must succeed and returns its result.
pub async fn ok(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

pub async fn create_ceo(client: &mut Client, office: &Office, name: &str) -> Value {
    create_ceo_in(client, office.work_path(), name, "claude").await
}

/// A CEO whose CLI is `command`, working in `work_folder`.
pub async fn create_ceo_in(
    client: &mut Client,
    work_folder: &str,
    name: &str,
    command: &str,
) -> Value {
    client
        .ask(
            "agent.create",
            json!({
                "name": name,
                "command": command,
                "working_folder": work_folder,
                "role": {"kind": "ceo"},
            }),
        )
        .await
}

/// The CLIs of the agents of a team made by `team_under_with`.
pub struct TeamCommands<'a> {
    pub lead: &'a str,
    pub members: &'a str,
}

fn team_body(work_folder: &str, commands: &TeamCommands, members: u64) -> Value {
    let entry = |pattern: &str, command: &str| json!({"name_pattern": pattern, "command": command, "working_folder": work_folder});
    json!({
        "body_version": 1,
        "lead": entry("{team}-lead", commands.lead),
        "members": [{"entry": entry("{team}-member-{n}", commands.members), "count": members}],
    })
}

/// A CEO with the team `Web`: its lead and two members. Returns the CEO, the
/// agents of the team (the lead first), and the team id.
pub async fn office_with_team(
    client: &mut Client,
    office: &Office,
) -> (String, Vec<String>, String) {
    let ceo = create_ceo(client, office, "Chief").await;
    assert_eq!(ceo["ok"], true, "{ceo}");
    let ceo = ceo["result"]["id"].as_str().expect("id").to_owned();
    team_under(client, office, ceo, "claude").await
}

/// The team `Web`, made of agents whose CLI is `command`, under an existing
/// CEO. Returns the CEO, the agents of the team (the lead first), and the
/// team id.
pub async fn team_under(
    client: &mut Client,
    office: &Office,
    ceo: String,
    command: &str,
) -> (String, Vec<String>, String) {
    let commands = TeamCommands {
        lead: command,
        members: command,
    };
    team_under_with(client, office.work_path(), ceo, &commands, MEMBERS_PER_TEAM).await
}

/// As `team_under`, with a CLI for the lead and another for the members, in
/// `work_folder`, and `members` members.
pub async fn team_under_with(
    client: &mut Client,
    work_folder: &str,
    ceo: String,
    commands: &TeamCommands<'_>,
    members: u64,
) -> (String, Vec<String>, String) {
    let template = ok(
        client,
        "template.save",
        json!({"name": "Squad", "kind": "team", "body": team_body(work_folder, commands, members)}),
    )
    .await;
    let created = ok(
        client,
        "template.create_team",
        json!({
            "template_id": template["template"]["id"],
            "team_name": TEAM_NAME,
            "parent_agent_id": ceo,
        }),
    )
    .await;
    let agents = created["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .map(|agent| agent["id"].as_str().expect("id").to_owned())
        .collect();
    let team = created["team"]["id"].as_str().expect("id").to_owned();
    (ceo, agents, team)
}

/// Restores an agent as the person does: the first request names no set, the
/// stale answer carries the current one, and the second request confirms it.
pub async fn restore(client: &mut Client, agent_id: &str) -> Value {
    let first = client
        .ask(
            "agent.restore",
            json!({"agent_id": agent_id, "expected_agent_ids": [], "expected_team_id": null}),
        )
        .await;
    let Some(current) = first["error"]["fields"]
        .as_object()
        .filter(|fields| fields.contains_key("agent_ids"))
    else {
        return first;
    };
    let team = current["team_ids"].get(0).cloned().unwrap_or(Value::Null);
    client
        .ask(
            "agent.restore",
            json!({
                "agent_id": agent_id,
                "expected_agent_ids": current["agent_ids"],
                "expected_team_id": team,
            }),
        )
        .await
}

pub async fn actions_named(client: &mut Client, agent_id: &str, kind: &str) -> Vec<Value> {
    ok(client, "agent.actions", json!({"agent_id": agent_id}))
        .await
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == kind)
        .cloned()
        .collect()
}

pub async fn ids_of(client: &mut Client, kind: &str) -> Vec<String> {
    ok(client, kind, json!({}))
        .await
        .as_array()
        .expect("agents")
        .iter()
        .map(|agent| agent["id"].as_str().expect("id").to_owned())
        .collect()
}

pub async fn next_of(client: &mut Client, kind: &str) -> Value {
    client.next_event(kind).await
}

/// How long a fake CLI of a test lives: past the longest test, so its call
/// credential stays valid.
const CLI_LIFETIME_SECONDS: u32 = 300;

/// A fake CLI body that hands its session's environment to
/// `<records>/<name>.env`, runs `rest`, and stays alive.
pub fn credential_body(records: &Path, name: &str, rest: &str) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\n{rest}\nsleep {CLI_LIFETIME_SECONDS}\n"
    )
}

/// A CLI tail that keeps writing until `<records>/<flag>` exists, so its
/// agent stays `working` and takes no report or directive.
pub fn busy_until(records: &Path, flag: &str) -> String {
    format!(
        "while [ ! -e {}/{flag} ]; do n=$((n+1)); echo tick $n; sleep 0.1; done",
        records.display()
    )
}

/// Places an agent through the store the server built: the wire has no
/// placement request for an agent that exists.
pub fn place(office: &Office, agent_id: &str, role: Role, parent: Option<&str>) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ));
    PlaceAgentHandler::new(store)
        .handle(PlaceAgentRequest {
            agent_id: agent_id.parse().expect("agent id"),
            role,
            parent_agent_id: parent.map(|id| id.parse().expect("agent id")),
            team_id: None,
        })
        .expect("placement");
}

/// Creates, places, and starts an agent whose CLI hands its call credential
/// to the test and then runs `rest`. Returns the agent and its credential.
pub async fn running_placed(
    office: &Office,
    client: &mut Client,
    name: &str,
    place_as: (Role, Option<&str>),
    rest: &str,
) -> (String, Caller) {
    office
        .clis
        .add(name, &credential_body(office.records_path(), name, rest));
    let agent_id = client.create_agent(office, name, name, None).await;
    place(office, &agent_id, place_as.0, place_as.1);
    client.start(&agent_id).await;
    let caller = caller_of(office.records_path(), name).await;
    (agent_id, caller)
}

/// Marks an agent archived in the database while its session runs, as the
/// moment between the confirm and the stop of an archive leaves it: the
/// credential of the session is still live.
pub fn mark_archived(office: &Office, agent_id: &str) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let marked = connection
        .execute(
            "UPDATE agent_agents SET archived_at = 1, archived_by = 'user', \
             archive_set_id = '00000000-0000-4000-8000-000000000044' WHERE id = ?1",
            [agent_id],
        )
        .expect("the mark");
    assert_eq!(marked, 1, "{agent_id}");
}

/// The status of an archived agent, which  does not show.
pub async fn status_of_archived(client: &mut Client, agent_id: &str) -> String {
    ok(client, "agent.list_archived", json!({}))
        .await
        .as_array()
        .expect("archived agents")
        .iter()
        .find(|agent| agent["id"] == agent_id)
        .and_then(|agent| agent["status"].as_str())
        .expect("the agent is archived")
        .to_owned()
}
