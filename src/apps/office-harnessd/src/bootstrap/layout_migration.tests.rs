// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};

use tempfile::TempDir;

use super::*;

const TOKEN_VALUE: &str = "token-value-for-the-test";
const KEY_VALUE: &str = "key-value-for-the-test";
const OFFICE_ID_VALUE: &str = "office-id-value-for-the-test";
const LOG_VALUE: &str = "log-value-for-the-test";
const OUTPUT_VALUE: &str = "output-value-for-the-test";
const OUTPUT_FILE: &str = "session.out";
const NONE: [&str; 0] = [];
const ROW_TEXT: &str = "a row in the write log";

/// An office in the old layout: every private file beside `server.json`,
/// and a database whose last write is still in its write log.
fn old_office(root: &TempDir) -> Config {
    let data_folder = root.path().join("office");
    private_fs::create_private_dir_all(&data_folder).expect("data folder");
    write_database_with_a_write_log(&data_folder.join(DATABASE_FILE));
    for (name, text) in [
        ("token", TOKEN_VALUE),
        ("secrets.key", KEY_VALUE),
        ("secret-office-id", OFFICE_ID_VALUE),
        ("server.log", LOG_VALUE),
        ("server.json", "{}"),
    ] {
        fs::write(data_folder.join(name), text).expect("file");
    }
    fs::create_dir(data_folder.join(OUTPUT_FOLDER)).expect("output");
    fs::write(
        data_folder.join(OUTPUT_FOLDER).join(OUTPUT_FILE),
        OUTPUT_VALUE,
    )
    .expect("output file");
    fs::create_dir(data_folder.join(DOCUMENTS_FOLDER)).expect("documents");
    Config {
        data_folder,
        layout: Layout::Legacy,
    }
}

/// The files are copied while the connection is still open, as a crash
/// leaves them, so the row is only in the write log.
fn write_database_with_a_write_log(path: &Path) {
    let scratch = tempfile::tempdir().expect("scratch");
    let source = scratch.path().join(DATABASE_FILE);
    let connection = rusqlite::Connection::open(&source).expect("database");
    connection
        .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0; \
             CREATE TABLE notes (text TEXT);",
        )
        .expect("schema");
    connection
        .execute("INSERT INTO notes VALUES (?1)", [ROW_TEXT])
        .expect("row");
    for suffix in ["", "-wal", "-shm"] {
        fs::copy(side_file(&source, suffix), side_file(path, suffix)).expect("copy");
    }
    assert!(
        fs::metadata(side_file(path, "-wal"))
            .expect("write log")
            .len()
            > 0
    );
}

/// The folder as the office makes it, which an earlier start can have left.
fn make_private_folder(config: &Config) {
    private_fs::create_private_dir_all(&private_of(config)).expect("private");
}

fn private_of(config: &Config) -> PathBuf {
    config.data_folder.join("private")
}

fn in_old_place(config: &Config) -> Vec<&'static str> {
    PRIVATE_ENTRIES
        .into_iter()
        .filter(|name| config.data_folder.join(name).symlink_metadata().is_ok())
        .collect()
}

fn in_private_folder(config: &Config) -> Vec<&'static str> {
    PRIVATE_ENTRIES
        .into_iter()
        .filter(|name| private_of(config).join(name).symlink_metadata().is_ok())
        .collect()
}

fn stopped_at(step: usize) -> Faults {
    Faults {
        stop_move_at: Some(step),
        ..Faults::default()
    }
}

#[test]
fn every_private_file_moves_and_the_note_holds_no_value() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);

    let outcome = move_private_files(&config).expect("moved");

    assert_eq!(outcome, MoveOutcome::Moved(PRIVATE_ENTRIES.to_vec()));
    assert_eq!(outcome.layout(), Layout::Private);
    assert_eq!(in_old_place(&config), NONE);
    assert_eq!(in_private_folder(&config), PRIVATE_ENTRIES.to_vec());
    let private = private_of(&config);
    assert_eq!(
        fs::read_to_string(private.join("token")).expect("token"),
        TOKEN_VALUE
    );
    assert!(private.join(OUTPUT_FOLDER).join(OUTPUT_FILE).is_file());
    let note = fs::read_to_string(config.data_folder.join(MOVE_NOTE_FILE)).expect("note");
    assert!(note.contains("private"));
    for value in [
        TOKEN_VALUE,
        KEY_VALUE,
        OFFICE_ID_VALUE,
        LOG_VALUE,
        OUTPUT_VALUE,
        ROW_TEXT,
    ] {
        assert!(!note.contains(value), "the note holds {value}");
    }
    assert!(config.data_folder.join("server.json").is_file());
}

