// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::fs;
use std::sync::Arc;

use agent_application::common::interfaces::SessionTracking;
use agent_application::common::models::TrackedSession;
use tempfile::TempDir;

use super::super::codex_sessions::{AttributionTiming, PendingStarts, SessionFileTracking};
use super::*;

const QUICK: AttributionTiming = AttributionTiming {
    poll_interval: Duration::from_millis(5),
    timeout: Duration::from_millis(150),
    settle: Duration::from_millis(60),
};

/// The columns of the CLI's index that the office reads, as `agy` 1.4.8
/// declares them.
const SUMMARIES_TABLE: &str = "CREATE TABLE conversation_summaries (conversation_id text, \
                               workspace_uris text NOT NULL, PRIMARY KEY (conversation_id))";

fn id(number: u8) -> String {
    format!("00000000-0000-4000-8000-{number:012x}")
}

struct Fixture {
    _root: TempDir,
    data: PathBuf,
    conversations: PathBuf,
    folder: PathBuf,
    pending: Arc<PendingStarts>,
}

fn fixture() -> Fixture {
    let root = tempfile::tempdir().expect("root");
    let data = root
        .path()
        .join("home")
        .join(SETTINGS_FOLDER)
        .join(DATA_FOLDER);
    let conversations = data.join(CONVERSATIONS_FOLDER);
    let folder = root.path().join("work");
    fs::create_dir_all(&conversations).expect("conversations");
    fs::create_dir_all(&folder).expect("folder");
    Connection::open(data.join(SUMMARIES_FILE))
        .and_then(|index| index.execute(SUMMARIES_TABLE, []))
        .expect("index");
    Fixture {
        _root: root,
        data,
        conversations,
        folder,
        pending: Arc::new(PendingStarts::default()),
    }
}

fn file_address(folder: &Path) -> String {
    format!("{FILE_ADDRESS_PREFIX}{}", folder.display())
}

/// What the CLI writes at the first submit: the conversation file, and the
/// conversation's row in the index with its workspaces.
fn write_conversation(fixture: &Fixture, id: &str, workspaces: &[String]) {
    write_conversation_file(fixture, id);
    write_index_row(fixture, id, workspaces);
}

fn conversation_path(fixture: &Fixture, id: &str) -> PathBuf {
    fixture.conversations.join(format!("{id}.db"))
}

fn write_conversation_file(fixture: &Fixture, id: &str) {
    fs::write(conversation_path(fixture, id), b"").expect("conversation");
}

fn write_index_row(fixture: &Fixture, id: &str, workspaces: &[String]) {
    let addresses = serde_json::to_string(workspaces).expect("json");
    Connection::open(fixture.data.join(SUMMARIES_FILE))
        .and_then(|index| {
            index.execute(
                "INSERT INTO conversation_summaries VALUES (?1, ?2)",
                [id, addresses.as_str()],
            )
        })
        .expect("row");
}

fn begin(fixture: &Fixture) -> SessionFileTracking {
    SessionFileTracking::begin(
        &AgyLayout,
        fixture.conversations.clone(),
        &fixture.folder,
        QUICK,
        &fixture.pending,
    )
}

#[test]
fn the_conversations_folder_is_in_the_data_folder_of_the_home_folder() {
    let environment = [
        ("HOME".to_owned(), "/unix".to_owned()),
        ("USERPROFILE".to_owned(), "/windows".to_owned()),
    ];
    let home = if cfg!(windows) { "/windows" } else { "/unix" };
    let expected = Path::new(home).join(".gemini/antigravity-cli/conversations");

    assert_eq!(conversations_folder(&environment), Some(expected));
    assert_eq!(conversations_folder(&[]), None);
}

#[test]
fn only_a_uuid_named_db_file_is_a_conversation() {
    let named = |name: &str| conversation_id(Path::new(name)).map(str::to_owned);

    assert_eq!(named(&format!("/c/{}.db", id(1))), Some(id(1)));
    assert_eq!(named(&format!("/c/{}.db-wal", id(1))), None);
    assert_eq!(named(&format!("/c/{}.lock", id(1))), None);
    assert_eq!(named("/c/conversation_summaries.db"), None);
}

#[test]
fn a_file_address_becomes_its_path() {
    let path = |address: &str| path_of_file_address(address);

    assert_eq!(path("file:///tmp/work"), Some(PathBuf::from("/tmp/work")));
    assert_eq!(path("file:///tmp/a%20b"), Some(PathBuf::from("/tmp/a b")));
    assert_eq!(path("file:///C:/work"), Some(PathBuf::from("C:/work")));
    assert_eq!(path("file:///c%3A/work"), Some(PathBuf::from("c:/work")));
    assert_eq!(path(r"file:///C:\work"), Some(PathBuf::from(r"C:\work")));
    assert_eq!(path("file:///tmp/%zz"), None);
    assert_eq!(path("file:///tmp/%2"), None);
    assert_eq!(path("https://example.com/x"), None);
}

