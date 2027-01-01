// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::{AgentRepository, MachineRepository, SharedConnection};
use office_harnessd::bootstrap::{
    ALREADY_RUNNING_EXIT_CODE, LEDGERS, UPGRADE_COPIES_FOLDER, migrate_all, open_database,
    prepare_folders,
};
use office_harnessd::config::Config;
use rusqlite::Connection;
use support::{agent_named, config_in};
use wire::{OFFICE_NOT_COPIED_EXIT_CODE, OFFICE_NOT_UPGRADED_EXIT_CODE};

const STARTED_LINE: &str = "server started";
const ALREADY_RUNNING_LINE: &str = "another server already runs";
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// A running server process that is killed when the test ends.
struct RunningServer(Child);

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn spawn_server(config: &Config) -> Child {
    Command::new(env!("CARGO_BIN_EXE_office-harnessd"))
        .arg("--data-folder")
        .arg(&config.data_folder)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn server")
}

fn log_text(config: &Config) -> String {
    std::fs::read_to_string(config.log_path()).unwrap_or_default()
}

fn count_lines_containing(text: &str, needle: &str) -> usize {
    text.lines().filter(|line| line.contains(needle)).count()
}

fn wait_for_started_lines(config: &Config, expected: usize) {
    let deadline = Instant::now() + STARTUP_TIMEOUT;
    while count_lines_containing(&log_text(config), STARTED_LINE) < expected {
        assert!(
            Instant::now() < deadline,
            "server did not start: {}",
            log_text(config)
        );
        sleep(POLL_INTERVAL);
    }
}

fn open_agents(database: &Path) -> (MachineRepository, AgentRepository) {
    let connection = SharedConnection::new(Connection::open(database).expect("open database"));
    (
        MachineRepository::new(connection.clone()),
        AgentRepository::new(connection),
    )
}

#[test]
fn a_second_server_exits_with_a_log_line_and_the_first_keeps_running() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let mut first = RunningServer(spawn_server(&config));
    wait_for_started_lines(&config, 1);

    let second = spawn_server(&config)
        .wait_with_output()
        .expect("second server");

    assert_eq!(
        second.status.code(),
        Some(i32::from(ALREADY_RUNNING_EXIT_CODE))
    );
    assert!(String::from_utf8_lossy(&second.stderr).contains(ALREADY_RUNNING_LINE));
    assert!(log_text(&config).contains(ALREADY_RUNNING_LINE));
    assert!(
        first.0.try_wait().expect("poll first").is_none(),
        "the first server stopped"
    );
}

#[test]
fn after_an_unclean_stop_running_agents_become_interrupted_and_none_starts() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let mut first = RunningServer(spawn_server(&config));
    wait_for_started_lines(&config, 1);
    let (machines, agents) = open_agents(&config.database_path());
    let agent = agent_named(machines.ensure_local("ignored").expect("machine").id, "Ana");
    agents.insert(&agent).expect("agent");
    agents
        .update_status(agent.id, AgentStatus::Working)
        .expect("working");

    first
        .0
        .kill()
        .expect("kill the first server without a clean stop");
    first.0.wait().expect("reap");
    let _second = RunningServer(spawn_server(&config));
    wait_for_started_lines(&config, 2);

    let status = agents.find(agent.id).expect("find").expect("exists").status;
    assert_eq!(status, AgentStatus::Interrupted);
}

/// An office as an older version kept it, every private file beside
/// `server.json`: a server makes the office and is killed, and its files,
/// the write log of the database included, go back to the old place.
fn office_in_the_old_layout(folder: &tempfile::TempDir) -> Config {
    let config = config_in(folder);
    let server = RunningServer(spawn_server(&config));
    wait_for_started_lines(&config, 1);
    drop(server);
    for entry in std::fs::read_dir(config.private_folder_path()).expect("private folder") {
        let name = entry.expect("entry").file_name();
        std::fs::rename(
            config.private_folder_path().join(&name),
            config.data_folder.join(&name),
        )
        .expect("old place");
    }
    std::fs::remove_dir(config.private_folder_path()).expect("no private folder");
    Config {
        layout: office_harnessd::config::Layout::Legacy,
        ..config
    }
}

