// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What the memory tests share (0100): a project with a team, a second team,
//! two running agents, and entries that are there before the test.

use std::path::Path;

use rusqlite::{Connection, params};
use serde_json::{Value, json};

use super::archive_office::{busy_until, credential_body, ok};
use super::office_client::{Client, Office};
use super::secret_agents::{Caller, actions_of, call, caller_of, kind_entries};

pub struct Agent {
    pub id: String,
    pub caller: Caller,
}

/// The project `Site` with the team `Web` (the lead `lea`, the member `max`,
/// and the temp `tim`), and the team `Ops` of no project under `oli`.
pub struct Fixture {
    pub office: Office,
    pub client: Client,
    pub project: String,
    pub web: String,
    pub ops: String,
    pub lea: Agent,
    pub max: Agent,
}

impl Fixture {
    pub async fn open() -> Self {
        Self::in_office(Office::open().await).await
    }

    pub async fn in_office(office: Office) -> Self {
        let mut client = office.client().await;
        let folder = office.work_path().to_owned();
        let project = id_of(
            &ok(
                &mut client,
                "project.create",
                json!({"name": "Site", "folder": folder}),
            )
            .await,
        );
        let web = team(&office, &mut client, "Web", "lea", json!(project)).await;
        let ops = team(&office, &mut client, "Ops", "oli", Value::Null).await;
        let lea = started(&office, &mut client, &web.1, "lea").await;
        let place = json!({"role": {"kind": "member", "team_id": web.0}});
        let max = new_agent(&office, &mut client, "max", place).await;
        Self {
            office,
            client,
            project,
            web: web.0,
            ops: ops.0,
            lea,
            max,
        }
    }

    pub fn database(&self) -> Connection {
        Connection::open(self.office.serving.office.config.database_path()).expect("database")
    }

    pub fn count(&self, table: &str) -> i64 {
        self.database()
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .expect("count")
    }

    /// Everything that a refused write could have changed.
    pub fn kept(&self) -> [i64; 3] {
        ["memory_entries", "memory_versions", "memory_proposals"].map(|table| self.count(table))
    }

    pub async fn refusals_of(&mut self, agent_id: &str) -> Vec<String> {
        let actions = actions_of(&mut self.client, agent_id).await;
        kind_entries(&actions, "refused")
            .iter()
            .map(|entry| entry["result"].as_str().expect("reason").to_owned())
            .collect()
    }
}

/// Seeds active entries of the person, as 0101 keeps them.
pub fn seed(
    database: &Connection,
    scope: (&str, &str),
    titles: &[String],
    text: &str,
) -> Vec<String> {
    let transaction = database.unchecked_transaction().expect("transaction");
    let ids = titles
        .iter()
        .map(|title| {
            let id = kernel::AgentId::generate().to_string();
            transaction
                .execute(
                    "INSERT INTO memory_entries (id, scope_kind, scope_id, state, version, title, \
                     title_key, text, kind, author_kind, author_name, has_person_word, changed_at, \
                     state_changed_at, added_change_number, change_number) \
                     VALUES (?1, ?2, ?3, 'active', 1, ?4, lower(?4), ?5, 'fact', 'person', 'You', \
                     1, 1, 1, 0, 0)",
                    params![id, scope.0, scope.1, title, text],
                )
                .expect("entry");
            transaction
                .execute(
                    "INSERT INTO memory_versions SELECT id, version, title, text, kind, source, \
                     author_kind, author_id, author_name, has_person_word, changed_at, 0 \
                     FROM memory_entries WHERE id = ?1",
                    [&id],
                )
                .expect("version");
            id
        })
        .collect();
    transaction.commit().expect("commit");
    ids
}

/// Pins an entry as the person does in 0101.
pub fn pin(database: &Connection, entry_id: &str, at: i64) {
    let pinned = database
        .execute(
            "UPDATE memory_entries SET pinned_at = ?2 WHERE id = ?1",
            params![entry_id, at],
        )
        .expect("pin");
    assert_eq!(pinned, 1);
}

pub fn id_of(result: &Value) -> String {
    result["id"].as_str().expect("id").to_owned()
}

/// A team and the id of its lead, whose program hands over its credential.
pub async fn team(
    office: &Office,
    client: &mut Client,
    name: &str,
    lead: &str,
    project: Value,
) -> (String, String) {
    office
        .clis
        .add(lead, &credential_body(office.records_path(), lead, ""));
    let made = ok(
        client,
        "team.create",
        json!({"name": name, "project_id": project,
               "lead": {"name": lead, "command": lead, "working_folder": office.work_path()}}),
    )
    .await;
    let lead_id = made["lead_agent_id"].as_str().expect("lead").to_owned();
    (id_of(&made), lead_id)
}

