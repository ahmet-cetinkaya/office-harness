// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The own command or folder change of a CEO agent (0074/FR-004, SC-005)
//! through a real server, real agent sessions, and the real helper: the
//! change shows its values redacted and waits for the person; a stopped agent
//! takes it at once, a running agent takes it before its next start, and a
//! change that no longer passes at that start is dropped with its reason.

mod support;

use hierarchy_domain::Role;
use rusqlite::Connection;
use serde_json::{Value, json};
use support::archive_office::{credential_body, ok, running_placed};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, actions_of, call, grant, kind_entries, save};

const NEW_COMMAND: &str = "ceo2";
const SECRET_NAME: &str = "DEPLOY_KEY";
const SECRET_VALUE: &str = "s3cr3t-value-0074";
const STRUCTURE_SWITCH: &str = "agents_change_structure";

/// A running CEO `ceo` whose own session asks, and the other CLI it may be
/// restarted with.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    office.clis.add(
        NEW_COMMAND,
        &credential_body(office.records_path(), NEW_COMMAND, ""),
    );
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
    }
}

impl Fixture {
    async fn ask_own_change(&self, fields: Value) -> Value {
        let mut fields = fields;
        fields["agent_id"] = json!(self.ceo_id);
        call(&self.ceo, "agent.update", &fields).await
    }

    async fn opened(&self, fields: Value) -> String {
        let answer = self.ask_own_change(fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["result"]["state"], "open", "{answer}");
        answer["result"]["item_id"]
            .as_str()
            .expect("item id")
            .to_owned()
    }

    async fn confirm(&mut self, item_id: &str) -> Value {
        self.client
            .ask(
                "needs_you.confirm",
                json!({"item_id": item_id, "accept": true}),
            )
            .await
    }

    async fn stop_ceo(&mut self) {
        let stopped = self
            .client
            .ask("agent.stop", json!({"agent_id": self.ceo_id}))
            .await;
        assert_eq!(stopped["ok"], true, "{stopped}");
        self.client.wait_for_status(&self.ceo_id, "stopped").await;
    }

    async fn entry(&mut self) -> Value {
        let listed = self.client.ask("agent.list", json!({})).await;
        listed["result"]
            .as_array()
            .expect("agents")
            .iter()
            .find(|agent| agent["id"] == self.ceo_id)
            .expect("the CEO is listed")
            .clone()
    }

    async fn command(&mut self) -> String {
        self.entry().await["command"]
            .as_str()
            .expect("command")
            .to_owned()
    }

    async fn dropped_notes(&mut self) -> usize {
        let entries = actions_of(&mut self.client, &self.ceo_id).await;
        kind_entries(&entries, "pending_change_dropped").len()
    }

    fn folder(&self, name: &str) -> String {
        let folder = format!("{}/{name}", self.office.work_path());
        std::fs::create_dir_all(&folder).expect("folder");
        folder
    }
}

async fn open_items(client: &mut Client) -> Vec<Value> {
    let listed = client.ask("needs_you.list", json!({})).await;
    listed["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter(|item| item["kind"] == "confirmation")
        .cloned()
        .collect()
}

/// The item shows the current and the new value with no secret value, and
/// nothing changes before the accept.
#[tokio::test]
async fn the_item_shows_both_values_redacted_and_nothing_changes_before_the_accept() {
    let mut fixture = fixture().await;
    let saved = save(&mut fixture.client, SECRET_NAME, SECRET_VALUE).await;
    assert_eq!(saved["ok"], true, "{saved}");

    let command = format!("{NEW_COMMAND} --key {SECRET_VALUE}");
    fixture.opened(json!({"command": command})).await;

    let items = open_items(&mut fixture.client).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["action"], "own_change");
    assert_eq!(items[0]["current_command"], "ceo");
    assert!(
        items[0]["new_command"]
            .as_str()
            .expect("new command")
            .starts_with(NEW_COMMAND)
    );
    assert!(!items[0].to_string().contains(SECRET_VALUE), "{}", items[0]);
    assert!(items[0].get("raw_new_command").is_none(), "{}", items[0]);
    let notices = ok(&mut fixture.client, "notification.list", json!({})).await;
    assert!(!notices.to_string().contains(SECRET_VALUE));
    assert_eq!(fixture.command().await, "ceo");
}

