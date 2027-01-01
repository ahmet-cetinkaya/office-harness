// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::fs;
use std::path::{Path, PathBuf};

use kernel::Timestamp;
use tempfile::TempDir;

use super::*;
use crate::bootstrap::{UPGRADE_COPIES_FOLDER, open_database, open_log, run_migrations};
use crate::config::Layout;

const SECOND: i64 = 1_000;
/// 2027-02-14 09:15:00 UTC.
const START: i64 = 1_802_596_500_000;
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Version `n` of the first module is its first `n` scripts.
const SCRIPTS: [&str; 5] = [
    "CREATE TABLE one_rows (text TEXT NOT NULL); CREATE INDEX one_index ON one_rows (text);",
    "CREATE TABLE one_second (text TEXT);",
    "CREATE TABLE one_third (text TEXT);",
    "CREATE TABLE one_fourth (text TEXT);",
    "CREATE TABLE one_fifth (text TEXT);",
];
const OTHER: [&str; 2] = [
    "CREATE TABLE two_rows (text TEXT);",
    "ALTER TABLE two_rows ADD COLUMN more TEXT;",
];
const BROKEN: [&str; 2] = [
    OTHER[0],
    "DROP TABLE two_rows; INSERT INTO nowhere VALUES (1);",
];

const fn module(table: &'static str, scripts: &'static [&'static str]) -> Ledger {
    Ledger {
        table,
        scripts,
        checks: &[],
    }
}

fn first_at(version: usize) -> Ledger {
    module("one_version", &SCRIPTS[..version])
}

fn other_at(version: usize) -> Ledger {
    module("two_version", &OTHER[..version])
}

const BROKEN_OTHER: Ledger = module("two_version", &BROKEN);

struct Office {
    _root: TempDir,
    config: Config,
    log: ServerLog,
}

impl Office {
    /// An office at version 1 of both modules, with 10 rows in the database
    /// file and 10 more that stand only in the write log.
    fn with_rows() -> (Self, Connection) {
        let root = tempfile::tempdir().expect("root");
        let config = Config::at(root.path().join("office"));
        let log = open_log(&config).expect("log");
        let office = Self {
            _root: root,
            config,
            log,
        };
        let mut connection = office.open();
        migrate_all(&mut connection, &[first_at(1), other_at(1)]).expect("version 1");
        add_rows(&connection, 10);
        checkpoint(&connection);
        connection
            .pragma_update(None, "wal_autocheckpoint", 0)
            .expect("no checkpoint");
        add_rows(&connection, 10);
        (office, connection)
    }

    fn open(&self) -> Connection {
        open_database(&self.config.database_path()).expect("database")
    }

    fn upgrade_at(
        &self,
        connection: &mut Connection,
        ledgers: &[Ledger],
        at: i64,
    ) -> Result<(), StartupError> {
        let place = CopyPlace::of(&self.config, Timestamp::from_unix_millis(at));
        upgrade_office(connection, ledgers, &place, &self.log)
    }

    fn folder(&self) -> PathBuf {
        self.config
            .private_folder_path()
            .join(UPGRADE_COPIES_FOLDER)
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.folder())
            .expect("copies")
            .map(|entry| {
                let name = entry.expect("entry").file_name();
                name.to_string_lossy().into_owned()
            })
            .collect();
        names.sort();
        names
    }

    fn place_file(&self, name: &str, content: &[u8]) {
        private_fs::create_private_dir_all(&self.folder()).expect("folder");
        fs::write(self.folder().join(name), content).expect("file");
    }

    /// A copy with the modules at these versions, under the name of a try.
    fn place_try(&self, time: &str, ledgers: &[Ledger]) {
        let name = format!("{time}-before-0.2.0.try.db");
        self.place_file(&name, b"");
        let mut copy = Connection::open(self.folder().join(name)).expect("copy");
        migrate_all(&mut copy, ledgers).expect("scripts");
    }
}

fn add_rows(connection: &Connection, count: usize) {
    for number in 0..count {
        connection
            .execute(
                "INSERT INTO one_rows (text) VALUES (?1)",
                [format!("row {number} {}", "x".repeat(200))],
            )
            .expect("row");
    }
}

fn checkpoint(connection: &Connection) {
    connection
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .expect("checkpoint");
}