#[test]
fn a_server_holding_the_lock_refuses_the_start_and_nothing_moves() {
    let folder = tempfile::tempdir().expect("folder");
    let old = office_in_the_old_layout(&folder);
    let _older_server = office_harnessd::bootstrap::acquire_single_instance(&old).expect("lock");

    let second = spawn_server(&old)
        .wait_with_output()
        .expect("second server");

    assert_eq!(
        second.status.code(),
        Some(i32::from(ALREADY_RUNNING_EXIT_CODE))
    );
    assert!(old.token_path().is_file());
    assert!(old.database_path().is_file());
    assert!(!old.private_folder_path().join("token").exists());
}

#[test]
fn a_refused_start_after_a_move_that_did_not_finish_leaves_the_move_for_the_next_start() {
    let folder = tempfile::tempdir().expect("folder");
    let old = office_in_the_old_layout(&folder);
    // What a move that undid itself leaves behind.
    private_fs::create_private_dir_all(&old.private_folder_path()).expect("private folder");
    let older_server = office_harnessd::bootstrap::acquire_single_instance(&old).expect("lock");

    let refused = spawn_server(&old)
        .wait_with_output()
        .expect("refused server");
    drop(older_server);

    assert_eq!(
        refused.status.code(),
        Some(i32::from(ALREADY_RUNNING_EXIT_CODE))
    );
    assert!(!old.private_folder_path().join("server.log").exists());
    let config = Config::at(old.data_folder.clone());
    let _server = RunningServer(spawn_server(&config));
    // The log that the first server wrote moved with the files and holds one line.
    wait_for_started_lines(&config, 2);
    assert!(!old.token_path().exists());
    assert!(config.token_path().is_file());
    assert!(log_text(&config).contains(ALREADY_RUNNING_LINE));
    assert!(log_text(&config).contains("the private files moved into the private folder"));
}

#[test]
fn after_the_move_a_server_of_an_older_version_is_refused_by_the_same_lock() {
    let folder = tempfile::tempdir().expect("folder");
    let old = office_in_the_old_layout(&folder);
    let config = config_in(&folder);
    let _server = RunningServer(spawn_server(&config));
    wait_for_started_lines(&config, 2);

    let older = office_harnessd::bootstrap::acquire_single_instance(&old);

    assert!(older.is_err(), "the lock was free");
    assert!(config.token_path().is_file());
    assert!(!old.token_path().exists());
    assert!(log_text(&config).contains("the private files moved into the private folder"));
}

/// An office whose agent module is at `version`, as an older server left it.
fn older_office(config: &Config, version: usize) -> Connection {
    prepare_folders(config).expect("folders");
    let mut connection = open_database(&config.database_path()).expect("database");
    let mut older = LEDGERS;
    older[0].scripts = &older[0].scripts[..version];
    migrate_all(&mut connection, &older).expect("an older office");
    connection
}

/// Runs a server that must refuse its office, and returns its exit code.
fn refused_start(config: &Config) -> Option<i32> {
    let refused = spawn_server(config).wait_with_output().expect("server");
    assert!(
        !config.data_folder.join(wire::SERVER_FILE_NAME).exists(),
        "a client could connect"
    );
    let log = log_text(config);
    for part in ["Nothing was changed", "used before", UPGRADE_COPIES_FOLDER] {
        assert!(log.contains(part), "{part}: {log}");
    }
    refused.status.code()
}

#[test]
fn a_server_that_cannot_copy_an_older_office_ends_with_its_own_code_and_then_upgrades() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    drop(older_office(&config, LEDGERS[0].scripts.len() - 1));
    let copies = config.private_folder_path().join(UPGRADE_COPIES_FOLDER);
    std::fs::write(&copies, b"a file stands in the way").expect("file");

    assert_eq!(
        refused_start(&config),
        Some(i32::from(OFFICE_NOT_COPIED_EXIT_CODE))
    );

    std::fs::remove_file(&copies).expect("remove");
    let _server = RunningServer(spawn_server(&config));
    wait_for_started_lines(&config, 1);
    assert_eq!(std::fs::read_dir(&copies).expect("copies").count(), 1);
}

/// Two names that differ only by case stop the check before version 4 of the
/// agent module.
#[test]
fn a_server_whose_upgrade_fails_ends_with_its_own_code() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let office = older_office(&config, 3);
    office
        .execute_batch(
            "INSERT INTO agent_projects (id, name, name_key, folder) VALUES
                 ('p1', 'Alpha', 'Alpha', '/a'), ('p2', 'alpha', 'alpha', '/b');",
        )
        .expect("names of an older office");
    drop(office);

    assert_eq!(
        refused_start(&config),
        Some(i32::from(OFFICE_NOT_UPGRADED_EXIT_CODE))
    );
}
