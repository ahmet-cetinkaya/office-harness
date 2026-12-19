// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Definition changes by agents (0037/FR-008, FR-010) through a real server,
//! real agent sessions, and the real helper: a team lead changes the
//! definition of a member of its subtree while the switch is on, with a
//! record, a notification, and a broadcast; the role, the subtree, the
//! switch, the holds, the limit, the status lock, and the secret-holder rule
//! refuse with the reason and a record, and change nothing.

mod support;

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use serde_json::{Value, json};
use support::archive_office::mark_archived;
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{
    Caller, FIRST_VALUE, agent_body, call, caller_of, contains, data_folder_bytes, grant, save,
};
use tokio::time::timeout;

const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const SWITCH: &str = "agents_edit_definitions";
const CREATE_LIMIT: &str = "limit_creates_per_agent";
const OLD_COMMAND: &str = "old-cli";
const NEW_COMMAND: &str = "new-cli --distinct-flag";
const PLACEHOLDER: &str = "[secret API_KEY]";
const SECRET_HOLDER_FIELDS: [&str; 3] = ["command", "working_folder", "project_id"];

fn store_of(office: &Office) -> Arc<dyn HierarchyStore> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ))
}

fn place_lead_with_team(office: &Office, lead: &str, team: &str) {
    hierarchy_application::CreateTeamHandler::new(
        store_of(office),
        Arc::new(office_harnessd::bridges::SystemClock),
    )
    .handle(
        &hierarchy_application::commands::create_team::CreateTeamRequest {
            name: team.to_owned(),
            project_id: None,
            lead_agent_id: lead.parse().expect("agent id"),
        },
    )
    .expect("team");
}

fn place_member(office: &Office, member: &str, lead: &str) {
    hierarchy_application::PlaceAgentHandler::new(store_of(office))
        .handle(
            hierarchy_application::commands::place_agent::PlaceAgentRequest {
                agent_id: member.parse().expect("agent id"),
                role: Role::Member,
                parent_agent_id: Some(lead.parse().expect("agent id")),
                team_id: None,
            },
        )
        .expect("placement");
}

/// A team lead `Lead` and a member `Peer` that are running, its stopped
/// member `Member` and its `Worker` that runs, and another team lead with a
/// stopped member `Outsider`.
struct Fixture {
    office: Office,
    client: Client,
    lead_id: String,
    lead: Caller,
    peer_id: String,
    peer: Caller,
    member_id: String,
    worker_id: String,
    outsider_id: String,
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let records = office.records_path().to_owned();
    for name in ["lead", "peer", "other"] {
        office.clis.add(name, &agent_body(&records, name));
    }
    office.clis.add(OLD_COMMAND, "sleep 60\n");
    office.clis.add("new-cli", "sleep 60\n");
    office.clis.add("worker", "echo ready\nsleep 60\n");
    let mut client = office.client().await;
    let lead_id = client.create_agent(&office, "Lead", "lead", None).await;
    place_lead_with_team(&office, &lead_id, "The Team");
    let peer_id = client.create_agent(&office, "Peer", "peer", None).await;
    place_member(&office, &peer_id, &lead_id);
    let member_id = client
        .create_agent(&office, "Member", OLD_COMMAND, None)
        .await;
    place_member(&office, &member_id, &lead_id);
    let worker_id = client.create_agent(&office, "Worker", "worker", None).await;
    place_member(&office, &worker_id, &lead_id);
    let other_id = client
        .create_agent(&office, "Other Lead", "other", None)
        .await;
    place_lead_with_team(&office, &other_id, "Another Team");
    let outsider_id = client
        .create_agent(&office, "Outsider", OLD_COMMAND, None)
        .await;
    place_member(&office, &outsider_id, &other_id);
    for id in [&lead_id, &peer_id, &worker_id] {
        client.start(id).await;
    }
    client.wait_for_status(&worker_id, "working").await;
    let (lead, peer) = (
        caller_of(&records, "lead").await,
        caller_of(&records, "peer").await,
    );
    Fixture {
        office,
        client,
        lead_id,
        lead,
        peer_id,
        peer,
        member_id,
        worker_id,
        outsider_id,
    }
}

impl Fixture {
    async fn lead_updates(&self, fields: Value) -> Value {
        call(&self.lead, "agent.update", &fields).await
    }

    async fn agent(&mut self, id: &str) -> Value {
        let listed = self.client.ask("agent.list", json!({})).await;
        listed["result"]
            .as_array()
            .expect("agents")
            .iter()
            .find(|agent| agent["id"] == id)
            .expect("the agent is listed")
            .clone()
    }