/// A running asker keeps the accepted values pending; the next start applies
/// the command and the folder together, before the session starts.
#[tokio::test]
async fn a_running_asker_applies_both_fields_at_its_next_start() {
    let mut fixture = fixture().await;
    let folder = fixture.folder("moved");
    let item_id = fixture
        .opened(json!({"command": NEW_COMMAND, "working_folder": folder}))
        .await;

    let accepted = fixture.confirm(&item_id).await;
    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    assert_eq!(fixture.command().await, "ceo");

    fixture.stop_ceo().await;
    assert_eq!(fixture.command().await, "ceo");
    fixture.client.start(&fixture.ceo_id).await;
    let entry = fixture.entry().await;
    assert_eq!(entry["command"], NEW_COMMAND);
    assert_eq!(entry["working_folder"], json!(folder));
    support::secret_agents::caller_of(fixture.office.records_path(), NEW_COMMAND).await;
}

/// A new task of the running asker keeps the change waiting: the status
/// still keeps the definition, so nothing is dropped and the next start from
/// a stopped status applies it.
#[tokio::test]
async fn a_new_task_of_the_running_asker_keeps_the_change_waiting() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    let accepted = fixture.confirm(&item_id).await;
    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");

    let new_task = fixture
        .client
        .ask("agent.new_task", json!({"agent_id": fixture.ceo_id}))
        .await;
    assert_eq!(new_task["ok"], true, "{new_task}");
    assert_eq!(fixture.command().await, "ceo");
    assert_eq!(fixture.dropped_notes().await, 0);

    fixture.stop_ceo().await;
    fixture.client.start(&fixture.ceo_id).await;
    assert_eq!(fixture.command().await, NEW_COMMAND);
}

/// An asker that stopped before the accept takes the values at once.
#[tokio::test]
async fn a_stopped_asker_takes_the_values_at_once() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    fixture.stop_ceo().await;

    let accepted = fixture.confirm(&item_id).await;
    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    assert_eq!(fixture.command().await, NEW_COMMAND);
}

/// An asker that starts during the accept takes the values at once or at its
/// next start, and the accept is never refused for the start (FR-004).
#[tokio::test]
async fn an_asker_that_starts_during_the_accept_keeps_the_change() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    fixture.stop_ceo().await;
    let mut other_window = fixture.office.client().await;
    let ceo_id = fixture.ceo_id.clone();

    let (accepted, started) = tokio::join!(
        fixture.confirm(&item_id),
        other_window.ask("agent.start", json!({"agent_id": ceo_id})),
    );

    assert_eq!(started["ok"], true, "{started}");
    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    fixture.stop_ceo().await;
    fixture.client.start(&ceo_id).await;
    assert_eq!(fixture.command().await, NEW_COMMAND);
}

/// A secret holder's own change is refused with no item, and a CEO that
/// became a holder while its change waited loses the change at the start.
#[tokio::test]
async fn a_secret_holder_changes_neither_its_command_nor_its_folder() {
    let mut fixture = fixture().await;
    save(&mut fixture.client, SECRET_NAME, SECRET_VALUE).await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    assert_eq!(
        fixture.confirm(&item_id).await["result"]["state"],
        "accepted"
    );

    let granted = grant(&mut fixture.client, SECRET_NAME, &fixture.ceo_id).await;
    assert_eq!(granted["ok"], true, "{granted}");
    let refused = fixture.ask_own_change(json!({"command": "ceo3"})).await;
    assert_eq!(error_text(&refused).0, "invalid", "{refused}");
    assert_eq!(open_items(&mut fixture.client).await.len(), 0);

    fixture.stop_ceo().await;
    fixture.client.start(&fixture.ceo_id).await;
    assert_eq!(fixture.command().await, "ceo");
    assert_eq!(fixture.dropped_notes().await, 1);
}

/// The structure switch off before the apply drops the change with a record
/// note, and the agent starts with the command it had.
#[tokio::test]
async fn the_switch_off_before_the_apply_drops_the_change() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    assert_eq!(
        fixture.confirm(&item_id).await["result"]["state"],
        "accepted"
    );

    fixture.client.set_setting(STRUCTURE_SWITCH, "off").await;
    fixture.stop_ceo().await;
    fixture.client.start(&fixture.ceo_id).await;
    assert_eq!(fixture.command().await, "ceo");
    assert_eq!(fixture.dropped_notes().await, 1);
}