fn rows_of(connection: &Connection) -> Vec<String> {
    connection
        .prepare("SELECT text FROM one_rows ORDER BY rowid")
        .expect("prepare")
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

fn schema_of(connection: &Connection) -> Vec<(String, String)> {
    connection
        .prepare("SELECT name, sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
        .expect("prepare")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("schema")
}

fn reason_of(outcome: Result<(), StartupError>) -> String {
    match outcome {
        Err(StartupError::CopyBeforeUpgrade { reason, .. }) => reason,
        other => format!("not a failed copy: {other:?}"),
    }
}

fn finished(time: &str) -> String {
    format!("{time}-before-{VERSION}.db")
}

#[test]
fn the_copy_holds_every_row_also_those_of_the_write_log() {
    let (office, mut connection) = Office::with_rows();
    let before = (schema_of(&connection), rows_of(&connection));

    office
        .upgrade_at(&mut connection, &[first_at(2), other_at(2)], START)
        .expect("upgraded");

    assert_eq!(office.names(), [finished("20270214T091500Z")]);
    let copy = Connection::open(office.folder().join(&office.names()[0])).expect("copy");
    assert_eq!((schema_of(&copy), rows_of(&copy)), before);
    assert_eq!(before.1.len(), 20);
    assert_eq!(rows_of(&connection), before.1);
    assert_eq!(
        look_at_office(&connection, &[first_at(2), other_at(2)]).expect("look"),
        OfficeState::Current
    );
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_copies() {
    use std::os::unix::fs::PermissionsExt;

    let (office, mut connection) = Office::with_rows();
    office
        .upgrade_at(&mut connection, &[first_at(2), other_at(1)], START)
        .expect("upgraded");

    let mode = |path: &Path| fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
    assert_eq!(mode(&office.folder()), 0o700);
    assert_eq!(mode(&office.folder().join(&office.names()[0])), 0o600);
}

#[test]
fn a_new_office_and_an_office_with_nothing_to_change_get_no_copy() {
    let (office, mut connection) = Office::with_rows();
    office
        .upgrade_at(&mut connection, &[first_at(1), other_at(1)], START)
        .expect("nothing to do");
    assert!(!office.folder().exists());

    let mut empty = Connection::open_in_memory().expect("database");
    office
        .upgrade_at(&mut empty, &[first_at(5), other_at(2)], START)
        .expect("new office");
    assert!(!office.folder().exists());
}

#[test]
fn a_later_module_that_is_too_new_refuses_before_anything_is_written() {
    let (office, mut connection) = Office::with_rows();
    migrate_all(&mut connection, &[other_at(2)]).expect("a newer module");
    let before = schema_of(&connection);

    let refused = office.upgrade_at(&mut connection, &[first_at(2), other_at(1)], START);

    assert!(matches!(refused, Err(StartupError::DatabaseTooNew { .. })));
    assert_eq!(schema_of(&connection), before);
    assert!(!office.folder().exists());
}

#[test]
fn a_change_that_fails_takes_every_change_back_and_keeps_the_copy() {
    let (office, mut connection) = Office::with_rows();
    let before = (schema_of(&connection), rows_of(&connection));

    let failed = office.upgrade_at(&mut connection, &[first_at(3), BROKEN_OTHER], START);

    let error = failed.expect_err("a broken script");
    assert_eq!(error.exit_code(), wire::OFFICE_NOT_UPGRADED_EXIT_CODE);
    let text = error.to_string();
    for part in [
        "nowhere",
        "Nothing was changed",
        "used before",
        UPGRADE_COPIES_FOLDER,
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert_eq!((schema_of(&connection), rows_of(&connection)), before);
    assert_eq!(
        look_at_office(&connection, &[first_at(1), other_at(1)]).expect("the version before"),
        OfficeState::Current
    );
    assert_eq!(
        office.names(),
        [format!("20270214T091500Z-before-{VERSION}.try.db")]
    );
}

#[test]
fn a_damaged_database_is_not_upgraded() {
    let (office, connection) = Office::with_rows();
    add_rows(&connection, 500);
    checkpoint(&connection);
    connection.close().expect("close");
    let path = office.config.database_path();
    let mut bytes = fs::read(&path).expect("bytes");
    let end = bytes.len();
    bytes[end - 4096..].fill(0xff);
    fs::write(&path, &bytes).expect("damage");
    let mut connection = office.open();

    let failed = office.upgrade_at(&mut connection, &[first_at(2), other_at(1)], START);

    let reason = reason_of(failed);
    assert!(reason.contains("damaged"), "{reason}");
    assert_eq!(office.names(), Vec::<String>::new());
    connection.close().expect("close");
    assert!(
        fs::read(&path).expect("bytes") == bytes,
        "the office changed"
    );
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_take_the_copy_stops_the_upgrade_until_it_is_repaired() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let (office, mut connection) = Office::with_rows();
    let before = schema_of(&connection);
    let next = [first_at(2), other_at(1)];
    let elsewhere = tempfile::tempdir().expect("elsewhere");
    symlink(elsewhere.path(), office.folder()).expect("link");

    let through_a_link = office.upgrade_at(&mut connection, &next, START);

    assert!(reason_of(through_a_link).contains("not a plain folder"));
    let planted = fs::read_dir(elsewhere.path()).expect("elsewhere").count();
    assert_eq!(planted, 0);
    fs::remove_file(office.folder()).expect("remove the link");
    fs::create_dir(office.folder()).expect("folder");
    fs::set_permissions(office.folder(), fs::Permissions::from_mode(0o500)).expect("mode");

    let without_the_right = office.upgrade_at(&mut connection, &next, START);

    assert!(reason_of(without_the_right).contains("0700"));
    assert_eq!(schema_of(&connection), before);
    fs::set_permissions(office.folder(), fs::Permissions::from_mode(0o700)).expect("mode");
    office
        .upgrade_at(&mut connection, &next, START)
        .expect("the cause is gone");
    assert_eq!(office.names().len(), 1);
}

#[test]
fn an_office_in_the_old_place_is_not_upgraded() {
    let (office, mut connection) = Office::with_rows();
    let old_place = Config {
        layout: Layout::Legacy,
        ..office.config.clone()
    };
    let place = CopyPlace::of(&old_place, Timestamp::from_unix_millis(START));

    let failed = upgrade_office(
        &mut connection,
        &[first_at(2), other_at(1)],
        &place,
        &office.log,
    );

    assert!(reason_of(failed).contains("could not move"));
    assert!(!office.folder().exists());
}

#[test]
fn two_finished_copies_stay_and_failed_tries_keep_only_the_newest() {
    let (office, mut connection) = Office::with_rows();
    for version in 2..=4 {
        let at = START + SECOND * i64::try_from(version).expect("small");
        office
            .upgrade_at(&mut connection, &[first_at(version), other_at(1)], at)
            .expect("upgraded");
    }
    let finished_copies = [finished("20270214T091503Z"), finished("20270214T091504Z")];
    assert_eq!(office.names(), finished_copies);

    for number in 10..20 {
        office
            .upgrade_at(
                &mut connection,
                &[first_at(4), BROKEN_OTHER],
                START + SECOND * number,
            )
            .expect_err("a broken script");
    }
    let names = office.names();
    assert_eq!(names[..2], finished_copies);
    assert_eq!(
        names[2..],
        [format!("20270214T091519Z-before-{VERSION}.try.db")]
    );

    office
        .upgrade_at(
            &mut connection,
            &[first_at(5), other_at(2)],
            START + SECOND * 30,
        )
        .expect("the fourth upgrade");
    assert_eq!(
        office.names(),
        [finished("20270214T091504Z"), finished("20270214T091530Z")]
    );
}

#[test]
fn what_an_ended_process_left_goes_and_the_files_of_the_person_stay() {
    let (office, mut connection) = Office::with_rows();
    for suffix in ["", "-journal", "-wal", "-shm"] {
        office.place_file(
            &format!("20270101T000000Z-before-0.2.0.partial{suffix}"),
            b"half",
        );
    }
    let of_the_person = [
        "20270101T000000Z-before-0.1.0 keep.db",
        "before-update.db",
        "my.partial",
        "office.db",
    ];
    for name in of_the_person {
        office.place_file(name, b"mine");
    }

    office
        .upgrade_at(&mut connection, &[first_at(2), other_at(1)], START)
        .expect("upgraded");

    let mut expected = of_the_person.map(str::to_owned).to_vec();
    expected.push(finished("20270214T091500Z"));
    expected.sort();
    assert_eq!(office.names(), expected);
}

#[test]
fn only_a_copy_with_the_versions_of_the_office_counts_as_a_failed_try() {
    let (office, mut connection) = Office::with_rows();
    office
        .upgrade_at(&mut connection, &[first_at(3), other_at(1)], START)
        .expect("upgraded");
    fs::remove_file(office.folder().join(finished("20270214T091500Z"))).expect("remove");
    office.place_try("20270102T000000Z", &[first_at(2), other_at(1)]);
    office.place_try("20270103T000000Z", &[first_at(3), other_at(1)]);
    office.place_try("20270104T000000Z", &[first_at(4), other_at(1)]);

    office
        .upgrade_at(
            &mut connection,
            &[first_at(3), BROKEN_OTHER],
            START + SECOND,
        )
        .expect_err("a broken script");

    assert_eq!(
        office.names(),
        [
            "20270102T000000Z-before-0.2.0.db".to_owned(),
            "20270104T000000Z-before-0.2.0.db".to_owned(),
            format!("20270214T091501Z-before-{VERSION}.try.db"),
        ]
    );
}

#[test]
fn two_copies_of_one_second_and_a_clock_that_went_back_lose_no_copy() {
    let (office, mut connection) = Office::with_rows();
    office
        .upgrade_at(&mut connection, &[first_at(2), other_at(1)], START)
        .expect("upgraded");
    office
        .upgrade_at(&mut connection, &[first_at(3), other_at(1)], START)
        .expect("in the same second");
    assert_eq!(
        office.names(),
        [
            format!("20270214T091500Z-2-before-{VERSION}.db"),
            finished("20270214T091500Z"),
        ]
    );

    office
        .upgrade_at(
            &mut connection,
            &[first_at(4), other_at(1)],
            START - SECOND * 60,
        )
        .expect("with an earlier clock");
    assert_eq!(
        office.names(),
        [
            finished("20270214T091400Z"),
            format!("20270214T091500Z-2-before-{VERSION}.db"),
        ]
    );
}

/// One row in each table that a later script builds again, with the rows that
/// refer to it, by the version that made the table.
const ROWS_OF_OLDER_VERSIONS: [(&str, usize, &str); 7] = [
    (
        "schedule_schema_version",
        1,
        "INSERT INTO schedule_schedules (id, name, name_key, text, target_agent_id, repeat_kind,
             repeat_time, switched_on, anchor, next_due, notified_since_success)
         VALUES ('s1', 'Daily', 'daily', 'check', 'a1', 'daily', '09:00', 1, 1, 2, 0);
         INSERT INTO schedule_runs (schedule_id, due, started, via, result)
         VALUES ('s1', 1, 1, 'due', 'submitted'), ('s1', 2, 2, 'now', NULL);",
    ),
    (
        "schedule_schema_version",
        4,
        "INSERT INTO schedule_changes (schedule_id, changed_at, changer_kind, kind) VALUES ('s1', 3, 'person', 'edited');",
    ),
    (
        "audit_schema_version",
        1,
        "INSERT INTO audit_actions (actor, target_agent_id, action, result, at)
         VALUES ('user', 'a1', 'start', 'ok', 1);",
    ),
    (
        "notification_schema_version",
        1,
        "INSERT INTO notification_notifications (id, agent_id, agent_name, event, created_at)
         VALUES ('n1', 'a1', 'Ana', 'exited', 1);",
    ),
    (
        "hierarchy_schema_version",
        1,
        "INSERT INTO hierarchy_teams (id, name, name_key, lead_agent_id)
         VALUES ('t1', 'Core', 'core', 'a1');
         INSERT INTO hierarchy_team_members (agent_id, team_id, joined_at) VALUES ('a1', 't1', 1);",
    ),
    (
        "board_schema_version",
        1,
        "INSERT INTO board_cards (id, title, note, status, seq, version)
         VALUES ('c1', 'task', 'note', 'todo', 1, 1);",
    ),
    (
        "memory_schema_version",
        1,
        "INSERT INTO memory_entries (id, scope_kind, scope_id, state, version, title, title_key, text,
             kind, author_kind, author_name, has_person_word, changed_at, state_changed_at,
             added_change_number, change_number)
         VALUES ('e1', 'team', 't1', 'active', 1, 'Port', 'port', 'text', 'fact', 'person', 'Ana', 1, 1, 1, 1, 1);
         INSERT INTO memory_versions (entry_id, number, title, text, kind, author_kind, author_name,
             has_person_word, written_at)
         VALUES ('e1', 1, 'Port', 'text', 'fact', 'person', 'Ana', 1, 1);",
    ),
];

/// An office with rows, whose scripts ran one by one: `table` up to `version`,
/// and every other module up to date.
fn office_script_by_script(table: &str, version: usize) -> Connection {
    let mut office = Connection::open_in_memory().expect("database");
    office
        .pragma_update(None, "foreign_keys", true)
        .expect("foreign keys");
    for ledger in LEDGERS {
        let count = if ledger.table == table {
            version
        } else {
            ledger.scripts.len()
        };
        for end in 1..=count {
            run_migrations(
                &mut office,
                ledger.table,
                &ledger.scripts[..end],
                ledger.checks,
            )
            .expect("one script");
            for (_, _, rows) in ROWS_OF_OLDER_VERSIONS
                .iter()
                .filter(|(of, made_at, _)| *of == ledger.table && *made_at == end)
            {
                office.execute_batch(rows).expect("rows");
            }
        }
    }
    office
}

/// Every row of every table, without what a script takes from the clock: the
/// ledgers, and the time of the activity line that a board script writes.
fn all_rows_of(connection: &Connection) -> Vec<(String, Vec<Vec<rusqlite::types::Value>>)> {
    connection
        .execute("UPDATE board_activity SET at = 0", [])
        .expect("the time of the script");
    let tables: Vec<String> = connection
        .prepare(
            "SELECT name FROM sqlite_master WHERE type = 'table' \
             AND name NOT LIKE '%_schema_version' ORDER BY name",
        )
        .expect("prepare")
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("tables");
    tables
        .into_iter()
        .map(|table| {
            let mut statement = connection
                .prepare(&format!("SELECT * FROM {table} ORDER BY 1"))
                .expect("prepare");
            let columns = statement.column_count();
            let rows = statement
                .query_map([], |row| {
                    (0..columns).map(|column| row.get(column)).collect()
                })
                .expect("query")
                .collect::<Result<_, _>>()
                .expect("rows");
            (table, rows)
        })
        .collect()
}

/// Each module at each older version, with every other module up to date,
/// ends as an office whose scripts ran one by one.
#[test]
fn every_older_office_ends_with_the_tables_and_rows_of_one_upgraded_script_by_script() {
    let mut new = Connection::open_in_memory().expect("database");
    migrate_all(&mut new, &LEDGERS).expect("new office");
    let expected_tables = schema_of(&new);
    let expected_rows = all_rows_of(&office_script_by_script("", 0));

    for ledger in LEDGERS {
        for version in 1..ledger.scripts.len() {
            let mut older = office_script_by_script(ledger.table, version);
            assert_eq!(
                look_at_office(&older, &LEDGERS).expect("look"),
                OfficeState::Behind
            );
            let later_rows: Vec<&str> = ROWS_OF_OLDER_VERSIONS
                .iter()
                .filter(|(table, made_at, _)| *table == ledger.table && *made_at > version)
                .map(|(_, _, rows)| *rows)
                .collect();

            migrate_all(&mut older, &LEDGERS).expect("upgraded");
            for rows in later_rows {
                older.execute_batch(rows).expect("rows");
            }

            let name = format!("{} {version}", ledger.table);
            assert_eq!(schema_of(&older), expected_tables, "{name}");
            assert_eq!(all_rows_of(&older), expected_rows, "{name}");
        }
    }
}

#[test]
fn a_waiting_upgrade_is_found_also_in_the_old_place() {
    let root = tempfile::tempdir().expect("root");
    let config = Config::at(root.path().join("office"));
    assert!(!upgrade_waits(&config).expect("no office"));
    private_fs::create_private_dir_all(&config.data_folder).expect("folder");
    let old_place = config.data_folder.join(crate::config::DATABASE_FILE);
    let mut connection = open_database(&old_place).expect("database");
    let mut older = LEDGERS;
    older[0].scripts = &older[0].scripts[..1];
    migrate_all(&mut connection, &older).expect("an older office");

    assert!(upgrade_waits(&config).expect("older"));

    migrate_all(&mut connection, &LEDGERS).expect("upgraded");
    assert!(!upgrade_waits(&config).expect("current"));
}

/// The move of the private files can end after the database and before the log.
#[test]
fn a_waiting_upgrade_is_found_also_after_half_a_move() {
    let root = tempfile::tempdir().expect("root");
    let config = Config::at(root.path().join("office"));
    private_fs::create_private_dir_all(&config.private_folder_path()).expect("folder");
    let mut connection = open_database(&config.database_path()).expect("database");
    let mut older = LEDGERS;
    older[0].scripts = &older[0].scripts[..1];
    migrate_all(&mut connection, &older).expect("an older office");
    fs::write(config.data_folder.join("server.log"), "").expect("a log that did not move");

    assert!(upgrade_waits(&config).expect("older"));
}