    async fn entries(&mut self, id: &str, action: &str) -> Vec<Value> {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": id}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == action)
            .cloned()
            .collect()
    }

    async fn refusals(&mut self, id: &str) -> usize {
        self.entries(id, "refused").await.len()
    }

    async fn notices(&mut self) -> Vec<Value> {
        let listed = self.client.ask("notification.list", json!({})).await;
        listed["result"]
            .as_array()
            .expect("notifications")
            .iter()
            .filter(|row| row["event"] == "definition_changed")
            .cloned()
            .collect()
    }

    async fn needs_you_count(&mut self) -> usize {
        let answer = self.client.ask("needs_you.list", json!({})).await;
        answer["result"]["items"].as_array().expect("items").len()
    }

    /// Asserts that `answer` is a refusal that the record holds once more
    /// for `asker`, and returns the answer's message.
    async fn assert_refused_once_more(
        &mut self,
        answer: &Value,
        asker: &str,
        before: usize,
    ) -> String {
        let (code, message) = error_text(answer);
        assert_eq!(code, "refused", "{answer}");
        assert_eq!(self.refusals(asker).await, before + 1, "{answer}");
        message.to_owned()
    }
}

fn rename(target: &str, name: &str) -> Value {
    json!({"agent_id": target, "name": name})
}

fn command_of(target: &str) -> Value {
    json!({"agent_id": target, "command": NEW_COMMAND})
}

#[tokio::test]
async fn a_lead_changes_the_command_of_a_stopped_member_with_one_record_and_one_notice() {
    let mut fixture = fixture().await;
    // The worker's quiet period adds a waiting item of its own; let it land
    // before the count, so the count changes only by what the update adds.
    let worker = fixture.worker_id.clone();
    fixture
        .client
        .wait_for_status(&worker, "waiting_for_input")
        .await;
    let items_before = fixture.needs_you_count().await;
    let member = fixture.member_id.clone();

    let answer = fixture.lead_updates(command_of(&member)).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["changed"], json!(["command"]));
    assert_eq!(fixture.agent(&member).await["command"], NEW_COMMAND);
    let lead_id = fixture.lead_id.clone();
    let records = fixture.entries(&member, "definition_change").await;
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0]["actor"], format!("agent:{lead_id}"));
    assert!(!records[0].to_string().contains(NEW_COMMAND), "{records:?}");
    let notices = fixture.notices().await;
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert_eq!(notices[0]["agent_id"], member);
    let detail = notices[0]["detail"].as_str().expect("detail");
    assert!(
        detail.contains("Lead") && detail.contains("command"),
        "{detail}"
    );
    assert!(!notices[0].to_string().contains(NEW_COMMAND), "{notices:?}");
    assert_eq!(fixture.needs_you_count().await, items_before);
}

#[tokio::test]
async fn an_unchanged_save_by_a_lead_writes_no_record_and_no_notice_and_gives_its_slot_back() {
    let mut fixture = fixture().await;
    fixture.client.set_setting(CREATE_LIMIT, "1").await;
    let member = fixture.member_id.clone();

    let unchanged = fixture.lead_updates(rename(&member, "Member")).await;
    let renamed = fixture.lead_updates(rename(&member, "Renamed")).await;

    assert_eq!(unchanged["ok"], true, "{unchanged}");
    assert_eq!(renamed["ok"], true, "{renamed}");
    assert_eq!(fixture.entries(&member, "definition_change").await.len(), 1);
    assert_eq!(fixture.notices().await.len(), 1);
}

#[tokio::test]
async fn a_member_a_stranger_the_lead_itself_and_the_switch_are_refused_and_recorded() {
    let mut fixture = fixture().await;
    let (lead, peer) = (fixture.lead_id.clone(), fixture.peer_id.clone());
    let (member, outsider) = (fixture.member_id.clone(), fixture.outsider_id.clone());

    let before = fixture.refusals(&peer).await;
    let by_member = call(&fixture.peer, "agent.update", &rename(&member, "Taken")).await;
    fixture
        .assert_refused_once_more(&by_member, &peer, before)
        .await;

    let before = fixture.refusals(&lead).await;
    let outside = fixture.lead_updates(rename(&outsider, "Taken")).await;
    fixture
        .assert_refused_once_more(&outside, &lead, before)
        .await;

    let before = fixture.refusals(&lead).await;
    let itself = fixture.lead_updates(rename(&lead, "Taken")).await;
    fixture
        .assert_refused_once_more(&itself, &lead, before)
        .await;

    fixture.client.set_setting(SWITCH, "off").await;
    let before = fixture.refusals(&lead).await;
    let switched_off = fixture.lead_updates(rename(&member, "Taken")).await;
    let reason = fixture
        .assert_refused_once_more(&switched_off, &lead, before)
        .await;
    assert!(reason.contains("switched this off"), "{reason}");

    for id in [&member, &outsider, &lead] {
        assert_ne!(fixture.agent(id).await["name"], "Taken");
    }
    assert_eq!(fixture.notices().await.len(), 0);
    assert_eq!(fixture.entries(&member, "definition_change").await.len(), 0);
}

