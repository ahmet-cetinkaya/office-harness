// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The scenarios of the office backup and restore (0061): an office exported
//! to one text and imported into an empty office, through a real server and
//! the requests of the desktop core. Seeding goes through requests; the few
//! rows that no request makes (an office hold, a task session, a team without
//! a lead, a schedule made by an agent) are inserted into the scratch
//! database while the server is stopped. Every office lives in a temporary
//! folder of its own, never in the data folder of the owner.

mod support;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use office_harnessd::bridges::backup_rules::coverage::{Coverage, TABLES, TableCoverage};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use support::archive_office::{AGENTS_PER_TEAM, ids_of, office_with_team, restore};
use support::backup_transfer::{
    actions, confirm, export_text, import_text, not_holding, ok, preview, preview_answer, reason_of,
};
use support::office_client::{Client, Office, error_text, recording_body, records_of, wait_for};
use support::running_office::serve_again;
use wire::{CHUNK_BYTES, MAX_FILE_BYTES};

/// The server binary, which the fake CLI of a lead runs as the agent-call
/// helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");

const GOLDEN_FIXTURE: &str =
    include_str!("../../../modules/backup/domain/tests/fixtures/office-v1.json");

const SECRETS: [(&str, &str); 3] = [
    ("MARKER_SECRET_ONE", "marker-secret-value-one"),
    ("MARKER_SECRET_TWO", "marker-secret-value-two"),
    ("MARKER_SECRET_THREE", "marker-secret-value-three"),
];
const ENV_VALUES: [&str; 5] = [
    "marker-env-value-1",
    "marker-env-value-2",
    "marker-env-value-3",
    "marker-env-value-4",
    "marker-env-value-5",
];
const PLACEHOLDER_PROMPT: &str = "[secret MARKER_SECRET_ONE]";
const PLACEHOLDER_SCHEDULE: &str = "[secret MARKER_SECRET_TWO]";
const PLACEHOLDER_NOTE: &str = "[secret MARKER_SECRET_THREE]";
const NAMELESS_PLACEHOLDER: &str = "[secret]";

const CHANGED_SETTINGS: [(&str, &str); 4] = [
    ("quiet_period_ms", "2500"),
    ("output_line_limit", "300"),
    ("agents_edit_definitions", "off"),
    ("limit_directives_per_agent", "40"),
];
const PERMISSION_SWITCHES: [&str; 2] = ["agents_manage_schedules", "agents_edit_definitions"];
const PROJECT_NAMES: [&str; 3] = ["Alpha", "Beta", "Gamma"];
const CARD_COUNT: usize = 30;
const CARD_COLUMNS: [&str; 4] = ["todo", "doing", "blocked", "done"];
const SESSION_COUNT: usize = 6;
const OFFICE_HOLD_REASON: &str = "The plan limit was reached";

const PERFORMANCE_AGENTS: usize = 30;
const PERFORMANCE_CARDS: usize = 200;
const EXPORT_SECONDS: u64 = 5;
const IMPORT_SECONDS: u64 = 10;
const TWO_MIB: usize = 2 * 1024 * 1024;
const AGENTS_OVER_THE_LIMIT: usize = 17;
const REPEATED_IMPORTS: usize = 10;

/// The tables that hold carried office data. A refused import and a cancel
/// must leave each of them as it was; the action record is not among them,
/// because a refusal is recorded (FR-008).
const OFFICE_TABLES: [&str; 14] = [
    "agent_agents",
    "agent_projects",
    "agent_settings",
    "agent_office_additions",
    "agent_tasks",
    "agent_task_sessions",
    "board_cards",
    "hierarchy_teams",
    "hierarchy_team_members",
    "hierarchy_holds",
    "schedule_schedules",
    "template_templates",
    "secret_secrets",
    "secret_grants",
];

type Snapshot = BTreeMap<&'static str, Vec<String>>;

// ---------------------------------------------------------------------------
// Offices, restarts, and the scratch database
// ---------------------------------------------------------------------------

/// A small count as the whole number that the database holds.
fn offset(count: usize) -> i64 {
    i64::try_from(count).expect("a small count")
}

fn database(office: &Office) -> Connection {
    Connection::open(office.serving.office.config.database_path()).expect("database")
}

/// Stops the server, lets `edit` change the scratch database, and starts the
/// server again on it, as a restart of the server process does.
async fn edit_stored(office: Office, edit: impl FnOnce(&Connection)) -> Office {
    Box::pin(stop_edit_and_serve(office, edit)).await
}

async fn stop_edit_and_serve(office: Office, edit: impl FnOnce(&Connection)) -> Office {
    let Office {
        serving,
        clis,
        work_folder,
        records,
    } = office;
    let stopped = serving.stop().await;
    {
        let connection = Connection::open(stopped.config.database_path()).expect("database");
        edit(&connection);
    }
    let serving = Box::pin(serve_again(stopped, clis.login_setup())).await;
    Office {
        serving,
        clis,
        work_folder,
        records,
    }
}

async fn restart(office: Office) -> Office {
    edit_stored(office, |_| {}).await
}

fn snapshot(office: &Office) -> Snapshot {
    let connection = database(office);
    OFFICE_TABLES
        .iter()
        .map(|table| {
            let mut statement = connection
                .prepare(&format!("SELECT * FROM {table}"))
                .expect("prepare");
            let columns = statement.column_count();
            let mut rows: Vec<String> = statement
                .query_map([], |row| {
                    let values = (0..columns)
                        .map(|column| row.get::<_, rusqlite::types::Value>(column))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(format!("{values:?}"))
                })
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("rows");
            rows.sort();
            (*table, rows)
        })
        .collect()
}

/// The values of one column, sorted, as text.
fn column_values(office: &Office, table: &str, column: &str) -> Vec<rusqlite::types::Value> {
    let connection = database(office);
    let mut statement = connection
        .prepare(&format!("SELECT {column} FROM {table}"))
        .expect("prepare");
    let mut values: Vec<rusqlite::types::Value> = statement
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("values");
    values.sort_by_key(|value| format!("{value:?}"));
    values
}

fn is_default(value: &rusqlite::types::Value) -> bool {
    use rusqlite::types::Value as Stored;
    match value {
        Stored::Null => true,
        Stored::Integer(number) => *number == 0,
        Stored::Real(number) => *number == 0.0,
        Stored::Text(text) => text.is_empty(),
        Stored::Blob(bytes) => bytes.is_empty(),
    }
}

/// Carried in the file as plain text and not written back: an import makes no
/// worktree (A8). The mapping tests cover its export.
const IN_THE_FILE_ONLY: [(&str, &str); 1] = [("agent_agents", "worktree_branch")];

/// Carried, and changed on the way by a rule of the spec, so only the number
/// of set values must match: an agent id (a hold scope), environment values
/// written empty (FR-002, A5), and secret placeholders without their names
/// (A12).
const CHANGED_ON_THE_WAY: [(&str, &str); 4] = [
    ("hierarchy_holds", "scope"),
    ("agent_office_additions", "additions"),
    ("schedule_schedules", "text"),
    ("board_cards", "note"),
];

/// Values for the carried columns that the seeded office leaves empty: a once
/// schedule, an agent-made schedule, a new-temp schedule with its own
/// worktree, and a member archived alone (0044).
fn fill_every_carried_column(connection: &Connection) {
    let agent_id = |name: &str| -> String {
        connection
            .query_row(
                "SELECT id FROM agent_agents WHERE name = ?1",
                [name],
                |row| row.get(0),
            )
            .expect("agent")
    };
    connection
        .execute(
            "UPDATE schedule_schedules SET repeat_kind = 'once', repeat_date = '2030-01-02' \
             WHERE name = 'Beta daily'",
            [],
        )
        .expect("once schedule");
    connection
        .execute(
            "UPDATE schedule_schedules SET maker_kind = 'agent', maker_agent_id = ?1, \
             maker_name = 'Chief' WHERE name = 'Lead sweep'",
            [agent_id("Chief")],
        )
        .expect("agent maker");
    connection
        .execute(
            "UPDATE schedule_schedules SET temp_own_worktree = 1 WHERE name = 'Fresh helper'",
            [],
        )
        .expect("own worktree of a new temp");
    connection
        .execute(
            "UPDATE agent_agents SET archived_at = 1700000300000, archived_by = 'user', \
             archive_set_id = ?1, status = 'stopped' WHERE name = 'Beta-member-5'",
            [kernel::ArchiveSetId::generate().as_uuid_text()],
        )
        .expect("archived member");
}

/// Plan D13: every column that the manifest marks carried holds a value
/// other than its default in the seeded office, and the imported office
/// holds the same values. A link column (`..._id`) gets a new identity, so
/// only the number of its set values must match. A carried column that a
/// store never writes fails here instead of being dropped silently.
fn carried_column_gaps(source: &Office, target: &Office) -> Vec<String> {
    let mut gaps = Vec::new();
    for (table, coverage) in TABLES {
        let TableCoverage::Columns(columns) = coverage else {
            continue;
        };
        for (column, _) in columns.iter().filter(|(_, how)| *how == Coverage::Carried) {
            if IN_THE_FILE_ONLY.contains(&(*table, *column)) {
                continue;
            }
            let before = column_values(source, table, column);
            if before.iter().all(is_default) {
                gaps.push(format!(
                    "{table}.{column}: the seeded office holds no value"
                ));
                continue;
            }
            let after = column_values(target, table, column);
            let same = if column.ends_with("_id") || CHANGED_ON_THE_WAY.contains(&(*table, *column))
            {
                let set = |values: &[rusqlite::types::Value]| {
                    values.iter().filter(|value| !is_default(value)).count()
                };
                set(&before) == set(&after)
            } else {
                before == after
            };
            if !same {
                gaps.push(format!("{table}.{column}: the import holds other values"));
            }
        }
    }
    gaps
}

fn row_count(office: &Office, table: &str) -> i64 {
    database(office)
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .expect("count")
}