#[test]
fn the_database_moves_as_one_file_with_its_write_log_folded_in() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);

    move_private_files(&config).expect("moved");

    let private = private_of(&config);
    for side in ["office.db-wal", "office.db-shm"] {
        assert!(!private.join(side).exists(), "{side} in the private folder");
        assert!(
            !config.data_folder.join(side).exists(),
            "{side} in the old place"
        );
    }
    let connection = rusqlite::Connection::open(private.join(DATABASE_FILE)).expect("database");
    let text: String = connection
        .query_row("SELECT text FROM notes", [], |row| row.get(0))
        .expect("row");
    assert_eq!(text, ROW_TEXT);
}

#[test]
fn a_second_start_and_a_new_office_move_nothing() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    move_private_files(&config).expect("first start");
    let new_office = Config::at(root.path().join("new"));
    fs::create_dir(&new_office.data_folder).expect("new office");

    assert_eq!(
        move_private_files(&config).expect("second"),
        MoveOutcome::NothingToMove
    );
    assert_eq!(
        move_private_files(&new_office).expect("new"),
        MoveOutcome::NothingToMove
    );
}

#[test]
fn a_stop_after_the_first_file_puts_every_file_back_and_the_next_start_moves_them() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);

    let outcome = move_with(&config, &stopped_at(1)).expect("served");

    assert!(matches!(&outcome, MoveOutcome::NotFinished(reason) if reason.starts_with("token")));
    assert_eq!(outcome.layout(), Layout::Legacy);
    assert_eq!(in_old_place(&config), PRIVATE_ENTRIES.to_vec());
    assert_eq!(in_private_folder(&config), NONE);
    assert!(!config.data_folder.join(MOVE_NOTE_FILE).exists());
    assert!(matches!(
        move_private_files(&config).expect("next start"),
        MoveOutcome::Moved(_)
    ));
    assert_eq!(in_old_place(&config), NONE);
}

#[cfg(unix)]
#[test]
fn a_read_only_data_folder_moves_nothing_and_serves_the_old_layout() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    fs::set_permissions(&config.data_folder, fs::Permissions::from_mode(0o500)).expect("ro");

    let outcome = move_private_files(&config);
    fs::set_permissions(&config.data_folder, fs::Permissions::from_mode(0o700)).expect("rw");

    assert!(
        matches!(outcome, Ok(MoveOutcome::NotFinished(_))),
        "{outcome:?}"
    );
    assert_eq!(in_old_place(&config), PRIVATE_ENTRIES.to_vec());
    assert_eq!(in_private_folder(&config), NONE);
    assert!(!private_of(&config).exists());
}

#[test]
fn a_move_stopped_by_a_crash_is_finished_at_the_next_start() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    make_private_folder(&config);
    fs::rename(
        config.data_folder.join("token"),
        private_of(&config).join("token"),
    )
    .expect("moved before the crash");

    let outcome = move_private_files(&config).expect("moved");

    assert!(matches!(outcome, MoveOutcome::Moved(names) if !names.contains(&"token")));
    assert_eq!(in_old_place(&config), NONE);
    assert_eq!(in_private_folder(&config), PRIVATE_ENTRIES.to_vec());
    assert!(config.data_folder.join(MOVE_NOTE_FILE).is_file());
}

#[test]
fn a_crash_at_any_step_leaves_the_note_after_the_next_start() {
    for step in 0..=PRIVATE_ENTRIES.len() {
        let root = tempfile::tempdir().expect("root");
        let config = old_office(&root);
        let faults = Faults {
            crash_at: Some(step),
            ..Faults::default()
        };
        move_with(&config, &faults).expect_err("crashed");

        move_private_files(&config).expect("started");

        assert_eq!(in_old_place(&config), NONE, "step {step}");
        assert_eq!(in_private_folder(&config), PRIVATE_ENTRIES.to_vec());
        assert!(
            config.data_folder.join(MOVE_NOTE_FILE).is_file(),
            "no note after a crash at step {step}"
        );
    }
}

#[test]
fn a_move_that_goes_back_takes_the_note_with_it() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);

    let outcome = move_with(&config, &stopped_at(1)).expect("served");

    assert_eq!(outcome.layout(), Layout::Legacy);
    assert!(!config.data_folder.join(MOVE_NOTE_FILE).exists());
}

#[test]
fn a_note_that_cannot_be_written_does_not_undo_or_refuse_the_move() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    fs::create_dir(config.data_folder.join(MOVE_NOTE_FILE)).expect("a folder in the note's place");

    let outcome = move_private_files(&config).expect("served");

    assert!(
        matches!(&outcome, MoveOutcome::MovedWithoutNote { names, .. } if names.len() == PRIVATE_ENTRIES.len()),
        "{outcome:?}"
    );
    assert_eq!(outcome.layout(), Layout::Private);
    assert_eq!(in_old_place(&config), NONE);
    assert_eq!(in_private_folder(&config), PRIVATE_ENTRIES.to_vec());
}