/// A person's save of the command drops the waiting change with a note.
#[tokio::test]
async fn a_person_save_drops_the_pending_change() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    assert_eq!(
        fixture.confirm(&item_id).await["result"]["state"],
        "accepted"
    );
    fixture.stop_ceo().await;

    let saved = fixture
        .client
        .ask(
            "agent.update",
            json!({"agent_id": fixture.ceo_id, "command": "ceo2 --quiet"}),
        )
        .await;
    assert_eq!(saved["ok"], true, "{saved}");
    assert_eq!(fixture.dropped_notes().await, 1);

    fixture.client.start(&fixture.ceo_id).await;
    assert_eq!(fixture.command().await, "ceo2 --quiet");
}

/// The person cancels a waiting change; the agent cannot.
#[tokio::test]
async fn cancel_clears_the_pending_change_and_an_agent_cannot_cancel() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    assert_eq!(
        fixture.confirm(&item_id).await["result"]["state"],
        "accepted"
    );

    let by_agent = call(
        &fixture.ceo,
        "agent.cancel_pending_change",
        &json!({"agent_id": fixture.ceo_id}),
    )
    .await;
    assert_eq!(by_agent["ok"], false, "{by_agent}");
    let cancelled = fixture
        .client
        .ask(
            "agent.cancel_pending_change",
            json!({"agent_id": fixture.ceo_id}),
        )
        .await;
    assert_eq!(cancelled["result"]["cancelled"], true, "{cancelled}");

    fixture.stop_ceo().await;
    fixture.client.start(&fixture.ceo_id).await;
    assert_eq!(fixture.command().await, "ceo");
    assert_eq!(fixture.dropped_notes().await, 1);
}

/// A person's change of the command between the request and the accept makes
/// the item stale, and the accept changes nothing.
#[tokio::test]
async fn a_person_change_between_request_and_accept_makes_the_item_stale() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    fixture.stop_ceo().await;
    let saved = fixture
        .client
        .ask(
            "agent.update",
            json!({"agent_id": fixture.ceo_id, "command": "ceo --other"}),
        )
        .await;
    assert_eq!(saved["ok"], true, "{saved}");

    let late = fixture.confirm(&item_id).await;
    assert_eq!(late["result"]["state"], "stale", "{late}");
    assert_eq!(fixture.command().await, "ceo --other");
}

/// An archive of the asker drops the waiting change with a note.
#[tokio::test]
async fn an_archive_drops_the_pending_change() {
    let mut fixture = fixture().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    assert_eq!(
        fixture.confirm(&item_id).await["result"]["state"],
        "accepted"
    );

    let archived = fixture.client.archive(&fixture.ceo_id).await;
    assert_eq!(archived["ok"], true, "{archived}");
    assert_eq!(fixture.dropped_notes().await, 1);
}

/// The person reads the waiting change; the agent cannot, and a cancel
/// leaves both values null.
#[tokio::test]
async fn the_person_reads_the_pending_change_until_it_is_cancelled() {
    let mut fixture = fixture().await;
    let folder = fixture.folder("waiting");
    let item_id = fixture
        .opened(json!({"command": NEW_COMMAND, "working_folder": folder}))
        .await;
    assert_eq!(
        fixture.confirm(&item_id).await["result"]["state"],
        "accepted"
    );

    let by_agent = call(
        &fixture.ceo,
        "agent.pending_change",
        &json!({"agent_id": fixture.ceo_id}),
    )
    .await;
    assert_eq!(by_agent["ok"], false, "{by_agent}");

    let waiting = fixture
        .client
        .ask("agent.pending_change", json!({"agent_id": fixture.ceo_id}))
        .await;
    assert_eq!(
        waiting["result"]["pending_command"], NEW_COMMAND,
        "{waiting}"
    );
    assert_eq!(
        waiting["result"]["pending_folder"],
        json!(folder),
        "{waiting}"
    );

    let cancelled = fixture
        .client
        .ask(
            "agent.cancel_pending_change",
            json!({"agent_id": fixture.ceo_id}),
        )
        .await;
    assert_eq!(cancelled["result"]["cancelled"], true, "{cancelled}");
    let cleared = fixture
        .client
        .ask("agent.pending_change", json!({"agent_id": fixture.ceo_id}))
        .await;
    assert_eq!(
        cleared["result"]["pending_command"],
        Value::Null,
        "{cleared}"
    );
    assert_eq!(
        cleared["result"]["pending_folder"],
        Value::Null,
        "{cleared}"
    );
}