/// Every folder and file name under the data folder of an office: the set of
/// files that a refused export must not grow.
fn data_folder_entries(office: &Office) -> Vec<String> {
    let mut names = Vec::new();
    let mut pending = vec![office.serving.office.config.data_folder.clone()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder).expect("a readable folder").flatten() {
            names.push(entry.path().display().to_string());
            if entry.path().is_dir() {
                pending.push(entry.path());
            }
        }
    }
    names.sort();
    names
}

// ---------------------------------------------------------------------------
// Reading an office back through requests
// ---------------------------------------------------------------------------

async fn agent_ids(client: &mut Client) -> HashMap<String, String> {
    let listed = ok(client, "agent.list", json!({})).await;
    listed
        .as_array()
        .expect("agents")
        .iter()
        .map(|agent| {
            (
                agent["name"].as_str().expect("name").to_owned(),
                agent["id"].as_str().expect("id").to_owned(),
            )
        })
        .collect()
}

/// Every id of the office that a name stands for, so two offices that differ
/// only in identities give the same text.
async fn names_of_ids(client: &mut Client) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for kind in ["agent.list", "project.list"] {
        let listed = ok(client, kind, json!({})).await;
        pairs.extend(listed.as_array().expect("rows").iter().map(|row| {
            (
                row["id"].as_str().expect("id").to_owned(),
                row["name"].as_str().expect("name").to_owned(),
            )
        }));
    }
    let tree = ok(client, "hierarchy.tree", json!({})).await;
    pairs.extend(tree["teams"].as_array().expect("teams").iter().map(|team| {
        (
            team["id"].as_str().expect("id").to_owned(),
            team["name"].as_str().expect("name").to_owned(),
        )
    }));
    pairs
}

/// The hierarchy tree with each identity replaced by the name it stands for.
/// The order of teams and members stays, so equal texts mean equal order.
async fn named_tree(client: &mut Client) -> String {
    let mut text = ok(client, "hierarchy.tree", json!({})).await.to_string();
    for (id, name) in names_of_ids(client).await {
        text = text.replace(&id, &format!("<{name}>"));
    }
    text
}

/// The definition fields of every agent, with identities replaced by names.
async fn named_agents(client: &mut Client) -> String {
    let listed = ok(client, "agent.list", json!({})).await;
    let mut text = Value::Array(
        listed
            .as_array()
            .expect("agents")
            .iter()
            .map(|agent| {
                json!({
                    "name": agent["name"],
                    "command": agent["command"],
                    "working_folder": agent["working_folder"],
                    "project_id": agent["project_id"],
                    "status": agent["status"],
                    "created_at": agent["created_at"],
                    "worktree": agent["worktree"],
                })
            })
            .collect(),
    )
    .to_string();
    for (id, name) in names_of_ids(client).await {
        text = text.replace(&id, &format!("<{name}>"));
    }
    text
}

async fn schedules_of(client: &mut Client) -> Vec<Value> {
    let listed = ok(client, "schedule.list", json!({})).await;
    listed["schedules"].as_array().expect("schedules").clone()
}

fn schedule_named<'a>(schedules: &'a [Value], name: &str) -> &'a Value {
    schedules
        .iter()
        .find(|schedule| schedule["name"] == name)
        .unwrap_or_else(|| panic!("no schedule named {name}"))
}

async fn setting_of(client: &mut Client, key: &str) -> String {
    let setting = ok(client, "settings.get", json!({"key": key})).await;
    setting["value"].as_str().expect("value").to_owned()
}

fn file_of(text: &str) -> Value {
    serde_json::from_str(text).expect("the export file is JSON")
}

// ---------------------------------------------------------------------------
// Seeding
// ---------------------------------------------------------------------------

fn additions(flags: &[&str], env: &[(&str, &str)], prompt: Option<&str>) -> Value {
    json!({
        "flags": flags,
        "env": env.iter().map(|(name, value)| json!({"name": name, "value": value})).collect::<Vec<_>>(),
        "startup_prompt": prompt,
    })
}

fn agent_template_body(office: &Office, pattern: &str) -> Value {
    json!({
        "body_version": 1,
        "name_pattern": pattern,
        "command": "claude",
        "working_folder": office.work_path(),
    })
}

fn team_template_body(office: &Office, members: u64) -> Value {
    let entry = |pattern: &str| json!({"name_pattern": pattern, "command": "claude", "working_folder": office.work_path()});
    json!({
        "body_version": 1,
        "lead": entry("{team}-lead"),
        "members": [{"entry": entry("{team}-member-{n}"), "count": members}],
    })
}

async fn save_template(client: &mut Client, name: &str, kind: &str, body: Value) -> String {
    let saved = ok(
        client,
        "template.save",
        json!({"name": name, "kind": kind, "body": body}),
    )
    .await;
    saved["template"]["id"].as_str().expect("id").to_owned()
}

async fn create_ceo(office: &Office, client: &mut Client, name: &str) -> String {
    let created = ok(
        client,
        "agent.create",
        json!({
            "name": name,
            "command": "claude",
            "working_folder": office.work_path(),
            "role": {"kind": "ceo"},
        }),
    )
    .await;
    created["id"].as_str().expect("id").to_owned()
}

async fn create_team_from(
    client: &mut Client,
    template_id: &str,
    team_name: &str,
    parent: &str,
    project: &str,
) {
    ok(
        client,
        "template.create_team",
        json!({
            "template_id": template_id,
            "team_name": team_name,
            "parent_agent_id": parent,
            "project_id": project,
        }),
    )
    .await;
}

async fn set_additions(client: &mut Client, agent_id: &str, additions: Value) {
    ok(
        client,
        "agent.additions.set",
        json!({"agent_id": agent_id, "additions": additions}),
    )
    .await;
}

async fn save_schedule(client: &mut Client, fields: Value) -> String {
    let saved = ok(client, "schedule.save", fields).await;
    saved["schedule"]["id"].as_str().expect("id").to_owned()
}

fn schedule_fields(name: &str, text: &str, target: &str, repeat: &Value, on: bool) -> Value {
    json!({
        "name": name,
        "text": text,
        "target_agent_id": target,
        "repeat": repeat,
        "on": on,
    })
}

async fn create_card(client: &mut Client, key: &str, note: &str, extra: Value) -> Value {
    let mut fields = json!({
        "title": format!("Card {key}"),
        "note": note,
        "status": "todo",
        "request_key": key,
    });
    for (name, value) in extra.as_object().expect("extra fields") {
        fields[name] = value.clone();
    }
    ok(client, "board.create", fields).await
}

/// The office of SC-001: 12 agents (one CEO, two leads, nine members), 3
/// projects, 2 teams, 4 templates, 5 schedules, 30 cards, 2 tasks with 6 task
/// sessions, 3 secrets, 4 changed settings, 5 environment values, 3 secret
/// placeholders, a hold of the person and a hold of the office. Own worktrees
/// are not seeded: they need a git repository. The archive of a lead with its
/// team has its own round trip test.
async fn seeded_office() -> Office {
    let office = Office::open().await;
    let mut client = office.client().await;
    for (name, value) in SECRETS {
        ok(
            &mut client,
            "secret.set",
            json!({"name": name, "value": value}),
        )
        .await;
    }
    for (key, value) in CHANGED_SETTINGS {
        client.set_setting(key, value).await;
    }
    let mut projects = Vec::new();
    for name in PROJECT_NAMES {
        let folder = office.work_folder.path().join(name.to_lowercase());
        fs::create_dir_all(&folder).expect("project folder");
        let created = ok(
            &mut client,
            "project.create",
            json!({"name": name, "folder": folder.to_str().expect("utf-8 path")}),
        )
        .await;
        projects.push(created["id"].as_str().expect("id").to_owned());
    }
    let squad_a = save_template(
        &mut client,
        "Squad A",
        "team",
        team_template_body(&office, 4),
    )
    .await;
    let squad_b = save_template(
        &mut client,
        "Squad B",
        "team",
        team_template_body(&office, 5),
    )
    .await;
    save_template(
        &mut client,
        "Reviewer",
        "agent",
        agent_template_body(&office, "reviewer-{n}"),
    )
    .await;
    save_template(
        &mut client,
        "Builder",
        "agent",
        agent_template_body(&office, "builder-{n}"),
    )
    .await;
    let chief = create_ceo(&office, &mut client, "Chief").await;
    create_team_from(&mut client, &squad_a, "Alpha", &chief, &projects[0]).await;
    create_team_from(&mut client, &squad_b, "Beta", &chief, &projects[1]).await;
    let ids = agent_ids(&mut client).await;
    assert_eq!(ids.len(), 12, "{ids:?}");
    set_additions(
        &mut client,
        &chief,
        additions(
            &["--chief-flag"],
            &[
                ("CHIEF_KEY_A", ENV_VALUES[0]),
                ("CHIEF_KEY_B", ENV_VALUES[1]),
            ],
            Some(&format!("Run the office. {PLACEHOLDER_PROMPT}")),
        ),
    )
    .await;
    set_additions(
        &mut client,
        &ids["Alpha-lead"],
        additions(
            &["--model", "opus"],
            &[("LEAD_KEY", ENV_VALUES[2]), ("LEAD_REGION", ENV_VALUES[3])],
            Some("Read the plan first."),
        ),
    )
    .await;
    set_additions(
        &mut client,
        &ids["Beta-member-1"],
        additions(&[], &[("MEMBER_KEY", ENV_VALUES[4])], None),
    )
    .await;
    seed_schedules(&office, &mut client, &ids).await;
    seed_cards(&mut client, &ids, &projects).await;
    ok(&mut client, "hold.set", json!({"agent_id": chief})).await;
    edit_stored(office, |connection| store_task_rows(connection, &ids)).await
}