#[tokio::test]
async fn the_switch_is_read_at_each_request() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();

    fixture.client.set_setting(SWITCH, "off").await;
    let off = fixture.lead_updates(rename(&member, "First")).await;
    fixture.client.set_setting(SWITCH, "on").await;
    let on = fixture.lead_updates(rename(&member, "Second")).await;
    fixture.client.set_setting(SWITCH, "off").await;
    let off_again = fixture.lead_updates(rename(&member, "Third")).await;

    assert_eq!(error_text(&off).0, "refused", "{off}");
    assert_eq!(on["ok"], true, "{on}");
    assert_eq!(error_text(&off_again).0, "refused", "{off_again}");
    assert_eq!(fixture.agent(&member).await["name"], "Second");
}

#[tokio::test]
async fn a_hold_on_the_office_the_target_or_the_asker_refuses_and_records_each_time() {
    let mut fixture = fixture().await;
    let (lead, member) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let scopes = [
        json!({}),
        json!({"agent_id": member}),
        json!({"agent_id": lead}),
    ];

    for scope in scopes {
        fixture.client.ask("hold.set", scope.clone()).await;
        let before = fixture.refusals(&lead).await;
        let answer = fixture.lead_updates(rename(&member, "Held")).await;
        let reason = fixture
            .assert_refused_once_more(&answer, &lead, before)
            .await;
        assert!(reason.contains("hold"), "{reason}");
        fixture.client.ask("hold.release", scope).await;
    }

    assert_eq!(fixture.agent(&member).await["name"], "Member");
    assert_eq!(fixture.notices().await.len(), 0);
}

#[tokio::test]
async fn the_limit_of_creates_refuses_and_a_change_that_kept_nothing_gives_its_slot_back() {
    let mut fixture = fixture().await;
    fixture.client.set_setting(CREATE_LIMIT, "1").await;
    let (lead, member, worker) = (
        fixture.lead_id.clone(),
        fixture.member_id.clone(),
        fixture.worker_id.clone(),
    );

    let locked = fixture.lead_updates(command_of(&worker)).await;
    let kept = fixture.lead_updates(rename(&member, "Kept")).await;
    let before = fixture.refusals(&lead).await;
    let beyond = fixture.lead_updates(rename(&member, "Beyond")).await;

    assert_eq!(error_text(&locked).0, "refused", "{locked}");
    assert_eq!(kept["ok"], true, "{kept}");
    let reason = fixture
        .assert_refused_once_more(&beyond, &lead, before)
        .await;
    assert!(reason.contains("agents created by one agent"), "{reason}");
    assert_eq!(fixture.agent(&member).await["name"], "Kept");
}

#[tokio::test]
async fn a_lead_cannot_change_the_command_of_a_working_member_and_the_refusal_is_recorded() {
    let mut fixture = fixture().await;
    let (lead, worker) = (fixture.lead_id.clone(), fixture.worker_id.clone());
    let before = fixture.refusals(&lead).await;

    let answer = fixture.lead_updates(command_of(&worker)).await;

    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(answer["error"]["code"], "refused");
    assert_eq!(answer["error"]["fields"][0]["field"], "command");
    assert_eq!(answer["error"]["fields"][0]["rule"], "locked");
    assert_eq!(fixture.refusals(&lead).await, before + 1);
    assert_eq!(fixture.agent(&worker).await["command"], "worker");
    assert_eq!(fixture.notices().await.len(), 0);
}

#[tokio::test]
async fn a_request_that_names_an_actor_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let (lead, member) = (fixture.lead_id.clone(), fixture.member_id.clone());
    let before = fixture.refusals(&lead).await;
    let mut fields = rename(&member, "Smuggled");
    fields["actor"] = json!("person");

    let answer = fixture.lead_updates(fields).await;

    let reason = fixture
        .assert_refused_once_more(&answer, &lead, before)
        .await;
    assert!(reason.contains("actor"), "{reason}");
    assert_eq!(fixture.agent(&member).await["name"], "Member");
}

