// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use jiff::tz::{Offset, TimeZone};
use tempfile::TempDir;

use super::*;

const ID: &str = "0a1b2c3d-0000-4000-8000-000000000001";
const WORKING_FOLDER: &str = "/home/example/project";
const WORKING_FOLDER_NAME: &str = "-home-example-project";
const MARKER: &str = "MARKER-0054-PRIVATE-TEXT";

fn millis(text: &str) -> Timestamp {
    let parsed: jiff::Timestamp = text.parse().expect("test time");
    Timestamp::from_unix_millis(parsed.as_millisecond())
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .expect("fixture")
}

/// A scratch configuration folder with one record.
struct Scratch {
    root: TempDir,
    started_at: Timestamp,
    ended_at: Option<Timestamp>,
    zone: TimeZone,
    read_at: Timestamp,
}

impl Scratch {
    fn new() -> Self {
        Self {
            root: TempDir::new().expect("scratch folder"),
            started_at: millis("2026-12-13T00:00:00Z"),
            ended_at: None,
            zone: TimeZone::UTC,
            read_at: millis("2026-12-13T12:00:00Z"),
        }
    }

    fn record_path_in(&self, folder: &str) -> PathBuf {
        self.root
            .path()
            .join("projects")
            .join(folder)
            .join(format!("{ID}.jsonl"))
    }

    fn record_path(&self) -> PathBuf {
        self.record_path_in(WORKING_FOLDER_NAME)
    }

    fn write_in(&self, folder: &str, bytes: &[u8]) {
        let path = self.record_path_in(folder);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, bytes).expect("record");
    }

    fn write(&self, bytes: &[u8]) {
        self.write_in(WORKING_FOLDER_NAME, bytes);
    }

    fn append(&self, bytes: &[u8]) {
        OpenOptions::new()
            .append(true)
            .open(self.record_path())
            .expect("open")
            .write_all(bytes)
            .expect("append");
    }

    fn read(&self, records: &mut SessionRecords) -> RecordRead {
        self.read_id(records, ID)
    }

    fn read_id(&self, records: &mut SessionRecords, id: &str) -> RecordRead {
        records.read(&RecordRequest {
            config_folder: self.root.path(),
            cli_session_id: id,
            working_folder: Path::new(WORKING_FOLDER),
            started_at: self.started_at,
            ended_at: self.ended_at,
            zone: &self.zone,
            read_at: self.read_at,
        })
    }
}

fn assistant(id: &str, time: &str, usage: &str) -> String {
    format!(
        r#"{{"type":"assistant","timestamp":"{time}","isSidechain":false,"message":{{"id":"{id}","usage":{usage}}}}}"#
    )
}

fn usage(input: i64, output: i64, cache_write: i64, cache_read: i64) -> String {
    format!(
        r#"{{"input_tokens":{input},"output_tokens":{output},"cache_creation_input_tokens":{cache_write},"cache_read_input_tokens":{cache_read}}}"#
    )
}

fn total(read: &RecordRead) -> (i64, i64) {
    read.changes
        .iter()
        .fold((0, 0), |(counted, cache), change| {
            (
                counted + change.counted_delta,
                cache + change.cache_read_delta,
            )
        })
}

#[test]
fn the_basic_record_counts_each_call_once_and_skips_other_kinds() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    // msg_A1 is 100 + 40 + 30, msg_B1 is 150 + 60; the helper line, the
    // future kind, the last prompt, and the cost state count nothing.
    assert_eq!(total(&read), (380, 1200));
    assert_eq!(read.state, Some(RecordReadState::Counting));
    assert!(!read.more_data);
}

#[test]
fn a_read_with_nothing_new_changes_nothing() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();
    scratch.read(&mut records);

    let again = scratch.read(&mut records);

    assert_eq!(again.changes, Vec::new());
    assert_eq!(again.state, None);
}

