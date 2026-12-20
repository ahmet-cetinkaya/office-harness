// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{SettingKey, Settings};
use office_harnessd::bootstrap::{self, Services};
use office_harnessd::config::Config;
use support::{agent_named, config_in};
#[cfg(unix)]
use {
    serde_json::json,
    std::time::{Duration, Instant},
    support::fake_cli::FakeClis,
    support::server_process::{connect, spawn_server, wait_until_started},
};

/// The rows of every table of the database, by table name.
fn row_counts(database: &std::path::Path) -> std::collections::BTreeMap<String, i64> {
    let connection = rusqlite::Connection::open(database).expect("database");
    let mut tables = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
        .expect("tables");
    let names: Vec<String> = tables
        .query_map([], |row| row.get(0))
        .expect("names")
        .map(|name| name.expect("name"))
        .collect();
    names
        .into_iter()
        .map(|name| {
            let count = connection
                .query_row(&format!("SELECT COUNT(*) FROM \"{name}\""), [], |row| {
                    row.get(0)
                })
                .expect("count");
            (name, count)
        })
        .collect()
}

fn copy_folder(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).expect("folder");
    for entry in std::fs::read_dir(from).expect("entries") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("type").is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copy");
        }
    }
}

/// An office as an older version kept it: 5 agents, 3 projects, 2 secrets,
/// and 2 stored outputs, every private file beside `server.json`.
fn seed_office_in_the_old_layout(config: &Config, work: &tempfile::TempDir) {
    let services = start_server_state(config);
    for name in ["Ana", "Bo", "Cy", "Di", "Ed"] {
        services
            .agents
            .insert(&agent_named(services.machine.id, name))
            .expect("agent");
    }
    for name in ["Alpha", "Beta", "Gamma"] {
        let project = agent_domain::entities::Project::new(
            agent_domain::value_objects::ProjectId::generate(),
            agent_domain::value_objects::DisplayName::parse("name", name).expect("name"),
            work.path().join(name),
        )
        .expect("project");
        services.projects.insert(&project).expect("project");
    }
    for name in ["FIRST_KEY", "SECOND_KEY"] {
        services
            .secret
            .service
            .save(
                secret_domain::SecretName::parse(name).expect("name"),
                &secret_domain::SecretValue::parse("a value of the test".to_owned())
                    .expect("value"),
            )
            .expect("secret");
    }
    std::fs::create_dir_all(config.output_folder_path()).expect("output");
    for name in ["one.out", "two.out"] {
        std::fs::write(config.output_folder_path().join(name), "out").expect("output");
    }
}

fn start_server_state(config: &Config) -> Services {
    let log = bootstrap::open_log(config).expect("log");
    bootstrap::start(config, &log).expect("start")
}

#[test]
fn definitions_and_settings_survive_a_restart() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let first = start_server_state(&config);
    let agent = agent_named(first.machine.id, "Ana");
    first.agents.insert(&agent).expect("agent");
    let mut settings = Settings::default();
    settings
        .set_from_text(SettingKey::StopGraceMs, "2500")
        .expect("setting");
    first.settings.save(&settings).expect("settings");
    drop(first);

    let second = start_server_state(&config);

    assert_eq!(second.agents.list().expect("agents"), [agent]);
    assert_eq!(second.settings.load().expect("settings"), settings);
}

#[test]
fn running_agents_become_interrupted_at_start_and_none_starts_by_itself() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let first = start_server_state(&config);
    let agent = agent_named(first.machine.id, "Ana");
    first.agents.insert(&agent).expect("agent");
    first
        .agents
        .update_status(agent.id, AgentStatus::Working)
        .expect("status");
    drop(first);

    let second = start_server_state(&config);

    let status = second
        .agents
        .find(agent.id)
        .expect("find")
        .expect("exists")
        .status;
    assert_eq!(status, AgentStatus::Interrupted);
}

#[cfg(unix)]
#[test]
fn the_data_folder_and_its_files_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    drop(start_server_state(&config));

    let mode = |path: &std::path::Path| {
        std::fs::metadata(path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777
    };
    assert_eq!(mode(&config.data_folder), 0o700);
    assert_eq!(mode(&config.private_folder_path()), 0o700);
    assert_eq!(mode(&config.hooks_folder_path()), 0o700);
    assert_eq!(mode(&config.bin_folder_path()), 0o700);
    assert_eq!(mode(&config.database_path()), 0o600);
    assert_eq!(mode(&config.log_path()), 0o600);
    assert_eq!(mode(&config.token_path()), 0o600);
}