#[test]
fn a_new_conversation_of_the_folder_is_found() {
    let fixture = fixture();
    let mut tracking = begin(&fixture);

    write_conversation(&fixture, &id(1), &[file_address(&fixture.folder)]);

    assert_eq!(tracking.resolve(), TrackedSession::Found(id(1)));
}

/// The forms in which a program can write a Windows folder as an address.
#[cfg(windows)]
#[test]
fn a_windows_folder_is_found_in_each_form_of_its_address() {
    let forms: [fn(&str) -> String; 4] = [
        |folder| format!("file://{folder}"),
        |folder| format!("file:///{folder}"),
        |folder| format!("file:///{}", folder.replace('\\', "/")),
        |folder| {
            let address = folder.replace('\\', "/").replacen(':', "%3A", 1);
            format!("file:///{}", address.to_lowercase())
        },
    ];
    for address_of in forms {
        let fixture = fixture();
        let mut tracking = begin(&fixture);
        let address = address_of(&fixture.folder.display().to_string());
        write_conversation(&fixture, &id(1), std::slice::from_ref(&address));

        assert_eq!(
            tracking.resolve(),
            TrackedSession::Found(id(1)),
            "{address}"
        );
    }
}

#[test]
fn a_conversation_that_existed_before_the_start_is_never_taken() {
    let fixture = fixture();
    write_conversation(&fixture, &id(1), &[file_address(&fixture.folder)]);

    assert!(matches!(
        begin(&fixture).resolve(),
        TrackedSession::Unmatched(_)
    ));
}

#[test]
fn a_conversation_of_another_folder_is_not_taken() {
    let fixture = fixture();
    let mut tracking = begin(&fixture);

    write_conversation(&fixture, &id(1), &[file_address(Path::new("/elsewhere"))]);

    assert!(matches!(tracking.resolve(), TrackedSession::Unmatched(_)));
}

/// `agy` sorts the folders of the index, so a folder of `--add-dir` that
/// sorts first comes before the folder that it started in.
#[test]
fn a_conversation_is_found_when_an_added_folder_comes_before_the_folder() {
    let fixture = fixture();
    let mut tracking = begin(&fixture);

    write_conversation(
        &fixture,
        &id(1),
        &[
            file_address(Path::new("/elsewhere")),
            file_address(&fixture.folder),
        ],
    );

    assert_eq!(tracking.resolve(), TrackedSession::Found(id(1)));
}

#[test]
fn a_conversation_with_an_unreadable_folder_is_not_taken() {
    let fixture = fixture();
    let mut tracking = begin(&fixture);

    write_conversation(
        &fixture,
        &id(1),
        &[file_address(&fixture.folder), "not an address".to_owned()],
    );

    assert!(matches!(tracking.resolve(), TrackedSession::Unmatched(_)));
}

#[test]
fn a_conversation_file_waits_for_its_row_in_the_index() {
    let fixture = fixture();
    let mut tracking = begin(&fixture);
    write_conversation_file(&fixture, &id(1));

    assert!(matches!(
        AgyLayout.read(&conversation_path(&fixture, &id(1))),
        SessionFile::Incomplete
    ));
    write_index_row(&fixture, &id(1), &[file_address(&fixture.folder)]);

    assert_eq!(tracking.resolve(), TrackedSession::Found(id(1)));
}

#[test]
fn a_missing_index_leaves_the_conversation_incomplete() {
    let fixture = fixture();
    fs::remove_file(fixture.data.join(SUMMARIES_FILE)).expect("remove index");
    write_conversation_file(&fixture, &id(1));

    assert!(matches!(
        AgyLayout.read(&conversation_path(&fixture, &id(1))),
        SessionFile::Incomplete
    ));
}

#[test]
fn a_conversation_from_before_the_submit_is_forgotten() {
    let fixture = fixture();
    let mut tracking = begin(&fixture);
    write_conversation(&fixture, &id(1), &[file_address(&fixture.folder)]);

    tracking.forget_earlier_sessions();
    write_conversation(&fixture, &id(2), &[file_address(&fixture.folder)]);

    assert_eq!(tracking.resolve(), TrackedSession::Found(id(2)));
}

#[test]
fn only_a_busy_or_locked_index_is_transient() {
    let failure = |code| rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None);

    assert!(is_transient(&failure(rusqlite::ffi::SQLITE_BUSY)));
    assert!(is_transient(&failure(rusqlite::ffi::SQLITE_LOCKED)));
    assert!(!is_transient(&failure(rusqlite::ffi::SQLITE_CANTOPEN)));
    assert!(!is_transient(&rusqlite::Error::QueryReturnedNoRows));
}