#[test]
fn a_call_written_in_three_entries_counts_once_with_the_last_numbers() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-call-three-entries.jsonl"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (170, 500));
    let hours: Vec<_> = read.changes.iter().map(|change| change.hour).collect();
    assert!(hours.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn a_later_entry_in_a_later_read_gives_only_the_difference() {
    let scratch = Scratch::new();
    scratch.write(assistant("msg_X", "2026-12-13T09:00:02Z", &usage(10, 1, 0, 5)).as_bytes());
    scratch.append(b"\n");
    let mut records = SessionRecords::new();
    assert_eq!(total(&scratch.read(&mut records)), (11, 5));

    scratch.append(assistant("msg_X", "2026-12-13T09:00:03Z", &usage(10, 9, 0, 7)).as_bytes());
    scratch.append(b"\n");

    let read = scratch.read(&mut records);
    assert_eq!(total(&read), (8, 2));
    assert_eq!(read.changes[0].at, millis("2026-12-13T09:00:02Z"));
}

#[test]
fn the_hour_of_a_call_is_fixed_by_its_first_entry_in_the_given_zone() {
    let mut scratch = Scratch::new();
    scratch.zone = Offset::from_seconds(19_800).expect("offset").to_time_zone();
    let first = assistant("msg_X", "2026-12-13T09:59:59Z", &usage(1, 1, 0, 0));
    let second = assistant("msg_X", "2026-12-13T10:00:05Z", &usage(1, 2, 0, 0));
    scratch.write(format!("{first}\n{second}\n").as_bytes());
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    // 09:59:59Z is 15:29:59 local, whose hour starts at 15:00 local.
    let hour = millis("2026-12-13T09:30:00Z");
    assert!(read.changes.iter().all(|change| change.hour == hour));
    assert_eq!(total(&read), (3, 0));
}

#[test]
fn calls_before_the_session_start_count_nothing() {
    let mut scratch = Scratch::new();
    scratch.write(&fixture("record-resumed.jsonl"));
    scratch.started_at = millis("2026-12-13T09:00:00Z");
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (210, 700));
    assert_eq!(read.changes.len(), 1);
}

#[test]
fn a_call_at_the_start_counts_and_a_call_at_the_end_does_not() {
    let mut scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    scratch.started_at = millis("2026-12-13T09:00:02Z");
    scratch.ended_at = Some(millis("2026-12-13T09:00:04Z"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    // msg_A1 is timed at the start, msg_B1 at the end.
    assert_eq!(total(&read), (170, 500));
}

#[test]
fn the_calls_from_a_time_hold_what_each_counted_so_far() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();
    let read = scratch.read(&mut records);

    let taken = records.calls_from(millis("2026-12-13T09:00:04Z"));

    // msg_B1 is the only call timed at or after that time.
    assert_eq!(taken.len(), 1);
    assert_eq!(
        taken.iter().fold((0, 0), |(counted, cache), change| (
            counted + change.counted_delta,
            cache + change.cache_read_delta
        )),
        (210, 700)
    );
    assert_eq!(total(&read), (380, 1200));
}

#[test]
fn helper_lines_in_the_main_record_are_not_counted() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-sidechain.jsonl"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (170, 500));
    assert_eq!(read.state, Some(RecordReadState::Counting));
}

#[test]
fn a_cut_last_line_counts_on_the_next_read() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-cut-last-line.jsonl"));
    let mut records = SessionRecords::new();

    let first = scratch.read(&mut records);
    assert_eq!(total(&first), (170, 500));
    assert_eq!(first.state, Some(RecordReadState::Counting));
    let kept_position = records.cursors[ID].position;
    assert!(kept_position < scratch.record_path().metadata().expect("meta").len());

    scratch.append(&fixture("record-cut-last-line.rest.txt"));
    let second = scratch.read(&mut records);

    assert_eq!(total(&second), (210, 700));
    assert_eq!(second.state, Some(RecordReadState::Counting));
}

#[test]
fn a_line_of_sixteen_mebibytes_plus_one_byte_is_skipped_and_noted() {
    let scratch = Scratch::new();
    let good = assistant("msg_G", "2026-12-13T09:00:02Z", &usage(1, 1, 0, 0));
    let after = assistant("msg_H", "2026-12-13T09:00:03Z", &usage(2, 2, 0, 0));
    let long_len = usize::try_from(MAX_READ_BYTES).expect("size") + 1;
    let mut bytes = format!("{good}\n").into_bytes();
    bytes.extend(std::iter::repeat_n(b'x', long_len));
    bytes.extend_from_slice(format!("\n{after}\n").as_bytes());
    scratch.write(&bytes);
    let mut records = SessionRecords::new();

    let first = scratch.read(&mut records);
    assert_eq!(total(&first), (2, 0));
    assert!(first.more_data);
    let second = scratch.read(&mut records);
    assert_eq!(
        second.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
    assert!(second.more_data);
    let third = scratch.read(&mut records);

    assert_eq!(total(&third), (4, 0));
    assert!(!third.more_data);
    assert_eq!(
        records.cursors[ID].position,
        u64::try_from(bytes.len()).expect("size")
    );
}

#[test]
fn unknown_forms_are_noted_and_the_good_lines_still_count() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-unknown-forms.jsonl"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
    // msg_G1 and MSG_UPPER are good; the id with a slash is not a call id.
    assert_eq!(total(&read), (340, 1000));
    assert_eq!(read.changes.len(), 2);
}