#[test]
fn a_new_folder_keeps_the_private_files_in_the_private_folder() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    drop(start_server_state(&config));

    let beside_the_server_file: Vec<_> = ["office.db", "token", "server.log", "output"]
        .iter()
        .filter(|name| config.data_folder.join(name).exists())
        .collect();
    assert!(
        beside_the_server_file.is_empty(),
        "{beside_the_server_file:?}"
    );
    assert!(config.private_folder_path().join("office.db").is_file());
    assert!(config.private_folder_path().join("token").is_file());
    assert!(config.private_folder_path().join("server.log").is_file());
}

/// Writes the place columns by hand, as an office saved before 0002 A5 was
/// fixed holds them: a role and no parent.
fn place_by_hand(config: &Config, agent: &agent_domain::entities::Agent, role: &str) {
    let connection = rusqlite::Connection::open(config.database_path()).expect("database");
    connection
        .execute(
            "UPDATE agent_agents SET role = ?1, parent_agent_id = NULL WHERE id = ?2",
            rusqlite::params![role, agent.id.as_uuid_text()],
        )
        .expect("place");
}

fn parent_of(config: &Config, agent: &agent_domain::entities::Agent) -> Option<String> {
    let connection = rusqlite::Connection::open(config.database_path()).expect("database");
    connection
        .query_row(
            "SELECT parent_agent_id FROM agent_agents WHERE id = ?1",
            rusqlite::params![agent.id.as_uuid_text()],
            |row| row.get(0),
        )
        .expect("agent row")
}

/// 0002 A5 for an office saved before the fix: at the next start the leads
/// that have no parent move under the only CEO, and a second start changes
/// nothing more.
#[test]
fn a_ceo_and_parentless_leads_from_before_the_fix_are_repaired_at_start() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let first = start_server_state(&config);
    let ceo = agent_named(first.machine.id, "Cy");
    let lead = agent_named(first.machine.id, "Lea");
    first.agents.insert(&ceo).expect("CEO");
    first.agents.insert(&lead).expect("lead");
    drop(first);
    place_by_hand(&config, &ceo, "ceo");
    place_by_hand(&config, &lead, "lead");

    drop(start_server_state(&config));
    assert_eq!(parent_of(&config, &lead), Some(ceo.id.as_uuid_text()));
    drop(start_server_state(&config));

    assert_eq!(parent_of(&config, &lead), Some(ceo.id.as_uuid_text()));
    assert_eq!(parent_of(&config, &ceo), None);
}

/// The repair needs exactly one CEO: with two (a hand-edited office), no
/// lead is moved, because the right parent is unknown.
#[test]
fn the_start_repair_moves_no_lead_when_two_ceos_exist() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let first = start_server_state(&config);
    let agents: Vec<_> = ["Cy", "Cal", "Lea"]
        .into_iter()
        .map(|name| agent_named(first.machine.id, name))
        .collect();
    for agent in &agents {
        first.agents.insert(agent).expect("agent");
    }
    drop(first);
    place_by_hand(&config, &agents[0], "ceo");
    place_by_hand(&config, &agents[1], "ceo");
    place_by_hand(&config, &agents[2], "lead");

    drop(start_server_state(&config));

    assert_eq!(parent_of(&config, &agents[2]), None);
}

#[test]
fn the_office_connection_zeroes_freed_content() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    std::fs::create_dir_all(config.database_path().parent().expect("data folder"))
        .expect("data folder");

    let connection = bootstrap::open_database(&config.database_path()).expect("database");

    let secure_delete: i64 = connection
        .query_row("PRAGMA secure_delete", [], |row| row.get(0))
        .expect("pragma");
    assert_eq!(secure_delete, 1);
}

/// 0001 SC-004 up to the server: the start after a machine restart and login
/// is a start on the old data folder. Whether the login starts the server at
/// all stays a check on a real machine.
#[cfg(unix)]
const READY_LIMIT: Duration = Duration::from_secs(60);
#[cfg(unix)]
const SAVED_OUTPUT: &str = "saved-output-marker";
#[cfg(unix)]
const SNAPSHOT_HEADER_BYTES: usize = 17;
#[cfg(unix)]
const SETTING_KEY: &str = "stop_grace_ms";
#[cfg(unix)]
const SETTING_VALUE: &str = "2500";