pub async fn started(office: &Office, client: &mut Client, id: &str, name: &str) -> Agent {
    client.start(id).await;
    Agent {
        id: id.to_owned(),
        caller: caller_of(office.records_path(), name).await,
    }
}

pub async fn new_agent(office: &Office, client: &mut Client, name: &str, place: Value) -> Agent {
    office
        .clis
        .add(name, &credential_body(office.records_path(), name, ""));
    let mut fields = json!({"name": name, "command": name, "working_folder": office.work_path()});
    fields
        .as_object_mut()
        .expect("fields")
        .extend(place.as_object().expect("place").clone());
    let id = id_of(&ok(client, "agent.create", fields).await);
    started(office, client, &id, name).await
}

/// A temp that the agent makes itself, so it stands below that agent.
pub async fn temp_of(office: &Office, parent: &Agent, name: &str) -> Agent {
    office
        .clis
        .add(name, &credential_body(office.records_path(), name, ""));
    let fields = json!({"name": name, "command": name, "working_folder": office.work_path(),
                        "temp": true, "objective": "job"});
    let made = call(&parent.caller, "agent.create", &fields).await;
    assert_eq!(made["ok"], true, "{made}");
    // The office starts a temp itself.
    let caller = caller_of(office.records_path(), name).await;
    Agent {
        id: id_of(&made["result"]),
        caller,
    }
}

pub fn entry_fields(title: &str, scope: &Value) -> Value {
    json!({"title": title, "text": "text of it", "kind": "fact", "scope": scope})
}

pub async fn added(agent: &Agent, title: &str) -> String {
    let answer = call(
        &agent.caller,
        "memory.add",
        &entry_fields(title, &json!("team")),
    )
    .await;
    assert_eq!(answer["result"]["status"], "active", "{answer}");
    id_of(&answer["result"])
}

pub fn replace_fields(id: &str, version: u32, text: &str) -> Value {
    json!({"entry_id": id, "version": version, "title": "Port", "text": text, "kind": "fact"})
}

pub fn delete_team(team: &str, entries: u64) -> Value {
    json!({"team_id": team, "confirm": true, "expected_memory_entries": entries})
}

/// Deletes a team as the window does: a first answer can name the agents.
pub async fn deleted_team(client: &mut Client, team: &str, entries: u64) -> Value {
    let mut fields = delete_team(team, entries);
    let first = client.ask("team.delete", fields.clone()).await;
    let Some(agents) = first["error"]["fields"].get("agent_ids") else {
        return first;
    };
    fields["expected_agent_ids"] = agents.clone();
    client.ask("team.delete", fields).await
}

/// Archives the agent and what is below it, as the window does after its
/// question.
pub async fn archive_agent(client: &mut Client, agent: &str) {
    let first = json!({"agent_id": agent, "expected_agent_ids": [], "expected_temp_ids": [],
                       "expected_team_ids": []});
    let counted = client.ask("agent.archive", first).await;
    let counts = &counted["error"]["fields"];
    let archive = json!({"agent_id": agent, "expected_agent_ids": counts["agent_ids"],
                         "expected_temp_ids": counts["temp_ids"],
                         "expected_team_ids": counts["team_ids"]});
    ok(client, "agent.archive", archive).await;
}

/// A program that works all the time, so that nothing is typed to it.
pub fn busy(records: &Path) -> String {
    busy_until(records, "never")
}

/// A program that shows its input line and takes what is typed to it.
pub fn ready(_records: &Path) -> String {
    "echo ready; stty raw echo; cat > /dev/null".to_owned()
}

/// A member of the team with a program that goes on like `rest`.
pub async fn member(fixture: &mut Fixture, name: &str, rest: fn(&Path) -> String) -> Agent {
    let office = &fixture.office;
    let records = office.records_path();
    let body = credential_body(records, name, &rest(records));
    office.clis.add(name, &body);
    let fields = json!({"name": name, "command": name, "working_folder": office.work_path(),
                        "role": {"kind": "member", "team_id": fixture.web}});
    let id = id_of(&ok(&mut fixture.client, "agent.create", fields).await);
    fixture.client.start(&id).await;
    let caller = caller_of(fixture.office.records_path(), name).await;
    Agent { id, caller }
}

pub async fn open_review(client: &mut Client, scope: &Value) -> Value {
    ok(client, "memory.list", json!({"scope": scope})).await["review"].clone()
}

pub async fn waiting(client: &mut Client, agent: &str) -> Vec<Value> {
    let list = ok(client, "directive.waiting.list", json!({"agent_id": agent})).await;
    list["entries"].as_array().expect("entries").clone()
}