#[test]
fn a_bad_form_of_a_known_call_keeps_the_last_good_numbers() {
    let scratch = Scratch::new();
    let good = assistant("msg_X", "2026-12-13T09:00:02Z", &usage(10, 1, 0, 5));
    scratch.write(format!("{good}\n").as_bytes());
    let mut records = SessionRecords::new();
    assert_eq!(total(&scratch.read(&mut records)), (11, 5));

    let bad_forms = [
        assistant("msg_X", "2026-12-13T09:00:03Z", &usage(-1, 1, 0, 5)),
        assistant(
            "msg_X",
            "2026-12-13T09:00:03Z",
            r#"{"input_tokens":"12","output_tokens":1,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}"#,
        ),
        "[1,2,3]".to_owned(),
        "\"text\"".to_owned(),
        "null".to_owned(),
    ];
    for bad in bad_forms {
        scratch.append(format!("{bad}\n").as_bytes());
        let read = scratch.read(&mut records);
        assert_eq!(
            read.state,
            Some(RecordReadState::Stale(NoReading::UnknownForm)),
            "{bad}"
        );
        assert_eq!(read.changes, Vec::new());
    }

    let next = assistant("msg_Y", "2026-12-13T09:00:04Z", &usage(1, 1, 0, 0));
    scratch.append(format!("{next}\n").as_bytes());
    let clean = scratch.read(&mut records);
    assert_eq!(clean.state, Some(RecordReadState::Counting));
    assert_eq!(total(&clean), (2, 0));
}

#[test]
fn a_file_replaced_by_a_new_inode_recounts_nothing_twice() {
    let scratch = Scratch::new();
    let basic = fixture("record-basic.jsonl");
    scratch.write(&basic);
    let mut records = SessionRecords::new();
    assert_eq!(total(&scratch.read(&mut records)), (380, 1200));

    // The copy is longer than the kept position, so only the identity differs.
    let moved = scratch.root.path().join("moved.jsonl");
    fs::rename(scratch.record_path(), &moved).expect("move");
    let extra = assistant("msg_NEW", "2026-12-13T09:10:00Z", &usage(5, 5, 0, 0));
    let mut copy = basic.clone();
    copy.extend_from_slice(format!("{extra}\n").as_bytes());
    scratch.write(&copy);

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (10, 0));
    assert_eq!(read.state, Some(RecordReadState::Counting));
}

#[test]
fn a_shrunk_file_restarts_at_zero_and_recounts_nothing_twice() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();
    scratch.read(&mut records);

    let kept = assistant("msg_A1", "2026-12-13T09:00:02Z", &usage(100, 40, 30, 500));
    scratch.write(format!("{kept}\n").as_bytes());
    let read = scratch.read(&mut records);

    assert_eq!(read.changes, Vec::new());
    assert_eq!(read.state, Some(RecordReadState::Counting));
    assert_eq!(
        records.cursors[ID].position,
        u64::try_from(kept.len() + 1).expect("size")
    );
}

#[test]
fn no_marker_text_reaches_a_returned_value_or_an_error_text() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-markers.jsonl"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (170, 500));
    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
    assert!(!format!("{read:?}").contains(MARKER));
    assert!(!format!("{records:?}").contains(MARKER));
}

#[test]
fn an_id_that_is_not_a_lowercase_uuid_is_read_from_no_file() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();
    let forms = [
        "../0a1b2c3d-0000-4000-8000-000000000001",
        "a/b",
        "..",
        "0A1B2C3D-0000-4000-8000-000000000001",
        "",
    ];

    for form in forms {
        let read = scratch.read_id(&mut records, form);
        assert_eq!(
            read.state,
            Some(RecordReadState::Stale(NoReading::RecordCheckFailed)),
            "{form:?}"
        );
        assert_eq!(read.changes, Vec::new());
    }
}