#[cfg(unix)]
#[tokio::test]
async fn a_server_started_on_an_office_folder_answers_an_authenticated_client_within_a_minute_with_all_data()
 {
    let folder = tempfile::tempdir().expect("folder");
    let work_folder = tempfile::tempdir().expect("work folder");
    let config = config_in(&folder);
    let clis = FakeClis::new();
    let _ = clis.login_setup();
    clis.add("member-cli", &format!("echo {SAVED_OUTPUT}"));
    let first_server = spawn_server(&config, &clis);
    wait_until_started(&config, 1).await;
    let mut first_client = connect(&config).await;
    let created = first_client
        .ask(
            "agent.create",
            json!({"name": "Ana", "command": "member-cli", "working_folder": work_folder.path()}),
        )
        .await;
    let agent = created["result"]["id"].as_str().expect("id").to_owned();
    first_client.start(&agent).await;
    first_client.wait_for_status(&agent, "exited").await;
    first_client.set_setting(SETTING_KEY, SETTING_VALUE).await;
    // A kill leaves the old `server.json` behind, as a machine restart does.
    drop(first_client);
    drop(first_server);

    let started_at = Instant::now();
    let _second_server = spawn_server(&config, &clis);
    wait_until_started(&config, 2).await;
    let mut client = connect(&config).await;
    let listed = client.ask("agent.list", json!({})).await;
    let ready_after = started_at.elapsed();

    assert_eq!(listed["ok"], true, "{listed}");
    assert!(
        ready_after < READY_LIMIT,
        "ready after {ready_after:?}, the limit is {READY_LIMIT:?}"
    );
    let names: Vec<&str> = listed["result"]
        .as_array()
        .expect("agents")
        .iter()
        .filter_map(|listed_agent| listed_agent["name"].as_str())
        .collect();
    assert_eq!(names, ["Ana"]);
    let stored = client
        .ask("settings.get", json!({"key": SETTING_KEY}))
        .await;
    assert_eq!(stored["result"]["value"], SETTING_VALUE, "{stored}");
    let attached = client
        .ask(
            "terminal.attach",
            json!({"agent_id": agent, "cols": 80, "rows": 24}),
        )
        .await;
    assert_eq!(attached["ok"], true, "{attached}");
    let frame = client.wire.receive_binary().await;
    let output = String::from_utf8_lossy(&frame[SNAPSHOT_HEADER_BYTES..]).into_owned();
    assert!(output.contains(SAVED_OUTPUT), "{output}");
}

#[test]
fn an_office_in_the_old_layout_moves_whole_and_keeps_its_token_and_records() {
    let seeded = tempfile::tempdir().expect("seeded");
    let folder = tempfile::tempdir().expect("folder");
    let work = tempfile::tempdir().expect("work");
    let seed = Config {
        layout: office_harnessd::config::Layout::Legacy,
        ..config_in(&seeded)
    };
    seed_office_in_the_old_layout(&seed, &work);
    // The threads of the seeding start keep the database open, which no
    // older server does while this one holds the lock; a copy of the files
    // is the office as such a server left it.
    copy_folder(&seed.data_folder, &folder.path().join("office"));
    let old = Config {
        layout: office_harnessd::config::Layout::Legacy,
        ..config_in(&folder)
    };
    let token = std::fs::read_to_string(old.token_path()).expect("token");
    let counts = row_counts(&old.database_path());
    let config = config_in(&folder);

    let moved = bootstrap::move_private_files(&config).expect("moved");
    let services = start_server_state(&config);

    assert!(
        matches!(moved, bootstrap::MoveOutcome::Moved(_)),
        "{moved:?}"
    );
    assert_eq!(
        std::fs::read_to_string(config.token_path()).expect("token"),
        token
    );
    drop(services);
    assert_eq!(row_counts(&config.database_path()), counts);
    assert_eq!(counts["agent_agents"], 5);
    let outputs = std::fs::read_dir(config.output_folder_path())
        .expect("outputs")
        .count();
    assert_eq!(outputs, 2);
    let left = [
        "office.db",
        "office.db-wal",
        "office.db-shm",
        "token",
        "secrets.key",
    ]
    .iter()
    .chain(&["secret-office-id", "server.log", "output"])
    .filter(|name| folder.path().join("office").join(name).exists())
    .count();
    assert_eq!(left, 0);
    let note =
        std::fs::read_to_string(folder.path().join("office").join(bootstrap::MOVE_NOTE_FILE))
            .expect("note");
    assert!(!note.contains(token.trim()));
    assert_eq!(
        bootstrap::move_private_files(&config).expect("second start"),
        bootstrap::MoveOutcome::NothingToMove
    );
}