#[tokio::test]
async fn a_kept_rename_by_a_lead_reaches_every_window() {
    let fixture = fixture().await;
    let mut first = fixture.office.client().await;
    let mut second = fixture.office.client().await;
    let member = fixture.member_id.clone();

    let answer = fixture.lead_updates(rename(&member, "Broadcast")).await;

    assert_eq!(answer["ok"], true, "{answer}");
    for window in [&mut first, &mut second] {
        let event = timeout(
            LIVE_UPDATE_LIMIT,
            window.next_event("agent.definition.changed"),
        )
        .await
        .expect("the window sees the change within 2 seconds");
        assert_eq!(event["agent"]["id"], member);
        assert_eq!(event["agent"]["name"], "Broadcast");
        assert_eq!(event["agent"].get("last_line"), None);
    }
}

/// The reason of a refused change of each protected field, with the field
/// named, recorded once each; the rename is kept.
async fn assert_only_the_name_changes(
    fixture: &mut Fixture,
    holder: &str,
    project: &str,
) -> String {
    let lead = fixture.lead_id.clone();
    let values = [
        json!({"command": NEW_COMMAND}),
        json!({"working_folder": format!("{}/sub", fixture.office.work_path())}),
        json!({"project_id": project}),
    ];
    let mut reasons = Vec::new();
    for (field, value) in SECRET_HOLDER_FIELDS.iter().zip(values) {
        let before = fixture.refusals(&lead).await;
        let mut fields = value;
        fields["agent_id"] = json!(holder);
        let answer = fixture.lead_updates(fields).await;
        assert_eq!(answer["error"]["code"], "invalid", "{answer}");
        assert_eq!(answer["error"]["fields"][0]["field"], *field, "{answer}");
        assert_eq!(answer["error"]["fields"][0]["rule"], "secret_holder");
        assert_eq!(fixture.refusals(&lead).await, before + 1, "{answer}");
        reasons.push(
            answer["error"]["fields"][0]["message"]
                .as_str()
                .expect("reason")
                .to_owned(),
        );
    }
    let named_twice = fixture
        .lead_updates(json!({"agent_id": holder, "command": NEW_COMMAND, "project_id": project}))
        .await;
    assert_eq!(
        named_twice["error"]["fields"]
            .as_array()
            .expect("fields")
            .len(),
        2,
        "{named_twice}"
    );
    let held = fixture.agent(holder).await;
    assert_eq!(held["command"], OLD_COMMAND);
    let renamed = fixture
        .lead_updates(rename(holder, &format!("Renamed {holder}")))
        .await;
    assert_eq!(renamed["ok"], true, "{renamed}");
    reasons.dedup();
    assert_eq!(reasons.len(), 1, "one reason for every field: {reasons:?}");
    reasons.remove(0)
}

async fn assert_the_person_changes_the_same_fields(
    fixture: &mut Fixture,
    holder: &str,
    project: &str,
) {
    fs_create_sub_folder(fixture);
    let command = fixture
        .client
        .ask(
            "agent.update",
            json!({"agent_id": holder, "command": NEW_COMMAND}),
        )
        .await;
    let folder = fixture
        .client
        .ask(
            "agent.update",
            json!({"agent_id": holder, "working_folder": format!("{}/sub", fixture.office.work_path())}),
        )
        .await;
    let chosen = fixture
        .client
        .ask(
            "agent.update",
            json!({"agent_id": holder, "project_id": project}),
        )
        .await;
    assert_eq!(command["ok"], true, "{command}");
    assert_eq!(folder["ok"], true, "{folder}");
    assert_eq!(chosen["ok"], true, "{chosen}");
    let kept = fixture.agent(holder).await;
    assert_eq!(kept["command"], NEW_COMMAND);
    assert_eq!(kept["project_id"], project);
}

fn fs_create_sub_folder(fixture: &Fixture) {
    fs::create_dir_all(format!("{}/sub", fixture.office.work_path())).expect("sub folder");
}