async fn seed_schedules(office: &Office, client: &mut Client, ids: &HashMap<String, String>) {
    let daily = json!({"kind": "daily", "time": "09:00"});
    let weekly = json!({"kind": "weekly", "days": ["mon", "thu"], "time": "08:30"});
    let every_six = json!({"kind": "every_hours", "hours": 6});
    save_schedule(
        client,
        schedule_fields(
            "Morning check",
            &format!("Report the build. {PLACEHOLDER_SCHEDULE}"),
            &ids["Chief"],
            &daily,
            true,
        ),
    )
    .await;
    save_schedule(
        client,
        schedule_fields(
            "Lead sweep",
            "Sweep the board.",
            &ids["Alpha-lead"],
            &every_six,
            true,
        ),
    )
    .await;
    save_schedule(
        client,
        schedule_fields(
            "Member ping",
            "Check in.",
            &ids["Beta-member-2"],
            &weekly,
            true,
        ),
    )
    .await;
    save_schedule(
        client,
        schedule_fields(
            "Beta daily",
            "Close the day.",
            &ids["Beta-lead"],
            &daily,
            false,
        ),
    )
    .await;
    let project_folder = office.work_folder.path().join("alpha");
    save_schedule(
        client,
        json!({
            "name": "Fresh helper",
            "text": "Start a helper.",
            "target_kind": "new_temp",
            "parent_agent_id": ids["Alpha-lead"],
            "cli_command": "claude",
            "working_folder": project_folder.to_str().expect("utf-8 path"),
            "own_worktree": false,
            "repeat": {"kind": "every_hours", "hours": 8},
            "on": true,
        }),
    )
    .await;
}

async fn seed_cards(client: &mut Client, ids: &HashMap<String, String>, projects: &[String]) {
    let assignees = [&ids["Chief"], &ids["Alpha-member-1"], &ids["Beta-lead"]];
    for index in 0..CARD_COUNT {
        let mut extra = json!({"status": CARD_COLUMNS[index % CARD_COLUMNS.len()]});
        if index % 3 == 0 {
            extra["project_id"] = json!(projects[index % projects.len()]);
        }
        if index % 5 == 0 {
            extra["assignee_id"] = json!(assignees[index % assignees.len()]);
        }
        let note = if index == 0 {
            format!("First card {PLACEHOLDER_NOTE}")
        } else {
            format!("Note {index}")
        };
        create_card(client, &format!("seed-{index:02}"), &note, extra).await;
    }
}

/// The rows that no request makes: two tasks, six task sessions on six
/// agents, and a hold that the office set itself on one member.
fn store_task_rows(connection: &Connection, ids: &HashMap<String, String>) {
    for (index, task) in ["T-1", "T-2"].iter().enumerate() {
        connection
            .execute(
                "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES (?1, ?2, ?3)",
                params![
                    task,
                    format!("Task {task}"),
                    1_700_000_700_000_i64 + offset(index)
                ],
            )
            .expect("task");
    }
    let session_agents = [
        "Chief",
        "Alpha-lead",
        "Beta-lead",
        "Alpha-member-1",
        "Alpha-member-2",
        "Beta-member-1",
    ];
    assert_eq!(session_agents.len(), SESSION_COUNT);
    for (index, name) in session_agents.iter().enumerate() {
        insert_task_session(connection, &ids[*name], ["T-1", "T-2"][index % 2], index);
    }
    connection
        .execute(
            "INSERT INTO hierarchy_holds (scope, set_by, reason, since) VALUES (?1, 'office', ?2, ?3)",
            params![ids["Alpha-member-3"], OFFICE_HOLD_REASON, 1_700_000_200_000_i64],
        )
        .expect("office hold");
}

fn insert_task_session(connection: &Connection, agent_id: &str, task_id: &str, index: usize) {
    connection
        .execute(
            "INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, name_in_cli, \
             cli_session_id, can_reopen, started_at, last_used_at, last_text, submitted_at) \
             VALUES (?1, ?2, ?3, ?4, 1, NULL, 0, ?5, ?6, ?7, NULL)",
            params![
                kernel::AgentId::generate().to_string(),
                agent_id,
                task_id,
                format!("session {index}"),
                1_700_000_800_000_i64 + offset(index),
                1_700_000_900_000_i64 + offset(index),
                format!("Working on part {index}."),
            ],
        )
        .expect("task session");
}

// ---------------------------------------------------------------------------
// Documents that a test writes by hand, from the golden fixture
// ---------------------------------------------------------------------------

fn fixture() -> Value {
    serde_json::from_str(GOLDEN_FIXTURE).expect("the golden fixture is JSON")
}

/// Sets `counts` from the records, as the writer of the file does.
fn recount(document: &mut Value) {
    for kind in [
        "projects",
        "agents",
        "teams",
        "templates",
        "schedules",
        "cards",
        "tasks",
        "task_sessions",
    ] {
        document["counts"][kind] = json!(document[kind].as_array().expect("records").len());
    }
}

/// A valid file with no record at all.
fn empty_document() -> Value {
    let mut document = fixture();
    for kind in [
        "projects",
        "agents",
        "teams",
        "templates",
        "schedules",
        "cards",
        "tasks",
        "task_sessions",
    ] {
        document[kind] = json!([]);
    }
    document["settings"] = json!({});
    recount(&mut document);
    document
}

/// A valid file of the first three agents of the golden fixture (a CEO, a
/// lead with its team, and a member), one project, one schedule, and one
/// card, with the working folders of `folder`. `held` is the agents that the
/// person holds, by position.
fn small_document(folder: &str, held: &[usize]) -> Value {
    let mut document = fixture();
    let agents = document["agents"].as_array_mut().expect("agents");
    agents.truncate(3);
    for (index, agent) in agents.iter_mut().enumerate() {
        agent["working_folder"] = json!(folder);
        agent["holds"] = if held.contains(&index) {
            json!([{"set_by": "person", "reason": "Waiting for review", "since": 1_700_000_100_000_u64}])
        } else {
            json!([])
        };
    }
    document["projects"]
        .as_array_mut()
        .expect("projects")
        .truncate(1);
    document["schedules"] = json!([document["schedules"][0].clone()]);
    document["cards"] = json!([document["cards"][0].clone()]);
    document["task_sessions"] = json!([document["task_sessions"][0].clone()]);
    recount(&mut document);
    document
}

fn bytes_of(document: &Value) -> Vec<u8> {
    document.to_string().into_bytes()
}

// ---------------------------------------------------------------------------
// US1, US2, SC-001, SC-002, SC-005, SC-007, SC-012, SC-015: the whole office
// ---------------------------------------------------------------------------

/// Compares two export files key by key, so a failure names the key. Cards
/// are compared by column and position: the file lists the cards of a new
/// office by column, and the position in the column is what the board shows.
fn assert_same_files(exported_again: &str, exported_first: &str) {
    let (mut again, mut first) = (file_of(exported_again), file_of(exported_first));
    for file in [&mut again, &mut first] {
        file["cards"]
            .as_array_mut()
            .expect("cards")
            .sort_by_key(|card| (card["column"].to_string(), card["order"].as_i64()));
    }
    for (key, value) in first.as_object().expect("a file") {
        assert_eq!(
            &again[key], value,
            "the new office exports {key} differently"
        );
    }
}

fn assert_notice_tells_what_the_file_lacks(prepared: &Value) {
    let notice = &prepared["notice"];
    assert_eq!(notice["environment_values_emptied"], ENV_VALUES.len());
    assert_eq!(notice["placeholders_made_nameless"], SECRETS.len());
    let not_held = notice["not_held"].to_string();
    for kind in [
        "secrets",
        "store key",
        "office token",
        "environment values",
        "card comments",
        "card activity",
        "card times",
        "card attachments",
        "approvals of the command and folder",
        "personas",
        "system prompts",
        "Expert mode",
        "CEO guide",
        "keep-awake switch",
        "switch for structure changes",
        "agent language",
        "limit of memory writes",
        "search by meaning",
        "earlier versions of the memory entries",
    ] {
        assert!(
            not_held.contains(kind),
            "the notice lacks {kind}: {not_held}"
        );
    }
    let written_as_is = notice["written_as_is"].to_string();
    for kind in [
        "commands",
        "flags",
        "startup prompts",
        "schedule texts",
        "card notes",
        "folders",
    ] {
        assert!(
            written_as_is.contains(kind),
            "the notice lacks {kind}: {written_as_is}"
        );
    }
}

fn assert_file_holds_what_the_office_holds(file: &Value) {
    assert_eq!(file["version"], 1);
    let expected = json!({
        "projects": 3, "agents": 12, "teams": 2, "templates": 4,
        "schedules": 5, "cards": CARD_COUNT, "tasks": 2, "task_sessions": SESSION_COUNT,
    });
    assert_eq!(file["counts"], expected);
    for (key, value) in CHANGED_SETTINGS {
        assert_eq!(file["settings"][key], value, "setting {key}");
    }
    let agents = file["agents"].as_array().expect("agents");
    let env_names: usize = agents
        .iter()
        .map(|agent| agent["env_names"].as_array().expect("names").len())
        .sum();
    assert_eq!(env_names, ENV_VALUES.len(), "the names stay, the values go");
    let holders: Vec<&str> = agents
        .iter()
        .flat_map(|agent| agent["holds"].as_array().expect("holds"))
        .map(|hold| hold["set_by"].as_str().expect("set_by"))
        .collect();
    assert_eq!(holders.len(), 2);
    assert!(holders.contains(&"person") && holders.contains(&"office"));
}

fn assert_file_has_no_secret(text: &str) {
    let names = SECRETS.map(|(name, _)| name);
    let values = SECRETS.map(|(_, value)| value);
    not_holding(text, &names);
    not_holding(text, &values);
    not_holding(text, &ENV_VALUES);
    assert_eq!(
        text.matches(NAMELESS_PLACEHOLDER).count(),
        SECRETS.len(),
        "each placeholder is written nameless"
    );
}