#[test]
fn a_stop_after_a_crash_puts_the_files_of_the_earlier_start_back_too() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    make_private_folder(&config);
    fs::rename(
        config.data_folder.join("token"),
        private_of(&config).join("token"),
    )
    .expect("moved before the crash");

    let outcome = move_with(&config, &stopped_at(0)).expect("served");

    assert!(matches!(outcome, MoveOutcome::NotFinished(_)));
    assert_eq!(in_old_place(&config), PRIVATE_ENTRIES.to_vec());
    assert_eq!(in_private_folder(&config), NONE);
}

#[test]
fn a_file_in_both_places_refuses_the_start_and_moves_nothing() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    make_private_folder(&config);
    fs::write(private_of(&config).join("token"), "another").expect("second token");

    let refusal = move_private_files(&config).expect_err("refused");

    assert!(
        refusal.to_string().contains("token are both in"),
        "{refusal}"
    );
    assert_eq!(in_old_place(&config), PRIVATE_ENTRIES.to_vec());
}

#[test]
fn an_undo_that_cannot_finish_refuses_the_start_and_names_the_files() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    let faults = Faults {
        stop_move_at: Some(2),
        stop_undo: true,
        ..Faults::default()
    };

    let refusal = move_with(&config, &faults).expect_err("refused");

    let text = refusal.to_string();
    assert!(
        text.contains("token, office.db could not go back"),
        "{text}"
    );
}

#[cfg(unix)]
#[test]
fn a_source_that_is_a_link_stops_the_move_and_moves_nothing() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    let elsewhere = root.path().join("elsewhere");
    fs::write(&elsewhere, "not the office's").expect("target");
    fs::remove_file(config.data_folder.join("token")).expect("token");
    symlink(&elsewhere, config.data_folder.join("token")).expect("link");

    let outcome = move_private_files(&config).expect("served");

    assert!(matches!(&outcome, MoveOutcome::NotFinished(reason) if reason.contains("token")));
    assert_eq!(in_private_folder(&config), NONE);
    let token = fs::symlink_metadata(config.data_folder.join("token")).expect("link");
    assert!(token.file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn a_private_folder_that_is_a_link_or_holds_other_entries_refuses_the_start() {
    let root = tempfile::tempdir().expect("root");
    let linked = old_office(&root);
    let elsewhere = root.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("target");
    fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o700)).expect("mode");
    symlink(&elsewhere, private_of(&linked)).expect("link");
    let other_root = tempfile::tempdir().expect("root");
    let foreign = old_office(&other_root);
    make_private_folder(&foreign);
    fs::write(private_of(&foreign).join("planted"), "x").expect("planted");

    assert!(move_private_files(&linked).is_err());
    assert!(move_private_files(&foreign).is_err());
    assert_eq!(in_old_place(&linked), PRIVATE_ENTRIES.to_vec());
    assert_eq!(in_old_place(&foreign), PRIVATE_ENTRIES.to_vec());
}

/// The copies of the server and those of the guide stand in the private folder
/// when a person went back to a version from before it (0122/PB-3).
#[test]
fn copies_of_the_office_in_the_private_folder_do_not_stop_the_move() {
    let root = tempfile::tempdir().expect("root");
    let config = old_office(&root);
    make_private_folder(&config);
    for name in COPY_FOLDERS {
        fs::create_dir(private_of(&config).join(name)).expect("copies");
    }

    let outcome = move_private_files(&config).expect("served");

    assert_eq!(outcome, MoveOutcome::Moved(PRIVATE_ENTRIES.to_vec()));
    for name in COPY_FOLDERS {
        assert!(private_of(&config).join(name).is_dir());
    }
}

#[cfg(unix)]
#[test]
fn a_data_folder_named_through_a_link_moves_in_the_real_folder() {
    let root = tempfile::tempdir().expect("root");
    let real = old_office(&root);
    let named = Config {
        data_folder: root.path().join("named"),
        layout: Layout::Legacy,
    };
    symlink(&real.data_folder, &named.data_folder).expect("link");

    assert!(matches!(
        move_private_files(&named).expect("moved"),
        MoveOutcome::Moved(_)
    ));
    assert_eq!(in_private_folder(&real), PRIVATE_ENTRIES.to_vec());
}

#[test]
fn the_kind_of_what_arrived_is_checked_after_the_rename() {
    let root = tempfile::tempdir().expect("root");
    let old_path = root.path().join("old");
    let new_path = root.path().join("new");
    fs::create_dir(&old_path).expect("old");
    fs::create_dir(&new_path).expect("new");
    fs::write(
        old_path.join(OUTPUT_FOLDER),
        "a file where a folder belongs",
    )
    .expect("file");
    let old = Folder::open(&old_path).expect("old handle");
    let new = Folder::open(&new_path).expect("new handle");

    let error = move_entry(&old, &new, OUTPUT_FOLDER).expect_err("wrong kind");

    assert!(error.to_string().contains("not a plain folder"), "{error}");
}