/// SC-004: a newer own change that follows an accepted one changes nothing
/// until it is accepted itself.
#[tokio::test]
async fn a_second_own_change_waits_for_its_own_accept() {
    let mut fixture = fixture().await;
    let first = fixture.opened(json!({"command": NEW_COMMAND})).await;
    fixture.confirm(&first).await;
    let second = fixture.opened(json!({"command": "ceo3"})).await;

    let waiting = fixture
        .client
        .ask("agent.pending_change", json!({"agent_id": fixture.ceo_id}))
        .await;
    assert_eq!(
        waiting["result"]["pending_command"], NEW_COMMAND,
        "{waiting}"
    );

    fixture.confirm(&second).await;
    let waiting = fixture
        .client
        .ask("agent.pending_change", json!({"agent_id": fixture.ceo_id}))
        .await;
    assert_eq!(waiting["result"]["pending_command"], "ceo3", "{waiting}");
}

/// FR-004: an accepted change that cannot be kept is refused and leaves the
/// change that already waits as it was.
#[tokio::test]
async fn an_accept_that_cannot_be_kept_leaves_the_waiting_change() {
    let mut fixture = fixture().await;
    let first = fixture.opened(json!({"command": NEW_COMMAND})).await;
    fixture.confirm(&first).await;
    let folder = fixture.folder("elsewhere");
    let second = fixture
        .opened(json!({"command": "ceo3", "working_folder": folder}))
        .await;
    fail_pending_folders(&fixture.office);

    let answer = fixture.confirm(&second).await;

    assert!(
        answer.to_string().contains("injected folder failure"),
        "{answer}"
    );
    let waiting = fixture
        .client
        .ask("agent.pending_change", json!({"agent_id": fixture.ceo_id}))
        .await;
    assert_eq!(
        waiting["result"]["pending_command"], NEW_COMMAND,
        "{waiting}"
    );
    assert_eq!(fixture.dropped_notes().await, 0);
}

/// Makes every write of a waiting folder fail, as a disk fault would.
fn fail_pending_folders(office: &Office) {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("the database");
    connection
        .execute_batch(
            "CREATE TRIGGER inject_folder_failure BEFORE UPDATE OF pending_folder \
             ON agent_agents WHEN NEW.pending_folder IS NOT NULL \
             BEGIN SELECT RAISE(ABORT, 'injected folder failure'); END;",
        )
        .expect("the trigger");
}

/// B2: an accepted own change tells every client with
/// `agent.definition.changed`, as a change of the definition does.
#[tokio::test]
async fn an_accepted_own_change_tells_the_clients() {
    let mut fixture = fixture().await;
    let mut watcher = fixture.office.client().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    fixture.stop_ceo().await;

    let accepted = fixture.confirm(&item_id).await;

    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    let event = watcher.next_event("agent.definition.changed").await;
    assert_eq!(event["agent"]["id"], fixture.ceo_id, "{event}");
    assert_eq!(event["agent"]["command"], NEW_COMMAND, "{event}");
}

/// B2: a waiting own change that applies at the next start tells the clients
/// as well.
#[tokio::test]
async fn an_applied_waiting_own_change_tells_the_clients() {
    let mut fixture = fixture().await;
    let mut watcher = fixture.office.client().await;
    let item_id = fixture.opened(json!({"command": NEW_COMMAND})).await;
    fixture.confirm(&item_id).await;
    fixture.stop_ceo().await;

    fixture.client.start(&fixture.ceo_id).await;

    let event = watcher.next_event("agent.definition.changed").await;
    assert_eq!(event["agent"]["command"], NEW_COMMAND, "{event}");
}

/// Q2, FR-004: a folder item and a command item wait side by side, and a
/// newer command item replaces only the older command item.
#[tokio::test]
async fn an_item_replaces_only_an_item_of_the_same_field() {
    let mut fixture = fixture().await;
    let folder = fixture.folder("beside");
    let command_item = fixture.opened(json!({"command": NEW_COMMAND})).await;
    let folder_item = fixture.opened(json!({"working_folder": folder})).await;
    assert_eq!(open_items(&mut fixture.client).await.len(), 2);

    let newer = fixture.opened(json!({"command": "ceo3"})).await;

    let open: Vec<String> = open_items(&mut fixture.client)
        .await
        .iter()
        .map(|item| item["item_id"].as_str().expect("id").to_owned())
        .collect();
    assert_eq!(open.len(), 2, "{open:?}");
    assert!(
        open.contains(&folder_item) && open.contains(&newer),
        "{open:?}"
    );
    assert!(!open.contains(&command_item), "{open:?}");
}