#[test]
fn a_missing_location_or_an_id_in_no_folder_is_not_yet() {
    let scratch = Scratch::new();
    let mut records = SessionRecords::new();
    let missing_location = scratch.read(&mut records);
    assert_eq!(
        missing_location.state,
        Some(RecordReadState::Stale(NoReading::NotYet))
    );

    fs::create_dir_all(scratch.root.path().join("projects/other")).expect("folder");
    assert_eq!(
        scratch.read(&mut records).state,
        Some(RecordReadState::Stale(NoReading::NotYet))
    );

    scratch.write(&fixture("record-basic.jsonl"));
    let found = scratch.read(&mut records);
    assert_eq!(found.state, Some(RecordReadState::Counting));
    assert_eq!(total(&found), (380, 1200));
}

#[test]
fn an_id_in_two_folders_is_read_from_the_folder_of_the_working_folder() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    scratch.write_in("-somewhere-else", &fixture("record-sidechain.jsonl"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(read.state, Some(RecordReadState::Counting));
    assert_eq!(total(&read), (380, 1200));
    assert_eq!(records.cursors[ID].folder, WORKING_FOLDER_NAME);
}

#[test]
fn an_id_in_two_folders_with_no_match_fails_the_check() {
    let scratch = Scratch::new();
    scratch.write_in("-one", &fixture("record-basic.jsonl"));
    scratch.write_in("-two", &fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::RecordCheckFailed))
    );
    assert_eq!(read.changes, Vec::new());
}

#[cfg(unix)]
#[test]
fn a_record_that_is_a_symbolic_link_fails_the_check() {
    let scratch = Scratch::new();
    let target = scratch.root.path().join("elsewhere.jsonl");
    fs::write(&target, fixture("record-basic.jsonl")).expect("target");
    let path = scratch.record_path();
    fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::os::unix::fs::symlink(&target, &path).expect("link");
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::RecordCheckFailed))
    );
    assert_eq!(read.changes, Vec::new());
}

#[test]
fn the_pinned_location_swapped_for_another_folder_fails_the_check() {
    let scratch = Scratch::new();
    scratch.write(&fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();
    scratch.read(&mut records);

    let projects = scratch.root.path().join("projects");
    fs::rename(&projects, scratch.root.path().join("projects-old")).expect("move");
    scratch.write(&fixture("record-basic.jsonl"));

    let read = scratch.read(&mut records);

    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::RecordCheckFailed))
    );
    assert_eq!(read.changes, Vec::new());
}

#[test]
fn the_cost_state_line_is_not_counted() {
    let scratch = Scratch::new();
    let cost = r#"{"type":"cost-state","timestamp":"2026-12-13T09:00:02Z","message":{"id":"msg_T","usage":{"input_tokens":999,"output_tokens":999,"cache_creation_input_tokens":999,"cache_read_input_tokens":999}}}"#;
    scratch.write(format!("{cost}\n").as_bytes());
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(read.changes, Vec::new());
    assert_eq!(read.state, Some(RecordReadState::Counting));
}

#[test]
fn the_project_folder_name_replaces_every_other_character_and_cuts_a_long_name() {
    assert_eq!(
        project_folder_name(Path::new("/home/ex.ample/my_proj+x y/é")),
        "-home-ex-ample-my-proj-x-y--"
    );
    let long = format!("/{}", "a".repeat(250));
    let name = project_folder_name(Path::new(&long));
    let cli_folder = format!("{}-abc123", &name[..PROJECT_NAME_LIMIT]);
    assert!(is_project_folder_of(&name, &cli_folder));
    assert!(!is_project_folder_of(&name, "-other"));
    assert!(is_project_folder_of("-short", "-short"));
    assert!(!is_project_folder_of("-short", "-short-more"));
}

fn line_of_exactly(bytes: usize, id: &str) -> String {
    let json = assistant(id, "2026-12-13T09:00:02Z", &usage(3, 4, 0, 9));
    format!("{}{json}", " ".repeat(bytes - json.len()))
}