/// The preview lists everything that the file holds and the office will
/// create, as the file holds it (SC-007).
fn assert_preview_shows_every_record(preview: &Value, file: &Value) {
    let shown_agents = preview["agents"].as_array().expect("agents");
    let file_agents = file["agents"].as_array().expect("agents");
    assert_eq!(shown_agents.len(), file_agents.len());
    for (shown, held) in shown_agents.iter().zip(file_agents) {
        for field in [
            "name",
            "command",
            "working_folder",
            "flags",
            "env_names",
            "startup_prompt",
            "worktree_branch",
        ] {
            assert_eq!(shown[field], held[field], "agent {} {field}", held["name"]);
        }
        assert_eq!(
            shown["holds"].as_array().map(Vec::len),
            held["holds"].as_array().map(Vec::len)
        );
    }
    let shown_schedules = preview["schedules"].as_array().expect("schedules");
    for (shown, held) in shown_schedules
        .iter()
        .zip(file["schedules"].as_array().expect("schedules"))
    {
        assert_eq!(shown["name"], held["name"]);
        assert_eq!(shown["text"], held["text"]);
    }
    assert_eq!(shown_schedules.len(), 5);
    let temp = schedule_target_named(shown_schedules, "Fresh helper");
    assert_eq!(temp["new_temp"]["command"], "claude");
    assert!(temp["new_temp"]["working_folder"].is_string());
    assert_eq!(temp["new_temp"]["own_worktree"], true);
    assert_eq!(preview["projects"].as_array().expect("projects").len(), 3);
    assert_eq!(preview["templates"].as_array().expect("templates").len(), 4);
    assert_eq!(
        preview["counts"],
        json!({"teams": 2, "cards": CARD_COUNT, "tasks": 2, "task_sessions": SESSION_COUNT,
               "memory_entries": 0})
    );
}

fn schedule_target_named<'a>(schedules: &'a [Value], name: &str) -> &'a Value {
    &schedules
        .iter()
        .find(|schedule| schedule["name"] == name)
        .unwrap_or_else(|| panic!("no schedule named {name}"))["target"]
}

/// The permission switches come first among the settings of the preview, and
/// only settings that differ from the office are shown (SC-012).
fn assert_switches_are_shown_first(preview: &Value) {
    let keys: Vec<&str> = preview["settings"]
        .as_array()
        .expect("settings")
        .iter()
        .map(|setting| setting["key"].as_str().expect("key"))
        .collect();
    assert_ne!(keys.len(), 0, "no setting is shown");
    let switches_shown = keys
        .iter()
        .filter(|key| PERMISSION_SWITCHES.contains(key))
        .count();
    assert!(
        keys[..switches_shown]
            .iter()
            .all(|key| PERMISSION_SWITCHES.contains(key)),
        "a switch comes after another setting: {keys:?}"
    );
    assert!(keys.contains(&"agents_edit_definitions"), "{keys:?}");
    assert_eq!(keys[0], "agents_edit_definitions");
}

fn assert_result_tells_what_is_left(result: &Value) {
    assert_eq!(result["secrets_not_carried"], true);
    assert_eq!(
        result["card_data_not_carried"],
        json!(["comments", "activity", "attachments"])
    );
    assert_eq!(result["placeholders_nameless"], SECRETS.len());
    let without_value = result["environment_variables_without_value"]
        .as_array()
        .expect("agents without values");
    assert_eq!(without_value.len(), 3);
    let names: usize = without_value
        .iter()
        .map(|agent| agent["names"].as_array().expect("names").len())
        .sum();
    assert_eq!(names, ENV_VALUES.len());
    let off = result["schedules_off"].as_array().expect("schedules off");
    assert!(
        off.is_empty(),
        "every link came, so the result lists no schedule: {off:?}"
    );
    let held = result["agents_held"].as_array().expect("agents held");
    assert_eq!(held.len(), 2);
    let setters: Vec<&str> = held
        .iter()
        .flat_map(|agent| agent["holds"].as_array().expect("holds"))
        .map(|hold| hold["set_by"].as_str().expect("set_by"))
        .collect();
    assert!(setters.contains(&"person") && setters.contains(&"office"));
}

/// Every imported agent is stopped, every schedule is off, no CLI ran, and no
/// agent has a session to continue (SC-005).
async fn assert_nothing_runs(office: &Office, client: &mut Client) {
    let listed = ok(client, "agent.list", json!({})).await;
    for agent in listed.as_array().expect("agents") {
        assert_eq!(agent["status"], "stopped", "{}", agent["name"]);
        let sessions = client.sessions(agent["id"].as_str().expect("id")).await;
        assert!(sessions.is_empty(), "{} has a session", agent["name"]);
    }
    let schedules = schedules_of(client).await;
    assert_eq!(schedules.len(), 5);
    assert!(
        schedules
            .iter()
            .all(|schedule| schedule["on"] == false && schedule["off_reason"] == "imported"),
        "a schedule is on or has another reason"
    );
    assert!(
        records_of(office.records_path()).is_empty(),
        "a CLI process started"
    );
}

async fn assert_one_create_each(client: &mut Client) {
    for (name, id) in agent_ids(client).await {
        let own = ok(client, "agent.actions", json!({"agent_id": id})).await;
        let creates: Vec<&Value> = own
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == "create")
            .collect();
        assert_eq!(creates.len(), 1, "one create entry for {name}");
        assert_eq!(creates[0]["actor"], "user");
        not_holding(&own.to_string(), &ENV_VALUES);
    }
}

#[tokio::test]
async fn the_whole_office_exports_and_imports_equal_field_by_field_and_nothing_runs() {
    let source = Box::pin(seeded_office()).await;
    let source = edit_stored(source, fill_every_carried_column).await;
    let mut client = source.client().await;
    let before_tree = named_tree(&mut client).await;
    let before_agents = named_agents(&mut client).await;

    let (text, prepared) = export_text(&mut client).await;

    assert_notice_tells_what_the_file_lacks(&prepared);
    assert_file_has_no_secret(&text);
    let file = file_of(&text);
    assert_file_holds_what_the_office_holds(&file);
    let exports = actions(&mut client, "export").await;
    assert_eq!(exports.len(), 1);
    assert_eq!(exports[0]["actor"], "user");
    assert!(
        exports[0]["detail"]
            .as_str()
            .expect("detail")
            .contains("agents 12")
    );
    not_holding(&json!(exports).to_string(), &ENV_VALUES);
    assert_eq!(
        named_tree(&mut client).await,
        before_tree,
        "export changed the tree"
    );

    let target = Office::open().await;
    target
        .clis
        .add("claude", &recording_body(target.records_path(), "sleep 30"));
    let mut other = target.client().await;
    let before_import = snapshot(&target);
    let (import_id, shown) = preview(&mut other, text.as_bytes()).await;
    assert_eq!(snapshot(&target), before_import, "the preview wrote");
    assert_preview_shows_every_record(&shown, &file);
    assert_switches_are_shown_first(&shown);
    let result = confirm(&mut other, &import_id).await;

    assert_eq!(result["counts"], file["counts"]);
    assert_result_tells_what_is_left(&result);
    let gaps = carried_column_gaps(&source, &target);
    assert!(gaps.is_empty(), "{gaps:#?}");
    let (again, _) = export_text(&mut other).await;
    assert_same_files(&again, &text);
    assert_eq!(named_tree(&mut other).await, before_tree);
    assert_eq!(named_agents(&mut other).await, before_agents);
    assert_eq!(
        row_count(&target, "secret_secrets"),
        0,
        "an import made a secret"
    );
    assert_eq!(row_count(&target, "secret_grants"), 0);
    assert_eq!(
        setting_of(&mut other, "agents_edit_definitions").await,
        "off"
    );
    let imports = actions(&mut other, "import").await;
    assert_eq!(imports.len(), 1);
    assert!(
        imports[0]["detail"]
            .as_str()
            .expect("detail")
            .contains("agents 12")
    );
    not_holding(&json!(imports).to_string(), &ENV_VALUES);
    not_holding(
        &json!(imports).to_string(),
        &SECRETS.map(|(name, value)| [name, value]).concat(),
    );
    assert_one_create_each(&mut other).await;
    assert_nothing_runs(&target, &mut other).await;

    let target = restart(target).await;
    let mut other = target.client().await;
    assert_nothing_runs(&target, &mut other).await;
    let member = agent_ids(&mut other).await["Beta-member-2"].clone();
    other.start(&member).await;
    let records = support::office_client::wait_for_records(target.records_path(), 1).await;
    let arguments = support::without_hook_settings(&records[0].arguments);
    assert!(
        arguments
            .iter()
            .all(|argument| !argument.contains("resume") && !argument.contains("continue")),
        "{arguments:?}"
    );
    assert_eq!(
        row_count(&source, "secret_secrets"),
        offset(SECRETS.len()),
        "the export took a secret from the source"
    );
    source.serving.stop().await;
    target.serving.stop().await;
}

// ---------------------------------------------------------------------------
// An empty office, and the golden fixture
// ---------------------------------------------------------------------------

#[tokio::test]
async fn an_empty_office_exports_and_imports_with_no_record() {
    let source = Office::open().await;
    let mut client = source.client().await;

    let (text, prepared) = export_text(&mut client).await;

    let file = file_of(&text);
    for counts in [&prepared["counts"], &file["counts"]] {
        assert!(
            counts
                .as_object()
                .expect("counts")
                .values()
                .all(|count| count == 0),
            "{counts}"
        );
    }
    let target = Office::open().await;
    let mut other = target.client().await;
    let (_, result) = import_text(&mut other, text.as_bytes()).await;
    assert!(
        result["counts"]
            .as_object()
            .expect("counts")
            .values()
            .all(|count| count == 0),
        "{result}"
    );
    assert_eq!(row_count(&target, "agent_agents"), 0);
    source.serving.stop().await;
    target.serving.stop().await;
}