#[tokio::test]
async fn a_lead_may_only_rename_a_member_that_holds_a_grant_or_an_environment_variable() {
    let mut fixture = fixture().await;
    let granted = fixture.member_id.clone();
    let environment = fixture
        .client
        .create_agent(
            &fixture.office,
            "Keyed",
            OLD_COMMAND,
            Some(json!({"env": [{"name": "OFFICE_KEY", "value": "one"}]})),
        )
        .await;
    place_member(&fixture.office, &environment, &fixture.lead_id.clone());
    save(&mut fixture.client, "API_KEY", FIRST_VALUE).await;
    grant(&mut fixture.client, "API_KEY", &granted).await;

    let project = fixture
        .client
        .ask(
            "project.create",
            json!({"name": "Docs", "folder": fixture.office.work_path()}),
        )
        .await["result"]["id"]
        .as_str()
        .expect("project id")
        .to_owned();

    let by_grant = assert_only_the_name_changes(&mut fixture, &granted, &project).await;
    let by_environment = assert_only_the_name_changes(&mut fixture, &environment, &project).await;

    assert_eq!(by_grant, by_environment);
    for word in ["grant", "variable", "environment"] {
        assert!(!by_grant.contains(word), "{by_grant}");
    }
    assert_the_person_changes_the_same_fields(&mut fixture, &granted, &project).await;
    assert_the_person_changes_the_same_fields(&mut fixture, &environment, &project).await;
}

#[tokio::test]
async fn a_grant_added_after_a_kept_change_does_not_undo_it() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    let kept = fixture.lead_updates(command_of(&member)).await;
    save(&mut fixture.client, "API_KEY", FIRST_VALUE).await;

    let granted = grant(&mut fixture.client, "API_KEY", &member).await;

    assert_eq!(kept["ok"], true, "{kept}");
    assert_eq!(granted["ok"], true, "{granted}");
    assert_eq!(fixture.agent(&member).await["command"], NEW_COMMAND);
}

#[tokio::test]
async fn a_secret_value_in_the_name_or_command_of_a_lead_is_replaced_before_anything_keeps_it() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    save(&mut fixture.client, "API_KEY", FIRST_VALUE).await;
    let mut watcher = fixture.office.client().await;

    let answer = fixture
        .lead_updates(
            json!({"agent_id": member, "name": format!("Key {FIRST_VALUE}"),
                             "command": format!("new-cli --token {FIRST_VALUE}")}),
        )
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert!(!answer.to_string().contains(FIRST_VALUE), "{answer}");
    let stored = fixture.agent(&member).await;
    assert_eq!(stored["name"], format!("Key {PLACEHOLDER}"));
    assert_eq!(stored["command"], format!("new-cli --token {PLACEHOLDER}"));
    let event = watcher.next_event("agent.definition.changed").await;
    assert!(!event.to_string().contains(FIRST_VALUE), "{event}");
    let records = fixture.entries(&member, "definition_change").await;
    assert!(!json!(records).to_string().contains(FIRST_VALUE));
    assert!(
        !json!(fixture.notices().await)
            .to_string()
            .contains(FIRST_VALUE)
    );
    let folder = fixture.office.serving.office.config.data_folder.clone();
    let bytes = data_folder_bytes(&folder);
    assert!(!contains(&bytes, FIRST_VALUE));
}

const HOLDER_VOCABULARY: [&str; 4] = ["grant", "secret", "variable", "env"];

/// The refusal texts that the asker sees and the record keeps name no
/// reason of the target.
async fn assert_reason_hides_the_cause(fixture: &mut Fixture, answer: &Value) {
    let message = answer["error"]["message"].as_str().expect("message");
    let recorded = fixture.entries(&fixture.lead_id.clone(), "refused").await;
    let recorded_text = json!(recorded).to_string();
    for word in HOLDER_VOCABULARY {
        assert!(!message.contains(word), "{message}");
        assert!(!recorded_text.contains(word), "{recorded_text}");
    }
}

async fn granted_member(fixture: &mut Fixture, holder: &str) {
    save(&mut fixture.client, "API_KEY", FIRST_VALUE).await;
    grant(&mut fixture.client, "API_KEY", holder).await;
}

#[tokio::test]
async fn the_answer_of_a_kept_rename_of_a_running_secret_holder_shows_none_of_its_record() {
    let mut fixture = fixture().await;
    let worker = fixture.worker_id.clone();
    granted_member(&mut fixture, &worker).await;

    let answer = fixture
        .lead_updates(rename(&worker, "Renamed Worker"))
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    let keys: Vec<&String> = answer["result"]
        .as_object()
        .expect("object")
        .keys()
        .collect();
    assert_eq!(keys, ["agent_id", "changed", "name"], "{answer}");
    assert_eq!(answer["result"]["changed"], json!(["name"]));
    for forbidden in [
        "command",
        "working_folder",
        "task",
        "last_line",
        "hook",
        "worktree",
    ] {
        assert_eq!(answer["result"].get(forbidden), None, "{answer}");
    }
    let text = answer.to_string();
    assert!(!text.contains("echo ready"), "{text}");
    assert!(!text.contains(fixture.office.work_path()), "{text}");
}