#[test]
fn a_call_that_starts_before_the_session_is_not_counted_by_a_later_entry() {
    let mut scratch = Scratch::new();
    scratch.started_at = millis("2026-12-13T09:00:00Z");
    let before = assistant("msg_S", "2026-12-13T08:59:59Z", &usage(10, 1, 0, 5));
    let inside = assistant("msg_S", "2026-12-13T09:00:05Z", &usage(20, 2, 0, 6));
    scratch.write(format!("{before}\n{inside}\n").as_bytes());
    let mut records = SessionRecords::new();

    assert_eq!(scratch.read(&mut records).changes, Vec::new());

    let later = assistant("msg_S", "2026-12-13T09:00:09Z", &usage(30, 3, 0, 7));
    scratch.append(format!("{later}\n").as_bytes());
    assert_eq!(scratch.read(&mut records).changes, Vec::new());
}

#[test]
fn a_call_that_ends_after_the_session_counts_once_in_the_hour_of_its_first_entry() {
    let mut scratch = Scratch::new();
    scratch.ended_at = Some(millis("2026-12-13T10:00:00Z"));
    let first = assistant("msg_S", "2026-12-13T09:59:59Z", &usage(1, 1, 0, 0));
    let second = assistant("msg_S", "2026-12-13T10:00:05Z", &usage(1, 2, 0, 0));
    scratch.write(format!("{first}\n{second}\n").as_bytes());
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (3, 0));
    let hour = millis("2026-12-13T09:00:00Z");
    assert!(read.changes.iter().all(|change| change.hour == hour));
}

#[test]
fn a_read_without_a_whole_line_gives_no_state_and_a_later_whole_line_does() {
    let scratch = Scratch::new();
    let cut = assistant("msg_X", "2026-12-13T09:00:02Z", &usage(1, 1, 0, 0));
    scratch.write(cut.as_bytes());
    let mut records = SessionRecords::new();

    let first = scratch.read(&mut records);
    assert_eq!(first.state, None);
    assert_eq!(first.changes, Vec::new());

    scratch.append(b"\n");
    assert_eq!(
        scratch.read(&mut records).state,
        Some(RecordReadState::Counting)
    );
}

#[test]
fn a_read_with_no_new_bytes_after_an_unknown_form_gives_no_state() {
    let scratch = Scratch::new();
    scratch.write(b"[1,2,3]\n");
    let mut records = SessionRecords::new();
    assert_eq!(
        scratch.read(&mut records).state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );

    assert_eq!(scratch.read(&mut records).state, None);
}

#[test]
fn a_project_folder_in_another_case_counts_on_every_read() {
    let scratch = Scratch::new();
    let folder_on_disk = WORKING_FOLDER_NAME.to_ascii_uppercase();
    let first = assistant("msg_A", "2026-12-13T09:00:02Z", &usage(1, 0, 0, 0));
    let second = assistant("msg_B", "2026-12-13T09:00:03Z", &usage(2, 0, 0, 0));
    scratch.write_in(&folder_on_disk, format!("{first}\n").as_bytes());
    let mut records = SessionRecords::new();
    assert_eq!(total(&scratch.read(&mut records)), (1, 0));

    OpenOptions::new()
        .append(true)
        .open(scratch.record_path_in(&folder_on_disk))
        .expect("open")
        .write_all(format!("{second}\n").as_bytes())
        .expect("append");
    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (2, 0));
    assert_eq!(read.state, Some(RecordReadState::Counting));
    assert_eq!(
        is_project_folder_of(WORKING_FOLDER_NAME, &folder_on_disk),
        cfg!(any(windows, target_os = "macos")),
        "names differ only in case"
    );
}