#[tokio::test]
async fn the_golden_fixture_of_version_one_previews_and_imports() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let fixture = fixture();

    let (shown, result) = import_text(&mut client, GOLDEN_FIXTURE.as_bytes()).await;

    assert_eq!(shown["agents"].as_array().expect("agents").len(), 5);
    assert_eq!(shown["counts"]["teams"], 1);
    for kind in [
        "projects",
        "agents",
        "teams",
        "templates",
        "schedules",
        "cards",
        "tasks",
    ] {
        assert_eq!(result["counts"][kind], fixture["counts"][kind], "{kind}");
    }
    let schedules = schedules_of(&mut client).await;
    let reasons: HashMap<&str, &str> = [
        ("Morning check", "imported"),
        ("Weekly sweep", "imported"),
        ("One time", "target_deleted"),
        ("Every few hours", "parent_removed"),
    ]
    .into();
    for (name, reason) in reasons {
        let schedule = schedule_named(&schedules, name);
        assert_eq!(schedule["on"], false, "{name}");
        assert_eq!(schedule["off_reason"], reason, "{name}");
    }
    let held: Vec<&str> = result["agents_held"]
        .as_array()
        .expect("held")
        .iter()
        .map(|held| held["agent"].as_str().expect("agent"))
        .collect();
    assert!(held.contains(&"Ada"), "{held:?}");
    let listed = ok(&mut client, "agent.list", json!({})).await;
    assert!(
        listed
            .as_array()
            .expect("agents")
            .iter()
            .all(|agent| agent["worktree"].is_null() && agent["status"] == "stopped"),
        "an own worktree or a running agent came"
    );
    let archived = ok(&mut client, "agent.list_archived", json!({})).await;
    let archived_names: Vec<&str> = archived
        .as_array()
        .expect("archived agents")
        .iter()
        .map(|agent| agent["name"].as_str().expect("name"))
        .collect();
    assert_eq!(archived_names, ["Old Olga"]);
    office.serving.stop().await;
}

/// 0044/FR-002 after an import: an archived agent keeps its hold, and the
/// `hold.changed` that the import sends leaves it out of the list of agents
/// on hold, as every other `hold.changed` does.
#[tokio::test]
async fn an_imported_archived_agent_keeps_its_hold_and_the_hold_event_leaves_it_out() {
    let source = Office::open().await;
    let mut client = source.client().await;
    let (_ceo, team_agents, _team) = office_with_team(&mut client, &source).await;
    ok(&mut client, "hold.set", json!({"agent_id": team_agents[0]})).await;
    let archived = client.archive(&team_agents[0]).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let (text, _) = export_text(&mut client).await;
    let target = Office::open().await;
    let mut watcher = target.client().await;
    let mut other = target.client().await;

    import_text(&mut other, text.as_bytes()).await;

    let event = watcher.next_event("hold.changed").await;
    let archived_ids: Vec<Value> = ok(&mut other, "agent.list_archived", json!({}))
        .await
        .as_array()
        .expect("archived agents")
        .iter()
        .map(|agent| agent["id"].clone())
        .collect();
    assert_eq!(archived_ids.len(), AGENTS_PER_TEAM);
    let held = event["agents"].as_array().expect("agent holds");
    assert!(
        held.iter()
            .all(|hold| !archived_ids.contains(&hold["agent_id"])),
        "{event}"
    );
    let stored_scopes: Vec<Value> = database(&target)
        .prepare("SELECT scope FROM hierarchy_holds")
        .expect("prepare")
        .query_map([], |row| row.get::<_, String>(0))
        .expect("query")
        .map(|scope| Value::String(scope.expect("scope")))
        .collect();
    assert!(
        !stored_scopes.is_empty(),
        "the archived agents keep their holds"
    );
    assert!(
        stored_scopes
            .iter()
            .all(|scope| archived_ids.contains(scope)),
        "{stored_scopes:?}"
    );
    source.serving.stop().await;
    target.serving.stop().await;
}

/// The archive of each agent by name: its time, its actor, and its set.
async fn archives_by_name(client: &mut Client) -> BTreeMap<String, (i64, String, String)> {
    ok(client, "agent.list_archived", json!({}))
        .await
        .as_array()
        .expect("archived agents")
        .iter()
        .map(|agent| {
            let archive = &agent["archive"];
            (
                agent["name"].as_str().expect("name").to_owned(),
                (
                    archive["at"].as_i64().expect("at"),
                    archive["by"].as_str().expect("by").to_owned(),
                    archive["set_id"].as_str().expect("set").to_owned(),
                ),
            )
        })
        .collect()
}