#[tokio::test]
async fn a_request_that_names_a_name_and_a_protected_field_of_a_holder_changes_nothing() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    granted_member(&mut fixture, &member).await;

    let answer = fixture
        .lead_updates(json!({"agent_id": member, "name": "Both", "command": NEW_COMMAND}))
        .await;

    assert_eq!(answer["error"]["code"], "invalid", "{answer}");
    let stored = fixture.agent(&member).await;
    assert_eq!(stored["name"], "Member");
    assert_eq!(stored["command"], OLD_COMMAND);
}

#[tokio::test]
async fn clearing_the_project_of_a_holder_is_refused_as_a_protected_field() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    granted_member(&mut fixture, &member).await;

    let answer = fixture
        .lead_updates(json!({"agent_id": member, "project_id": null}))
        .await;

    assert_eq!(answer["error"]["code"], "invalid", "{answer}");
    assert_eq!(answer["error"]["fields"][0]["field"], "project_id");
    assert_eq!(answer["error"]["fields"][0]["rule"], "secret_holder");
}

#[tokio::test]
async fn the_refusal_for_a_holder_hides_the_cause_in_the_answer_and_in_the_record() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    granted_member(&mut fixture, &member).await;

    let answer = fixture.lead_updates(command_of(&member)).await;

    assert_eq!(answer["error"]["code"], "invalid", "{answer}");
    assert_reason_hides_the_cause(&mut fixture, &answer).await;
}

#[tokio::test]
async fn a_change_that_the_rules_refuse_gives_its_slot_back() {
    let mut fixture = fixture().await;
    fixture.client.set_setting(CREATE_LIMIT, "1").await;
    let member = fixture.member_id.clone();

    let empty = fixture
        .lead_updates(json!({"agent_id": member, "command": ""}))
        .await;
    let relative = fixture
        .lead_updates(json!({"agent_id": member, "working_folder": "relative/folder"}))
        .await;
    let kept = fixture.lead_updates(rename(&member, "Still Allowed")).await;

    assert_eq!(empty["error"]["code"], "invalid", "{empty}");
    assert_eq!(relative["error"]["code"], "invalid", "{relative}");
    assert_eq!(kept["ok"], true, "{kept}");
}

#[tokio::test]
async fn an_agent_with_no_role_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let records = fixture.office.records_path().to_owned();
    fixture
        .office
        .clis
        .add("loner", &agent_body(&records, "loner"));
    let loner = fixture
        .client
        .create_agent(&fixture.office, "Loner", "loner", None)
        .await;
    fixture.client.start(&loner).await;
    let caller = caller_of(&records, "loner").await;
    let member = fixture.member_id.clone();
    let before = fixture.refusals(&loner).await;

    let answer = call(&caller, "agent.update", &rename(&member, "Taken")).await;

    let reason = fixture
        .assert_refused_once_more(&answer, &loner, before)
        .await;
    assert!(reason.contains("no role"), "{reason}");
    assert_eq!(fixture.agent(&member).await["name"], "Member");
}

const PERSONA_SWITCH_OFF: &str = "agents may not edit agent definitions";

fn persona_of(target: &str, text: &str) -> Value {
    json!({"agent_id": target, "persona": text})
}

impl Fixture {
    async fn lead_sets_persona(&self, target: &str, text: &str) -> Value {
        call(&self.lead, "agent.persona.set", &persona_of(target, text)).await
    }

    async fn persona_entries(&mut self, id: &str) -> Vec<Value> {
        self.entries(id, "persona_change").await
    }
}

#[tokio::test]
async fn a_lead_sets_the_persona_of_a_member_five_times_each_with_a_record_and_a_notice() {
    let mut fixture = fixture().await;
    let (lead, member) = (fixture.lead_id.clone(), fixture.member_id.clone());

    for number in 1..=5 {
        let text = format!("Persona number {number}");
        let answer = fixture.lead_sets_persona(&member, &text).await;

        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["result"]["changed"], json!(["persona"]));
        assert_eq!(fixture.agent(&member).await["persona"], text);
        let records = fixture.persona_entries(&member).await;
        assert_eq!(records.len(), number, "{records:?}");
        assert!(
            records
                .iter()
                .all(|record| record["actor"] == format!("agent:{lead}")),
            "{records:?}"
        );
        assert_eq!(fixture.notices().await.len(), number);
    }
    let notices = fixture.notices().await;
    assert!(
        notices
            .iter()
            .all(|notice| !notice.to_string().contains("Persona number")),
        "{notices:?}"
    );
}