#[test]
fn a_read_that_only_skips_on_in_a_long_line_gives_no_state() {
    let scratch = Scratch::new();
    let window = usize::try_from(READ_WINDOW_BYTES).expect("size");
    let after = assistant("msg_H", "2026-12-13T09:00:03Z", &usage(2, 2, 0, 0));
    let mut bytes = vec![b'x'; 3 * window];
    bytes.extend_from_slice(format!("\n{after}\n").as_bytes());
    scratch.write(&bytes);
    let mut records = SessionRecords::new();

    let noted = scratch.read(&mut records);
    let skipping = scratch.read(&mut records);
    let still_skipping = scratch.read(&mut records);
    let after_read = scratch.read(&mut records);

    assert_eq!(
        noted.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
    assert_eq!(skipping.state, None);
    assert!(skipping.more_data);
    assert_eq!(still_skipping.state, None);
    assert_eq!(after_read.state, Some(RecordReadState::Counting));
    assert_eq!(total(&after_read), (4, 0));
}

#[test]
fn a_line_of_exactly_sixteen_mebibytes_is_parsed() {
    let scratch = Scratch::new();
    let line = line_of_exactly(usize::try_from(MAX_READ_BYTES).expect("size"), "msg_E");
    scratch.write(format!("{line}\n").as_bytes());
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (7, 9));
    assert_eq!(read.state, Some(RecordReadState::Counting));
}

#[test]
fn a_well_formed_line_of_sixteen_mebibytes_plus_one_byte_is_skipped() {
    let scratch = Scratch::new();
    let line = line_of_exactly(usize::try_from(MAX_READ_BYTES).expect("size") + 1, "msg_E");
    scratch.write(format!("{line}\n").as_bytes());
    let mut records = SessionRecords::new();

    let first = scratch.read(&mut records);

    assert_eq!(first.changes, Vec::new());
    assert_eq!(
        first.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
}

#[test]
fn a_later_good_entry_after_an_unknown_form_entry_of_the_same_call_updates_the_numbers() {
    let scratch = Scratch::new();
    let good = assistant("msg_X", "2026-12-13T09:00:02Z", &usage(10, 1, 0, 5));
    let too_big = assistant("msg_X", "2026-12-13T09:00:03Z", &usage(i64::MAX, 1, 0, 0));
    let better = assistant("msg_X", "2026-12-13T09:00:04Z", &usage(10, 9, 0, 7));
    scratch.write(format!("{good}\n").as_bytes());
    let mut records = SessionRecords::new();
    scratch.read(&mut records);

    scratch.append(format!("{too_big}\n").as_bytes());
    let bad = scratch.read(&mut records);
    assert_eq!(bad.changes, Vec::new());
    assert_eq!(
        bad.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );

    scratch.append(format!("{better}\n").as_bytes());
    let read = scratch.read(&mut records);
    assert_eq!(total(&read), (8, 2));
    assert_eq!(read.state, Some(RecordReadState::Counting));
}

#[test]
fn counts_at_the_call_ceiling_count_and_a_count_over_it_is_an_unknown_form() {
    let scratch = Scratch::new();
    let ceiling = i64::try_from(MAX_CALL_TOKENS).expect("the ceiling fits in i64");
    let at_ceiling = assistant(
        "msg_L",
        "2026-12-13T09:00:02Z",
        &usage(ceiling, ceiling, ceiling, ceiling),
    );
    let back = assistant("msg_L", "2026-12-13T09:00:03Z", &usage(1, 0, 0, 0));
    let over = assistant(
        "msg_O",
        "2026-12-13T09:00:04Z",
        &usage(ceiling + 1, 0, 0, 0),
    );
    let forged = assistant("msg_P", "2026-12-13T09:00:05Z", &usage(0, 0, 0, i64::MAX));
    scratch.write(format!("{at_ceiling}\n").as_bytes());
    let mut records = SessionRecords::new();
    assert_eq!(total(&scratch.read(&mut records)), (3 * ceiling, ceiling));

    scratch.append(format!("{back}\n{over}\n{forged}\n").as_bytes());
    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (1 - 3 * ceiling, -ceiling));
    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
}

#[test]
fn a_call_timed_past_the_read_time_and_its_margin_is_an_unknown_form() {
    let mut scratch = Scratch::new();
    scratch.read_at = millis("2026-12-13T09:00:00Z");
    let in_margin = assistant("msg_A", "2026-12-13T09:05:00Z", &usage(1, 0, 0, 0));
    let past_margin = assistant("msg_B", "2026-12-13T09:05:01Z", &usage(2, 0, 0, 0));
    scratch.write(format!("{in_margin}\n{past_margin}\n").as_bytes());
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (1, 0));
    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
}