/// SC-001, 0044 part: a lead archived with its team comes back archived, in
/// one new archive set, at the same time and by the same actor, and a
/// restore in the new office brings back the tree that the old office had.
#[tokio::test]
async fn an_archived_lead_with_its_team_comes_back_archived_and_restores_its_tree() {
    let source = Office::open().await;
    let mut client = source.client().await;
    let (_ceo, team_agents, _team) = office_with_team(&mut client, &source).await;
    let tree_before_the_archive = named_tree(&mut client).await;
    let lead_name = names_of_ids(&mut client)
        .await
        .into_iter()
        .find(|(id, _)| *id == team_agents[0])
        .map(|(_, name)| name)
        .expect("lead name");
    let archived = client.archive(&team_agents[0]).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let archives_before = archives_by_name(&mut client).await;
    assert_eq!(archives_before.len(), AGENTS_PER_TEAM);

    let (text, _) = export_text(&mut client).await;
    let file = file_of(&text);
    let sets_in_file: Vec<&Value> = file["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .filter_map(|agent| agent["archive"].get("archive_set"))
        .collect();
    assert_eq!(sets_in_file, vec![&json!("s1"); AGENTS_PER_TEAM]);
    let target = Office::open().await;
    let mut other = target.client().await;
    import_text(&mut other, text.as_bytes()).await;

    let archives_after = archives_by_name(&mut other).await;
    let without_set = |archives: &BTreeMap<String, (i64, String, String)>| {
        archives
            .iter()
            .map(|(name, (at, by, _))| (name.clone(), *at, by.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(without_set(&archives_after), without_set(&archives_before));
    let new_sets: HashSet<&String> = archives_after.values().map(|(_, _, set)| set).collect();
    assert_eq!(new_sets.len(), 1, "{archives_after:?}");
    assert!(
        !archives_before
            .values()
            .any(|(_, _, set)| new_sets.contains(set)),
        "the set has a new id"
    );
    assert_eq!(ids_of(&mut other, "agent.list").await.len(), 1);
    let new_lead = ok(&mut other, "agent.list_archived", json!({}))
        .await
        .as_array()
        .expect("archived agents")
        .iter()
        .find(|agent| agent["name"] == json!(lead_name))
        .map(|agent| agent["id"].as_str().expect("id").to_owned())
        .expect("archived lead");
    let restored = restore(&mut other, &new_lead).await;
    assert_eq!(restored["ok"], true, "{restored}");
    let places = restored["result"]["restored"].as_array().expect("places");
    assert_eq!(places.len(), AGENTS_PER_TEAM);
    assert!(
        places.iter().all(|place| place["reason"].is_null()),
        "{places:?}"
    );
    assert_eq!(named_tree(&mut other).await, tree_before_the_archive);
    source.serving.stop().await;
    target.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-003: the invalid files
// ---------------------------------------------------------------------------

fn invalid_file(mutate: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut document = fixture();
    mutate(&mut document);
    recount(&mut document);
    bytes_of(&document)
}

fn copies_of(document: &Value, kind: &str, count: usize, rename: &str) -> Vec<Value> {
    (0..count)
        .map(|number| {
            let mut copy = document[kind][0].clone();
            copy[rename] = json!(format!("{kind} copy {number}"));
            copy
        })
        .collect()
}

/// Sixteen of the 17 files of SC-003 as bytes; the 17th is a file over the
/// size limit, which no one of these is. Each text that must not come back
/// in a refusal holds the word MARKER.
fn invalid_files() -> Vec<(&'static str, Vec<u8>)> {
    let cut = GOLDEN_FIXTURE.as_bytes()[..GOLDEN_FIXTURE.len() / 2].to_vec();
    vec![
        (
            "unknown format version",
            invalid_file(|doc| doc["version"] = json!(9)),
        ),
        ("cut file", cut),
        (
            "two names that differ in case",
            invalid_file(|doc| doc["agents"][4]["name"] = json!("ADA")),
        ),
        (
            "member under a member",
            invalid_file(|doc| {
                doc["agents"][4]["role"] = json!("member");
                doc["agents"][4]["parent"] = json!({"ref": "a3"});
                doc["agents"][4]["team"] = json!("t1");
            }),
        ),
        (
            "schedule target the file lacks",
            invalid_file(|doc| doc["schedules"][0]["target"] = json!({"agent": {"ref": "a9"}})),
        ),
        (
            "card assignee the file lacks",
            invalid_file(|doc| doc["cards"][0]["assignee"] = json!({"ref": "a9"})),
        ),
        (
            "team template of 51 agents",
            invalid_file(|doc| doc["templates"][1]["body"]["members"][0]["count"] = json!(50)),
        ),
        (
            "201 cards",
            invalid_file(|doc| {
                let more = copies_of(doc, "cards", 197, "title");
                doc["cards"].as_array_mut().expect("cards").extend(more);
            }),
        ),
        (
            "201 schedules",
            invalid_file(|doc| {
                let more = copies_of(doc, "schedules", 197, "name");
                doc["schedules"]
                    .as_array_mut()
                    .expect("schedules")
                    .extend(more);
            }),
        ),
        (
            "51 agent-made schedules of one maker",
            invalid_file(|doc| {
                let mut more = copies_of(doc, "schedules", 51, "name");
                for schedule in &mut more {
                    schedule["maker"] = json!({"agent": {"ref": "a2"}});
                }
                doc["schedules"]
                    .as_array_mut()
                    .expect("schedules")
                    .extend(more);
            }),
        ),
        (
            "a name over its limit",
            invalid_file(|doc| {
                doc["agents"][4]["name"] = json!(format!("MARKER{}", "x".repeat(5000)));
            }),
        ),
        (
            "a schedule name with a control character",
            invalid_file(|doc| doc["schedules"][0]["name"] = json!("bad\u{7}MARKER")),
        ),
        (
            "a non-empty environment value",
            invalid_file(|doc| {
                doc["templates"][0]["body"]["additions"]["env"][0]["value"] =
                    json!("MARKER-env-value");
            }),
        ),
        (
            "a placeholder that has a name",
            invalid_file(|doc| {
                doc["agents"][1]["startup_prompt"] = json!("use [secret MARKER_ABC] here");
            }),
        ),
        (
            "a field that the version does not define",
            invalid_file(|doc| doc["agents"][0]["extra_field"] = json!("MARKER")),
        ),
        ("a file that is not text", vec![0xff, 0xfe, 0xfd, 0x80]),
    ]
}

/// Uploads chunks of spaces until the server refuses one; returns the
/// refusal.
async fn upload_until_refused(client: &mut Client, total_bytes: usize) -> Value {
    let chunk = STANDARD.encode(vec![b' '; CHUNK_BYTES]);
    let mut upload_id = Value::Null;
    let chunks = total_bytes.div_ceil(CHUNK_BYTES);
    for index in 0..chunks {
        let last = index + 1 == chunks;
        let data = if last {
            STANDARD.encode(vec![b' '; total_bytes - index * CHUNK_BYTES])
        } else {
            chunk.clone()
        };
        let answer = client
            .ask(
                "office.import.chunk",
                json!({"upload_id": upload_id, "index": index, "data": data, "last": last}),
            )
            .await;
        if answer["ok"] != true {
            return answer;
        }
        upload_id = answer["result"]["upload_id"].clone();
    }
    panic!("the server took {total_bytes} bytes");
}

#[tokio::test]
async fn each_invalid_file_is_refused_whole_with_its_reason_and_the_office_stays_as_it_was() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let before = snapshot(&office);

    for (name, bytes) in invalid_files() {
        let refused = preview_answer(&mut client, &bytes).await;

        assert_eq!(refused["ok"], false, "{name} was accepted");
        for part in ["record", "field", "reason"] {
            assert!(
                refused["error"]["fields"][part]
                    .as_str()
                    .is_some_and(|text| !text.is_empty()),
                "{name}: no {part} in {refused}"
            );
        }
        not_holding(&refused.to_string(), &["MARKER", "marker-env"]);
        assert_eq!(snapshot(&office), before, "{name} changed the office");
    }
    let too_large = upload_until_refused(&mut client, MAX_FILE_BYTES + 1).await;
    assert_eq!(reason_of(&too_large), "file_too_large");
    assert_eq!(too_large["error"]["fields"]["record"], "file");
    assert_eq!(too_large["error"]["fields"]["field"], "size");
    assert_eq!(
        snapshot(&office),
        before,
        "a file over the limit changed the office"
    );
    office.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-004: the offices that are not empty
// ---------------------------------------------------------------------------

async fn office_with_only(kind: &str) -> Office {
    let office = Office::open().await;
    let mut client = office.client().await;
    match kind {
        "agents" => {
            client.create_agent(&office, "Solo", "claude", None).await;
        }
        "projects" => {
            let folder = office.work_path().to_owned();
            ok(
                &mut client,
                "project.create",
                json!({"name": "Solo", "folder": folder}),
            )
            .await;
        }
        "templates" => {
            save_template(
                &mut client,
                "Solo",
                "agent",
                agent_template_body(&office, "solo-{n}"),
            )
            .await;
        }
        "cards" => {
            create_card(&mut client, "solo", "", json!({})).await;
        }
        "schedules" => {
            let target = client.create_agent(&office, "Solo", "claude", None).await;
            save_schedule(
                &mut client,
                schedule_fields(
                    "Solo",
                    "Go.",
                    &target,
                    &json!({"kind": "daily", "time": "09:00"}),
                    false,
                ),
            )
            .await;
            delete_for_good(&mut client, &target).await;
        }
        "tasks" => {
            database(&office)
                .execute(
                    "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', 'Solo', 1)",
                    [],
                )
                .expect("task");
        }
        "teams" => {
            database(&office)
                .execute(
                    "INSERT INTO hierarchy_teams (id, name, name_key, project_id, lead_agent_id) \
                     VALUES (?1, 'Solo', 'solo', NULL, ?2)",
                    params![
                        kernel::AgentId::generate().to_string(),
                        kernel::AgentId::generate().to_string()
                    ],
                )
                .expect("team");
        }
        other => panic!("no office of the kind {other}"),
    }
    office
}

#[tokio::test]
async fn an_office_that_holds_one_kind_refuses_an_import_and_names_that_kind() {
    let file = bytes_of(&empty_document());
    for kind in [
        "agents",
        "projects",
        "teams",
        "templates",
        "schedules",
        "cards",
        "tasks",
    ] {
        let office = office_with_only(kind).await;
        let mut client = office.client().await;
        let before = snapshot(&office);

        let refused = preview_answer(&mut client, &file).await;

        assert_eq!(reason_of(&refused), "office_not_empty", "{kind}: {refused}");
        assert_eq!(refused["error"]["fields"]["kinds"], json!([kind]), "{kind}");
        assert_eq!(snapshot(&office), before, "{kind}: the refusal wrote");
        office.serving.stop().await;
    }
}

#[tokio::test]
async fn an_office_that_holds_only_secrets_settings_a_hold_and_actions_accepts_an_import() {
    let office = Office::open().await;
    let mut client = office.client().await;
    ok(
        &mut client,
        "secret.set",
        json!({"name": "ONLY_SECRET", "value": "only-value"}),
    )
    .await;
    client.set_setting("quiet_period_ms", "2500").await;
    ok(&mut client, "hold.set", json!({})).await;
    let folder = office.work_path().to_owned();

    let (_, result) = import_text(&mut client, &bytes_of(&small_document(&folder, &[]))).await;

    assert_eq!(result["counts"]["agents"], 3);
    assert_eq!(
        row_count(&office, "secret_secrets"),
        1,
        "the import touched a secret"
    );
    office.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-007: cancel, refuse, and a second window
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_cancel_a_second_import_and_a_second_window_leave_the_office_as_it_is() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let file = bytes_of(&small_document(office.work_path(), &[]));
    let empty = snapshot(&office);

    let (import_id, _) = preview(&mut client, &file).await;
    ok(
        &mut client,
        "office.import.cancel",
        json!({"import_id": import_id}),
    )
    .await;
    let late = client
        .ask("office.import.confirm", json!({"import_id": import_id}))
        .await;
    let upload_id = support::backup_transfer::upload(&mut client, &file).await;
    ok(
        &mut client,
        "office.import.cancel",
        json!({"upload_id": upload_id}),
    )
    .await;
    let cancelled_upload = client
        .ask("office.import.preview", json!({"upload_id": upload_id}))
        .await;

    assert_eq!(reason_of(&late), "unknown_import");
    assert_eq!(reason_of(&cancelled_upload), "unknown_upload");
    assert_eq!(snapshot(&office), empty, "a cancel wrote");

    let (import_id, _) = preview(&mut client, &file).await;
    let mut window = office.client().await;
    ok(
        &mut window,
        "project.create",
        json!({"name": "Late", "folder": office.work_path()}),
    )
    .await;
    let with_project = snapshot(&office);
    let refused = client
        .ask("office.import.confirm", json!({"import_id": import_id}))
        .await;
    assert_eq!(reason_of(&refused), "office_not_empty", "{refused}");
    assert_eq!(
        snapshot(&office),
        with_project,
        "a confirm after another window wrote"
    );
    office.serving.stop().await;

    let imported_office = Office::open().await;
    let mut second_client = imported_office.client().await;
    import_text(&mut second_client, &file).await;
    let after_import = snapshot(&imported_office);
    let second = preview_answer(&mut second_client, &file).await;
    assert_eq!(reason_of(&second), "office_not_empty", "{second}");
    assert_eq!(
        snapshot(&imported_office),
        after_import,
        "a second import wrote"
    );
    imported_office.serving.stop().await;
}

// ---------------------------------------------------------------------------
// The holds are in force right after an import, with no restart
// ---------------------------------------------------------------------------

/// The CLI of a lead: it hands its environment to the records folder and
/// stays alive, so the test holds the credential of the live session.
fn lead_cli(records: &Path) -> String {
    let folder = records.display();
    format!("env > {folder}/env.part\nmv {folder}/env.part {folder}/env\nsleep 60\n")
}

async fn session_credentials(records: &Path) -> (String, String) {
    let environment = wait_for("the session environment", || {
        fs::read_to_string(records.join("env")).ok()
    })
    .await;
    let value = |name: &str| {
        environment
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .expect(name)
            .to_owned()
    };
    (
        value("OFFICE_HARNESS_AGENT_TOKEN"),
        value("OFFICE_HARNESS_SERVER_FILE"),
    )
}

async fn agent_call(token: &str, server_file: &str, kind: &str, request: &Value) -> Value {
    let (token, server_file, kind, request) = (
        token.to_owned(),
        server_file.to_owned(),
        kind.to_owned(),
        request.to_string(),
    );
    let output = tokio::task::spawn_blocking(move || {
        Command::new(HELPER)
            .args(["agent-call", &kind, &request])
            .env("OFFICE_HARNESS_AGENT_TOKEN", token)
            .env("OFFICE_HARNESS_SERVER_FILE", server_file)
            .output()
            .expect("helper")
    })
    .await
    .expect("helper task");
    serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json")
}

#[tokio::test]
async fn an_imported_hold_refuses_an_agent_at_once_without_a_restart() {
    let office = Office::open().await;
    office
        .clis
        .add("lead-cli", &lead_cli(office.records_path()));
    office.clis.add("member-cli", "echo ready; sleep 60");
    let mut client = office.client().await;
    let mut document = small_document(office.work_path(), &[2]);
    document["agents"][1]["command"] = json!("lead-cli");
    document["agents"][2]["command"] = json!("member-cli");

    let (_, result) = import_text(&mut client, &bytes_of(&document)).await;

    assert_eq!(result["agents_held"].as_array().expect("held").len(), 1);
    let held = ok(&mut client, "hold.list", json!({})).await;
    assert_eq!(held["agents"].as_array().expect("holds").len(), 1, "{held}");
    assert_eq!(held["agents"][0]["set_by"], "user");
    let ids = agent_ids(&mut client).await;
    client.start(&ids["Member Max"]).await;
    client.start(&ids["Lead Lin"]).await;
    let (token, server_file) = session_credentials(office.records_path()).await;
    let refused = agent_call(
        &token,
        &server_file,
        "directive.send",
        &json!({"target_agent_id": ids["Member Max"], "text": "hello"}),
    )
    .await;
    let (_, message) = error_text(&refused);
    assert!(message.contains("is on hold"), "{refused}");
    office.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-010: speed and the size limit
// ---------------------------------------------------------------------------

#[tokio::test]
async fn thirty_agents_and_two_hundred_cards_export_and_import_within_the_time_limits() {
    let source = Office::open().await;
    let mut client = source.client().await;
    for index in 0..PERFORMANCE_AGENTS {
        client
            .create_agent(&source, &format!("Agent {index:02}"), "claude", None)
            .await;
    }
    for index in 0..PERFORMANCE_CARDS {
        create_card(
            &mut client,
            &format!("perf-{index:03}"),
            "A note.",
            json!({}),
        )
        .await;
    }

    let started = Instant::now();
    let (text, prepared) = export_text(&mut client).await;
    let export_time = started.elapsed();

    assert!(
        export_time < Duration::from_secs(EXPORT_SECONDS),
        "export took {export_time:?}"
    );
    assert_eq!(prepared["counts"]["cards"], PERFORMANCE_CARDS);
    let target = Office::open().await;
    let mut other = target.client().await;
    let started = Instant::now();
    let (_, result) = import_text(&mut other, text.as_bytes()).await;
    let import_time = started.elapsed();
    assert!(
        import_time < Duration::from_secs(IMPORT_SECONDS),
        "import took {import_time:?}"
    );
    assert_eq!(result["counts"]["agents"], PERFORMANCE_AGENTS);
    assert_eq!(result["counts"]["cards"], PERFORMANCE_CARDS);
    source.serving.stop().await;
    target.serving.stop().await;
}

#[tokio::test]
async fn an_office_over_the_size_limit_writes_no_file_and_names_the_limit_and_the_size() {
    let office = Office::open().await;
    let mut client = office.client().await;
    for index in 0..AGENTS_OVER_THE_LIMIT {
        client
            .create_agent(&office, &format!("Heavy {index:02}"), "claude", None)
            .await;
    }
    let ids = agent_ids(&mut client).await;
    let prompt = "p".repeat(TWO_MIB);
    let office = edit_stored(office, |connection| {
        for id in ids.values() {
            connection
                .execute(
                    "INSERT OR REPLACE INTO agent_office_additions (agent_id, additions, updated_at) \
                     VALUES (?1, ?2, 1)",
                    params![id, json!({"flags": [], "env": [], "startup_prompt": prompt}).to_string()],
                )
                .expect("additions");
        }
    })
    .await;
    let mut client = office.client().await;
    let files_before = data_folder_entries(&office);

    let refused = client.ask("office.export.prepare", json!({})).await;

    assert_eq!(reason_of(&refused), "too_large", "{refused}");
    assert_eq!(refused["error"]["fields"]["limit_bytes"], MAX_FILE_BYTES);
    let size = refused["error"]["fields"]["size_bytes"]
        .as_u64()
        .expect("size");
    assert!(size > MAX_FILE_BYTES as u64, "{refused}");
    assert_eq!(
        data_folder_entries(&office),
        files_before,
        "the refusal wrote a file"
    );
    let chunk = client
        .ask(
            "office.export.chunk",
            json!({"export_id": "export-1", "index": 0}),
        )
        .await;
    assert_eq!(reason_of(&chunk), "unknown_export", "no slot remains");
    office.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-011: links that the file does not carry
// ---------------------------------------------------------------------------

async fn lead_with_team(office: &Office, client: &mut Client, name: &str) -> String {
    let team = ok(
        client,
        "team.create",
        json!({
            "name": format!("Team {name}"),
            "lead": {"name": name, "command": "claude", "working_folder": office.work_path()},
        }),
    )
    .await;
    team["lead_agent_id"].as_str().expect("lead id").to_owned()
}

/// An office with a schedule whose target was deleted, a new-temp schedule
/// whose parent was deleted, an agent-made schedule whose maker was deleted,
/// an agent-made schedule whose target and maker were both deleted, a
/// schedule that targets a temp, and one schedule whose every link stays.
async fn office_with_lost_links() -> Office {
    let office = Office::open().await;
    let mut client = office.client().await;
    let kept = client.create_agent(&office, "Kept", "claude", None).await;
    let doomed_target = client
        .create_agent(&office, "Doomed target", "claude", None)
        .await;
    let doomed_both = client
        .create_agent(&office, "Doomed both", "claude", None)
        .await;
    let doomed_maker = client
        .create_agent(&office, "Doomed maker", "claude", None)
        .await;
    let doomed_parent = lead_with_team(&office, &mut client, "Doomed parent").await;
    let temp = ok(
        &mut client,
        "agent.create",
        json!({
            "name": "Helper",
            "command": "claude",
            "working_folder": office.work_path(),
            "temp": true,
            "objective": "Help once.",
        }),
    )
    .await["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let daily = json!({"kind": "daily", "time": "09:00"});
    for (name, target) in [
        ("Clean", &kept),
        ("Target deleted", &doomed_target),
        ("Maker deleted", &kept),
        ("Both deleted", &doomed_both),
        ("Targets a temp", &temp),
    ] {
        save_schedule(
            &mut client,
            schedule_fields(name, "Go.", target, &daily, false),
        )
        .await;
    }
    save_schedule(
        &mut client,
        json!({
            "name": "Parent deleted",
            "text": "Go.",
            "target_kind": "new_temp",
            "parent_agent_id": doomed_parent,
            "cli_command": "claude",
            "working_folder": office.work_path(),
            "own_worktree": false,
            "repeat": daily,
            "on": false,
        }),
    )
    .await;
    let office = edit_stored(office, |connection| {
        for name in ["Maker deleted", "Both deleted"] {
            connection
                .execute(
                    "UPDATE schedule_schedules SET maker_kind = 'agent', maker_agent_id = ?1, \
                     maker_name = ?2 WHERE name = ?3",
                    params![doomed_maker, "Doomed maker", name],
                )
                .expect("maker");
        }
    })
    .await;
    let mut client = office.client().await;
    for doomed in [&doomed_target, &doomed_both, &doomed_maker, &doomed_parent] {
        delete_for_good(&mut client, doomed).await;
    }
    office
}

#[tokio::test]
async fn schedules_that_lost_a_link_export_and_import_off_with_the_reason_of_the_lost_link() {
    let source = Box::pin(office_with_lost_links()).await;
    let mut client = source.client().await;

    let (text, _) = export_text(&mut client).await;

    let file = file_of(&text);
    let not_carried = text.matches("not_carried").count();
    assert!(
        not_carried >= 5,
        "{not_carried} links not carried in {text}"
    );
    let target = Office::open().await;
    let mut other = target.client().await;
    let (_, result) = import_text(&mut other, text.as_bytes()).await;
    assert_eq!(result["counts"]["schedules"], file["counts"]["schedules"]);
    let schedules = schedules_of(&mut other).await;
    let expected = [
        ("Clean", "imported"),
        ("Target deleted", "target_deleted"),
        ("Maker deleted", "maker_gone"),
        ("Both deleted", "target_deleted"),
        ("Targets a temp", "target_deleted"),
        ("Parent deleted", "parent_removed"),
    ];
    for (name, reason) in expected {
        let schedule = schedule_named(&schedules, name);
        assert_eq!(schedule["on"], false, "{name}");
        assert_eq!(schedule["off_reason"], reason, "{name}");
    }
    let maker_gone = schedule_named(&schedules, "Maker deleted");
    assert_eq!(maker_gone["maker"]["kind"], "agent");
    assert_eq!(maker_gone["maker"]["name"], "Doomed maker");
    let both: Vec<&Value> = result["links_not_carried"]["schedules"]
        .as_array()
        .expect("schedule links")
        .iter()
        .filter(|link| link["record"] == "Both deleted")
        .collect();
    assert_eq!(both.len(), 2, "the result names both lost links: {result}");
    let mut switched_without_edit = Vec::new();
    // `maker_gone` is office-off: the person switches it on without an edit
    // (0035/FR-009), so only the broken-link reasons are refused here.
    for name in [
        "Target deleted",
        "Both deleted",
        "Targets a temp",
        "Parent deleted",
    ] {
        let schedule = schedule_named(&schedules, name);
        let switched = other
            .ask(
                "schedule.switch",
                json!({"schedule_id": schedule["id"], "on": true, "expected_version": schedule["version"]}),
            )
            .await;
        if switched["ok"] == true {
            switched_without_edit.push(name);
        }
    }
    assert!(
        switched_without_edit.is_empty(),
        "these switched on without an edit: {switched_without_edit:?}"
    );
    let clean = schedule_named(&schedules, "Clean");
    let switched = other
        .ask(
            "schedule.switch",
            json!({"schedule_id": clean["id"], "on": true, "expected_version": clean["version"]}),
        )
        .await;
    assert_eq!(
        switched["ok"], true,
        "an imported schedule switches on: {switched}"
    );
    source.serving.stop().await;
    target.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-012: a permission switch that is off stays off
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_permission_switch_that_is_off_stays_off_through_ten_imports_and_exports() {
    let mut document = empty_document();
    for switch in PERMISSION_SWITCHES {
        document["settings"][switch] = json!("off");
    }
    document["settings"]["quiet_period_ms"] = json!("2500");
    let file = bytes_of(&document);
    for _ in 0..REPEATED_IMPORTS {
        let office = Office::open().await;
        let mut client = office.client().await;

        let (shown, _) = import_text(&mut client, &file).await;
        let (text, _) = export_text(&mut client).await;

        let keys: Vec<&str> = shown["settings"]
            .as_array()
            .expect("settings")
            .iter()
            .map(|setting| setting["key"].as_str().expect("key"))
            .collect();
        assert!(PERMISSION_SWITCHES.contains(&keys[0]), "{keys:?}");
        assert!(PERMISSION_SWITCHES.contains(&keys[1]), "{keys:?}");
        for switch in PERMISSION_SWITCHES {
            assert_eq!(setting_of(&mut client, switch).await, "off");
            assert_eq!(file_of(&text)["settings"][switch], "off");
        }
        office.serving.stop().await;
    }
}

// ---------------------------------------------------------------------------
// SC-015: holds, a temp card, and a temp task session
// ---------------------------------------------------------------------------

#[tokio::test]
async fn holds_come_with_their_setter_and_a_temp_card_and_session_come_without_the_link() {
    let source = Office::open().await;
    let mut client = source.client().await;
    let chief = create_ceo(&source, &mut client, "Chief").await;
    lead_with_team(&source, &mut client, "Lead").await;
    let member = client.create_agent(&source, "Member", "claude", None).await;
    // A temp ends, and leaves the office, when its CLI exits, so its CLI
    // waits: the export must still find it to name it.
    source.clis.add("helper-cli", "echo ready; sleep 60");
    let temp = ok(
        &mut client,
        "agent.create",
        json!({
            "name": "Helper",
            "command": "helper-cli",
            "working_folder": source.work_path(),
            "temp": true,
            "objective": "Help once.",
        }),
    )
    .await["id"]
        .as_str()
        .expect("id")
        .to_owned();
    create_card(&mut client, "temp-card", "", json!({"assignee_id": temp})).await;
    ok(&mut client, "hold.set", json!({"agent_id": chief})).await;
    let source = edit_stored(source, |connection| {
        connection
            .execute("INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES ('T-1', 'Task', 1700000000000)", [])
            .expect("task");
        insert_task_session(connection, &temp, "T-1", 0);
        connection
            .execute(
                "INSERT INTO hierarchy_holds (scope, set_by, reason, since) VALUES (?1, 'office', 'Loop', 1700000200000)",
                params![member],
            )
            .expect("office hold");
    })
    .await;
    let mut client = source.client().await;

    let (text, _) = export_text(&mut client).await;

    let file = file_of(&text);
    let held: Vec<(&str, &str)> = file["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .flat_map(|agent| {
            agent["holds"]
                .as_array()
                .expect("holds")
                .iter()
                .map(|hold| {
                    (
                        agent["name"].as_str().expect("name"),
                        hold["set_by"].as_str().expect("set_by"),
                    )
                })
        })
        .collect();
    assert_eq!(held.len(), 2, "{held:?}");
    assert!(
        held.contains(&("Chief", "person")) && held.contains(&("Member", "office")),
        "{held:?}"
    );
    assert_eq!(
        file["cards"][0]["assignee"],
        json!({"not_carried": "Helper"})
    );
    assert_eq!(
        file["task_sessions"][0]["agent"],
        json!({"not_carried": "Helper"})
    );
    let target = Office::open().await;
    let mut other = target.client().await;
    let (shown, result) = import_text(&mut other, text.as_bytes()).await;

    let preview_holds: Vec<&str> = shown["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .flat_map(|agent| agent["holds"].as_array().expect("holds"))
        .map(|hold| hold["set_by"].as_str().expect("set_by"))
        .collect();
    assert!(
        preview_holds.contains(&"office") && preview_holds.contains(&"person"),
        "{preview_holds:?}"
    );
    assert_eq!(result["agents_held"].as_array().expect("held").len(), 2);
    assert_eq!(result["links_not_carried"]["cards"][0]["name"], "Helper");
    assert_eq!(
        result["links_not_carried"]["task_sessions"][0]["name"],
        "Helper"
    );
    assert_eq!(row_count(&target, "agent_tasks"), 1, "the task comes in");
    assert_eq!(
        row_count(&target, "agent_task_sessions"),
        0,
        "a temp's session does not"
    );
    assert_eq!(row_count(&target, "board_cards"), 1);
    source.serving.stop().await;
    target.serving.stop().await;
}

#[tokio::test]
async fn a_restored_office_has_both_switches_off_that_the_file_does_not_carry() {
    let source = Office::open().await;
    let mut client = source.client().await;
    let chief = create_ceo(&source, &mut client, "Chief").await;
    let on = client
        .ask(
            "agent.keep_awake.set",
            json!({"agent_id": chief, "on": true}),
        )
        .await;
    assert_eq!(on["ok"], true, "{on}");
    let (text, _) = export_text(&mut client).await;
    let target = Office::open().await;
    let mut other = target.client().await;

    import_text(&mut other, text.as_bytes()).await;

    let restored = ok(&mut other, "agent.list", json!({})).await;
    let restored = restored
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["name"] == "Chief")
        .expect("the restored CEO");
    assert_eq!(restored["keep_awake"], false, "{restored}");
    let switch = json!({"key": "agents_change_structure"});
    let switch = ok(&mut other, "settings.get", switch).await;
    assert_eq!(switch["value"], "off", "{switch}");
    source.serving.stop().await;
    target.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-016: caps that the person lowered
// ---------------------------------------------------------------------------

#[tokio::test]
async fn lowered_caps_and_the_schedules_above_them_survive_an_export_and_an_import() {
    let source = Office::open().await;
    let mut client = source.client().await;
    let lead = lead_with_team(&source, &mut client, "Lead").await;
    let target = client.create_agent(&source, "Target", "claude", None).await;
    let daily = json!({"kind": "daily", "time": "09:00"});
    for number in 0..5 {
        let name = if number < 2 {
            format!("Agent made {number}")
        } else {
            format!("Own {number}")
        };
        save_schedule(
            &mut client,
            schedule_fields(&name, "Go.", &target, &daily, false),
        )
        .await;
    }
    client.set_setting("schedule_cap", "3").await;
    client.set_setting("limit_schedules_per_agent", "1").await;
    let source = edit_stored(source, |connection| {
        connection
            .execute(
                "UPDATE schedule_schedules SET maker_kind = 'agent', maker_agent_id = ?1, \
                 maker_name = 'Lead' WHERE name LIKE 'Agent made %'",
                params![lead],
            )
            .expect("makers");
    })
    .await;
    let mut client = source.client().await;
    let (text, _) = export_text(&mut client).await;

    let target = Office::open().await;
    let mut other = target.client().await;
    let (_, result) = import_text(&mut other, text.as_bytes()).await;

    assert_eq!(result["counts"]["schedules"], 5);
    assert_eq!(setting_of(&mut other, "schedule_cap").await, "3");
    assert_eq!(
        setting_of(&mut other, "limit_schedules_per_agent").await,
        "1"
    );
    let schedules = schedules_of(&mut other).await;
    assert_eq!(schedules.len(), 5, "a schedule was deleted");
    let made: Vec<&Value> = schedules
        .iter()
        .filter(|schedule| schedule["maker"]["kind"] == "agent")
        .collect();
    assert_eq!(made.len(), 2);
    assert_eq!(made[0]["maker"]["agent_id"], made[1]["maker"]["agent_id"]);
    assert!(
        schedules
            .iter()
            .all(|schedule| schedule["off_reason"] == "imported")
    );
    source.serving.stop().await;
    target.serving.stop().await;
}

// ---------------------------------------------------------------------------
// SC-017: secret placeholders
// ---------------------------------------------------------------------------

#[tokio::test]
async fn a_named_placeholder_is_refused_and_the_nameless_shapes_pass() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut named = small_document(office.work_path(), &[]);
    named["agents"][1]["startup_prompt"] = json!("use [secret ABC] now");

    let refused = preview_answer(&mut client, &bytes_of(&named)).await;

    assert_eq!(refused["ok"], false, "{refused}");
    assert!(refused["error"]["fields"]["reason"].is_string());
    not_holding(&refused.to_string(), &["ABC"]);
    let mut accepted = small_document(office.work_path(), &[]);
    accepted["agents"][1]["startup_prompt"] = json!("use [secret two words] now");
    accepted["agents"][2]["startup_prompt"] = json!("use [secret] now");
    accepted["cards"][0]["note"] = json!("see [secret two words]");
    import_text(&mut client, &bytes_of(&accepted)).await;
    let ids = agent_ids(&mut client).await;
    let lead = ok(
        &mut client,
        "agent.additions.get",
        json!({"agent_id": ids["Lead Lin"]}),
    )
    .await;
    assert_eq!(lead["startup_prompt"], "use [secret two words] now");
    office.serving.stop().await;
}

#[tokio::test]
async fn two_names_that_differ_only_by_a_placeholder_stop_the_export_before_it_writes() {
    let office = Office::open().await;
    let mut client = office.client().await;
    client
        .create_agent(&office, "w [secret A]", "claude", None)
        .await;
    client
        .create_agent(&office, "w [secret B]", "claude", None)
        .await;
    let files_before = data_folder_entries(&office);

    let refused = client.ask("office.export.prepare", json!({})).await;

    assert_eq!(reason_of(&refused), "name_collision", "{refused}");
    // The refusal shows the two names as the file would write them, so both
    // read "w [secret]": it names two records of the kind but cannot tell them
    // apart by placeholder name.
    let fields = &refused["error"]["fields"];
    assert_eq!(fields["kind"], "agents", "{refused}");
    for side in ["first", "second"] {
        assert!(
            fields[side]
                .as_str()
                .is_some_and(|name| name.starts_with("w [secret")),
            "{refused}"
        );
    }
    assert_eq!(
        data_folder_entries(&office),
        files_before,
        "the refusal wrote a file"
    );
    assert!(
        actions(&mut client, "export").await.is_empty(),
        "a refused export was recorded as done"
    );
    office.serving.stop().await;
}

/// Deletes an agent for good as the person does since 0044: the archive
/// first, then the permanent delete from the archive.
async fn delete_for_good(client: &mut Client, agent_id: &str) {
    let archived = client.archive(agent_id).await;
    assert_eq!(archived["ok"], true, "agent.archive: {archived}");
    ok(client, "agent.delete", json!({"agent_id": agent_id})).await;
}