#[tokio::test]
async fn a_persona_request_that_changes_nothing_writes_no_record_and_gives_its_slot_back() {
    let mut fixture = fixture().await;
    fixture.client.set_setting(CREATE_LIMIT, "1").await;
    let member = fixture.member_id.clone();

    fixture
        .client
        .ask("agent.persona.set", persona_of(&member, "Careful"))
        .await;

    let same = fixture.lead_sets_persona(&member, "Careful").await;
    let changed = fixture.lead_sets_persona(&member, "Careful again").await;

    assert_eq!(same["ok"], true, "{same}");
    assert_eq!(same["result"]["changed"], json!([]), "{same}");
    assert_eq!(changed["ok"], true, "{changed}");
    assert_eq!(fixture.persona_entries(&member).await.len(), 2);
    assert_eq!(fixture.notices().await.len(), 1);
}

#[tokio::test]
async fn a_lead_clears_a_persona_with_null_and_with_blank_text() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    fixture.lead_sets_persona(&member, "Careful").await;

    let cleared = call(
        &fixture.lead,
        "agent.persona.set",
        &json!({"agent_id": member, "persona": null}),
    )
    .await;
    fixture.lead_sets_persona(&member, "Careful again").await;
    let blank = fixture.lead_sets_persona(&member, "  \n ").await;

    assert_eq!(
        cleared["result"]["changed"],
        json!(["persona"]),
        "{cleared}"
    );
    assert_eq!(blank["result"]["changed"], json!(["persona"]), "{blank}");
    assert_eq!(fixture.agent(&member).await["persona"], Value::Null);
}

#[tokio::test]
async fn a_persona_request_of_a_member_a_stranger_the_lead_itself_the_switch_and_a_bad_text_is_refused_and_recorded()
 {
    let mut fixture = fixture().await;
    let (lead, peer) = (fixture.lead_id.clone(), fixture.peer_id.clone());
    let (member, outsider) = (fixture.member_id.clone(), fixture.outsider_id.clone());

    let before = fixture.refusals(&peer).await;
    let by_member = call(
        &fixture.peer,
        "agent.persona.set",
        &persona_of(&member, "Taken"),
    )
    .await;
    fixture
        .assert_refused_once_more(&by_member, &peer, before)
        .await;

    let before = fixture.refusals(&lead).await;
    let outside = fixture.lead_sets_persona(&outsider, "Taken").await;
    fixture
        .assert_refused_once_more(&outside, &lead, before)
        .await;

    let before = fixture.refusals(&lead).await;
    let itself = fixture.lead_sets_persona(&lead, "Taken").await;
    fixture
        .assert_refused_once_more(&itself, &lead, before)
        .await;

    let before = fixture.refusals(&lead).await;
    let bad = fixture.lead_sets_persona(&member, "Bad\u{7}text").await;
    let reason = fixture
        .assert_refused_once_more_as_invalid(&bad, &lead, before)
        .await;
    assert!(reason.contains("control character"), "{reason}");

    fixture.client.set_setting(SWITCH, "off").await;
    let before = fixture.refusals(&lead).await;
    let switched_off = fixture.lead_sets_persona(&member, "Taken").await;
    let reason = fixture
        .assert_refused_once_more(&switched_off, &lead, before)
        .await;
    assert!(reason.contains("switched this off"), "{reason}");

    for id in [&member, &outsider, &lead] {
        assert_eq!(fixture.agent(id).await["persona"], Value::Null);
    }
    assert_eq!(fixture.notices().await.len(), 0);
    assert_eq!(fixture.persona_entries(&member).await.len(), 0);
}

impl Fixture {
    /// Like `assert_refused_once_more`, for a refusal that the persona rules
    /// answer as `invalid`.
    async fn assert_refused_once_more_as_invalid(
        &mut self,
        answer: &Value,
        asker: &str,
        before: usize,
    ) -> String {
        let (code, message) = error_text(answer);
        assert_eq!(code, "invalid", "{answer}");
        assert_eq!(self.refusals(asker).await, before + 1, "{answer}");
        message.to_owned()
    }
}