#[test]
fn an_array_in_place_of_the_message_or_the_usage_is_an_unknown_form() {
    let scratch = Scratch::new();
    let message_array = r#"{"type":"assistant","timestamp":"2026-12-13T09:00:02Z","message":["msg_A",{"input_tokens":1,"output_tokens":1,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}]}"#;
    let usage_array = r#"{"type":"assistant","timestamp":"2026-12-13T09:00:02Z","message":{"id":"msg_B","usage":[1,1,0,0]}}"#;
    scratch.write(format!("{message_array}\n{usage_array}\n").as_bytes());
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(read.changes, Vec::new());
    assert_eq!(
        read.state,
        Some(RecordReadState::Stale(NoReading::UnknownForm))
    );
}

#[test]
fn a_line_that_ends_with_a_carriage_return_counts() {
    let scratch = Scratch::new();
    let line = assistant("msg_C", "2026-12-13T09:00:02Z", &usage(3, 4, 0, 9));
    scratch.write(format!("{line}\r\n").as_bytes());
    let mut records = SessionRecords::new();

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (7, 9));
    assert_eq!(read.state, Some(RecordReadState::Counting));
}

#[test]
fn a_record_that_left_the_kept_folder_is_found_again_in_the_same_read() {
    let scratch = Scratch::new();
    scratch.write_in("-first", &fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();
    assert_eq!(total(&scratch.read(&mut records)), (380, 1200));

    fs::remove_file(scratch.record_path_in("-first")).expect("remove");
    let extra = assistant("msg_NEW", "2026-12-13T09:10:00Z", &usage(5, 5, 0, 0));
    let mut copy = fixture("record-basic.jsonl");
    copy.extend_from_slice(format!("{extra}\n").as_bytes());
    scratch.write_in("-second", &copy);

    let read = scratch.read(&mut records);

    assert_eq!(read.state, Some(RecordReadState::Counting));
    assert_eq!(total(&read), (10, 0));
    assert_eq!(records.cursors[ID].folder, "-second");
}

#[test]
fn a_record_that_shows_up_in_the_working_folder_folder_takes_over_without_a_double_count() {
    let scratch = Scratch::new();
    scratch.write_in("-somewhere-else", &fixture("record-basic.jsonl"));
    let mut records = SessionRecords::new();
    assert_eq!(total(&scratch.read(&mut records)), (380, 1200));
    assert_eq!(records.cursors[ID].folder, "-somewhere-else");

    let extra = assistant("msg_NEW", "2026-12-13T09:10:00Z", &usage(5, 5, 0, 0));
    let mut copy = fixture("record-basic.jsonl");
    copy.extend_from_slice(format!("{extra}\n").as_bytes());
    scratch.write(&copy);

    let read = scratch.read(&mut records);

    assert_eq!(total(&read), (10, 0));
    assert_eq!(records.cursors[ID].folder, WORKING_FOLDER_NAME);
}

#[cfg(unix)]
mod unreadable_folders {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// Makes a folder unreadable; `None` when this process ignores the mode
    /// (it runs as the superuser), so the test has nothing to check.
    fn lock(path: &Path) -> Option<()> {
        fs::create_dir_all(path).expect("folder");
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).expect("lock");
        if fs::read_dir(path).is_ok() {
            unlock(path);
            return None;
        }
        Some(())
    }

    fn unlock(path: &Path) {
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).expect("unlock");
    }

    #[test]
    fn an_unreadable_folder_of_another_project_does_not_stop_the_read() {
        let scratch = Scratch::new();
        scratch.write(&fixture("record-basic.jsonl"));
        let other = scratch.root.path().join("projects").join("-unrelated");
        if lock(&other).is_none() {
            return;
        }
        let mut records = SessionRecords::new();

        let read = scratch.read(&mut records);
        unlock(&other);

        assert_eq!(read.state, Some(RecordReadState::Counting));
        assert_eq!(total(&read), (380, 1200));
    }

    #[test]
    fn an_unreadable_folder_of_the_working_folder_fails_the_read() {
        let scratch = Scratch::new();
        let own = scratch
            .root
            .path()
            .join("projects")
            .join(WORKING_FOLDER_NAME);
        if lock(&own).is_none() {
            return;
        }
        let mut records = SessionRecords::new();

        let read = scratch.read(&mut records);
        unlock(&own);

        assert!(matches!(
            read.state,
            Some(RecordReadState::Stale(
                NoReading::RecordUnreadable | NoReading::RecordCheckFailed
            ))
        ));
        assert_eq!(read.changes, Vec::new());
    }
}
