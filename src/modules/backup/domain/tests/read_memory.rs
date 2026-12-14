// SPDX-License-Identifier: AGPL-3.0-or-later

//! The peak memory of a read (plan OD-12, D6): near the file size, never a
//! parsed tree many times larger. Alone in its test binary, because the peak
//! is a number of the whole process.

#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

const FIXTURE: &str = include_str!("fixtures/office-v1.json");
const FILE_BYTES: usize = 8 << 20;
const NUMBER_RECORD: &str = "0,";

/// The peak resident memory of this process in bytes.
fn peak_bytes() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").expect("status");
    let kilobytes = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|value| {
            value
                .trim()
                .trim_end_matches("kB")
                .trim()
                .parse::<usize>()
                .ok()
        })
        .expect("VmHWM");
    kilobytes * 1024
}

/// The fixture with a task list of millions of records that are numbers, which a parsed
/// tree holds at many times the size of their text.
fn file_with_many_number_tasks() -> String {
    let records = NUMBER_RECORD.repeat(FILE_BYTES / NUMBER_RECORD.len());
    let list = format!("\"tasks\": [{}],", records.trim_end_matches(','));
    let start = FIXTURE.find("\"tasks\": [").expect("task list");
    let end = FIXTURE
        .find("\"task_sessions\": [")
        .expect("task session list");
    format!("{}{list}\n  {}", &FIXTURE[..start], &FIXTURE[end..])
}

#[test]
fn a_refused_list_of_millions_of_records_stays_near_the_file_size() {
    let text = file_with_many_number_tasks();
    let before = peak_bytes();

    let refusal = backup_domain::read(text.as_bytes()).expect_err("refused");

    let grown = peak_bytes().saturating_sub(before);
    assert_eq!(refusal.record(), "tasks[0]");
    assert!(
        grown < text.len(),
        "peak grew by {grown} bytes for a file of {}",
        text.len()
    );
}