#[tokio::test]
async fn a_create_with_a_persona_is_kept_while_the_switch_is_on_and_refused_and_recorded_while_it_is_off()
 {
    let mut fixture = fixture().await;
    let lead = fixture.lead_id.clone();
    let folder = fixture.office.work_path().to_owned();
    let create = |name: &str| {
        json!({"name": name, "command": "worker", "working_folder": folder,
               "persona": "Plays the cellist"})
    };

    let kept = call(&fixture.lead, "agent.create", &create("Kept")).await;
    fixture.client.set_setting(SWITCH, "off").await;
    let before = fixture.refusals(&lead).await;
    let refused = call(&fixture.lead, "agent.create", &create("Refused")).await;
    let plain = call(
        &fixture.lead,
        "agent.create",
        &json!({"name": "Plain", "command": "worker", "working_folder": folder}),
    )
    .await;

    assert_eq!(kept["ok"], true, "{kept}");
    let kept_id = kept["result"]["id"].as_str().expect("id").to_owned();
    assert_eq!(
        fixture.agent(&kept_id).await["persona"],
        "Plays the cellist"
    );
    let reason = fixture
        .assert_refused_once_more(&refused, &lead, before)
        .await;
    assert!(reason.contains(PERSONA_SWITCH_OFF), "{reason}");
    assert_eq!(
        plain["ok"], true,
        "a create with no persona is not gated: {plain}"
    );
    let listed = fixture.client.ask("agent.list", json!({})).await;
    assert!(
        listed["result"]
            .as_array()
            .expect("agents")
            .iter()
            .all(|agent| agent["name"] != "Refused")
    );
}

#[tokio::test]
async fn a_secret_value_in_the_persona_of_a_lead_is_replaced_before_anything_keeps_it() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    save(&mut fixture.client, "API_KEY", FIRST_VALUE).await;
    let mut watcher = fixture.office.client().await;

    let answer = fixture
        .lead_sets_persona(&member, &format!("Use {FIRST_VALUE} first"))
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert!(!answer.to_string().contains(FIRST_VALUE), "{answer}");
    assert_eq!(
        fixture.agent(&member).await["persona"],
        format!("Use {PLACEHOLDER} first")
    );
    let event = watcher.next_event("agent.definition.changed").await;
    assert!(!event.to_string().contains(FIRST_VALUE), "{event}");
    let records = fixture.persona_entries(&member).await;
    assert!(!json!(records).to_string().contains(FIRST_VALUE));
    assert!(
        !json!(fixture.notices().await)
            .to_string()
            .contains(FIRST_VALUE)
    );
    let bytes = data_folder_bytes(&fixture.office.serving.office.config.data_folder.clone());
    assert!(!contains(&bytes, FIRST_VALUE));
}

#[tokio::test]
async fn a_hold_the_limit_and_an_archived_target_refuse_a_persona_request_and_record_it() {
    let mut fixture = fixture().await;
    let (lead, member) = (fixture.lead_id.clone(), fixture.member_id.clone());

    for scope in [
        json!({}),
        json!({"agent_id": member}),
        json!({"agent_id": lead}),
    ] {
        fixture.client.ask("hold.set", scope.clone()).await;
        let before = fixture.refusals(&lead).await;
        let held = fixture.lead_sets_persona(&member, "Held").await;
        let reason = fixture.assert_refused_once_more(&held, &lead, before).await;
        assert!(reason.contains("hold"), "{reason}");
        fixture.client.ask("hold.release", scope).await;
    }

    fixture.client.set_setting(CREATE_LIMIT, "1").await;
    let kept = fixture.lead_sets_persona(&member, "Kept").await;
    let before = fixture.refusals(&lead).await;
    let beyond = fixture.lead_sets_persona(&member, "Beyond").await;
    let reason = fixture
        .assert_refused_once_more(&beyond, &lead, before)
        .await;
    assert!(reason.contains("agents created by one agent"), "{reason}");
    assert_eq!(kept["ok"], true, "{kept}");
    assert_eq!(fixture.agent(&member).await["persona"], "Kept");

    fixture.client.set_setting(CREATE_LIMIT, "100").await;
    let outsider_member = fixture.member_id.clone();
    mark_archived(&fixture.office, &outsider_member);
    let before = fixture.refusals(&lead).await;
    let archived = fixture.lead_sets_persona(&outsider_member, "Late").await;
    fixture
        .assert_refused_once_more(&archived, &lead, before)
        .await;
    assert_eq!(fixture.persona_entries(&member).await.len(), 1);
}

#[tokio::test]
async fn a_persona_request_with_a_misspelled_field_is_refused_and_changes_nothing() {
    let mut fixture = fixture().await;
    let member = fixture.member_id.clone();
    fixture.lead_sets_persona(&member, "Careful").await;

    let answer = call(
        &fixture.lead,
        "agent.persona.set",
        &json!({"agent_id": member, "Persona": "Cleared by mistake"}),
    )
    .await;

    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(fixture.agent(&member).await["persona"], "Careful");
}
