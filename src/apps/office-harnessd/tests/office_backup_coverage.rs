// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The coverage check of the office backup (0061 SC-009): every table, column,
//! setting key, and data-folder entry that a start of the server makes is
//! `Carried` or `NotCarried` with a reason in the manifest, and the manifest
//! names nothing that does not exist. The comparison is a pure function, so a
//! test can inject each kind of gap and see it fail.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use agent_domain::value_objects::SettingKey;
use office_harnessd::bootstrap::migrate_all;
use office_harnessd::bridges::backup_rules::coverage::{
    DATA_FOLDER, SETTINGS, TABLES, TableCoverage, carried_lines,
};
use rusqlite::Connection;
use support::fake_cli::FakeClis;
use support::scratch_office::ScratchOffice;
use support::server_process::wait_until_started;

/// The table names, and for each the column names, of a database. SQLite's
/// own bookkeeping tables are not stored data.
type Schema = BTreeMap<String, BTreeSet<String>>;

fn migrated_schema() -> Schema {
    let mut connection = Connection::open_in_memory().expect("database");
    migrate_all(&mut connection).expect("every migration runs");
    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .expect("prepare")
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    tables
        .into_iter()
        .map(|table| {
            let columns = connection
                .prepare(&format!("PRAGMA table_info({table})"))
                .expect("prepare")
                .query_map([], |row| row.get::<_, String>(1))
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("rows");
            (table, columns)
        })
        .collect()
}

fn listed(items: &[(&str, impl Sized)]) -> BTreeSet<String> {
    items.iter().map(|(name, _)| (*name).to_owned()).collect()
}

fn names_in_neither_list(
    kind: &str,
    actual: &BTreeSet<String>,
    rules: &BTreeSet<String>,
) -> Vec<String> {
    let missing = actual
        .difference(rules)
        .map(|name| format!("{kind} {name} is in neither list"));
    let stale = rules
        .difference(actual)
        .map(|name| format!("{kind} {name} is listed but does not exist"));
    missing.chain(stale).collect()
}

/// Every gap between a database and the table rules.
fn schema_gaps(actual: &Schema, rules: &[(&str, TableCoverage)]) -> Vec<String> {
    let actual_tables: BTreeSet<String> = actual.keys().cloned().collect();
    let mut gaps = names_in_neither_list("table", &actual_tables, &listed(rules));
    for (table, coverage) in rules {
        let TableCoverage::Columns(columns) = coverage else {
            continue;
        };
        let Some(actual_columns) = actual.get(*table) else {
            continue;
        };
        gaps.extend(names_in_neither_list(
            &format!("column of {table}:"),
            actual_columns,
            &listed(columns),
        ));
    }
    gaps
}

fn setting_gaps(actual: &BTreeSet<String>, rules: &[(&str, impl Sized)]) -> Vec<String> {
    names_in_neither_list("setting", actual, &listed(rules))
}

/// An entry that a start made and no rule lists. A rule for an entry that only
/// a later action makes (a worktree, a hook file) is allowed.
fn entry_gaps(actual: &BTreeSet<String>, rules: &[(&str, impl Sized)]) -> Vec<String> {
    let rules = listed(rules);
    actual
        .difference(&rules)
        .map(|name| format!("data folder entry {name} is in neither list"))
        .collect()
}

fn setting_names() -> BTreeSet<String> {
    SettingKey::ALL
        .iter()
        .map(|key| key.as_str().to_owned())
        .collect()
}

#[test]
fn every_table_and_column_of_the_migrated_database_is_in_the_manifest() {
    let gaps = schema_gaps(&migrated_schema(), TABLES);

    assert!(gaps.is_empty(), "{gaps:#?}");
}

#[test]
fn every_setting_key_is_in_the_manifest() {
    let gaps = setting_gaps(&setting_names(), SETTINGS);

    assert!(gaps.is_empty(), "{gaps:#?}");
}

#[test]
fn a_table_in_neither_list_fails() {
    let mut schema = migrated_schema();
    schema.insert("extra_table".to_owned(), BTreeSet::from(["id".to_owned()]));

    let gaps = schema_gaps(&schema, TABLES);

    assert_eq!(gaps, ["table extra_table is in neither list"]);
}

#[test]
fn a_column_in_neither_list_fails() {
    let mut schema = migrated_schema();
    schema
        .get_mut("agent_agents")
        .expect("the agent table")
        .insert("extra_column".to_owned());

    let gaps = schema_gaps(&schema, TABLES);

    assert_eq!(
        gaps,
        ["column of agent_agents: extra_column is in neither list"]
    );
}

#[test]
fn a_manifest_line_with_no_table_fails() {
    let mut schema = migrated_schema();
    schema.remove("board_cards");

    let gaps = schema_gaps(&schema, TABLES);

    assert_eq!(gaps, ["table board_cards is listed but does not exist"]);
}

#[test]
fn a_setting_key_in_neither_list_fails() {
    let mut keys = setting_names();
    keys.insert("extra_key".to_owned());

    let gaps = setting_gaps(&keys, SETTINGS);

    assert_eq!(gaps, ["setting extra_key is in neither list"]);
}

#[test]
fn a_data_folder_entry_in_neither_list_fails() {
    let mut entries: BTreeSet<String> = listed(DATA_FOLDER);
    entries.insert("extra-entry".to_owned());

    let gaps = entry_gaps(&entries, DATA_FOLDER);

    assert_eq!(gaps, ["data folder entry extra-entry is in neither list"]);
}

#[test]
fn the_carried_lines_are_sorted_and_name_columns_and_settings() {
    let lines = carried_lines();

    assert!(lines.is_sorted(), "the lines are in order");
    assert!(lines.contains(&"column agent_agents.name".to_owned()));
    assert!(lines.contains(&"setting temp_cap".to_owned()));
    assert!(!lines.contains(&"setting last_view".to_owned()));
}

#[tokio::test]
async fn every_entry_of_a_started_servers_data_folder_is_in_the_manifest() {
    let scratch = ScratchOffice::new();
    let clis = FakeClis::new();
    let _server = scratch.spawn_server(&clis);
    wait_until_started(&scratch.config(), 1).await;

    let entries: BTreeSet<String> = fs::read_dir(scratch.config().data_folder)
        .expect("the data folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let gaps = entry_gaps(&entries, DATA_FOLDER);

    assert!(gaps.is_empty(), "{gaps:#?}");
}

#[test]
fn the_carried_lines_equal_the_snapshot_of_format_version_one() {
    let snapshot = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../modules/backup/domain/tests/fixtures/carried-v1.txt"
    ))
    .expect("the snapshot of version 1");

    assert_eq!(carried_lines(), snapshot.lines().collect::<Vec<_>>());
}
