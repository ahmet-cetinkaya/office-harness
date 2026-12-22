// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use serde_json::json;

use super::*;

const REFUSED_PATHS: [&str; 14] = [
    r"\\host\share\f.txt",
    "//host/share/f.txt",
    r"\/host\share\f.txt",
    r"/\host\share\f.txt",
    r"\\.\pipe\name",
    "//./pipe/name",
    r"\\.\C:\work\f.txt",
    r"\\?\C:\work\f.txt",
    r"\\?\UNC\host\share\f.txt",
    r"\\?\pipe\name",
    r"\??\UNC\host\share\f.txt",
    r"\work\f.txt",
    "C:f.txt",
    "C:",
];

const ACCEPTED_PATHS: [&str; 7] = [
    "f.txt",
    "reports/f.txt",
    r"reports\f.txt",
    r"..\f.txt",
    r"C:\work\f.txt",
    "d:/work/f.txt",
    "",
];

fn fields(value: &Value) -> &Map<String, Value> {
    value.as_object().expect("an object")
}

#[test]
fn a_network_device_or_pipe_path_and_its_long_form_are_refused() {
    for path in REFUSED_PATHS {
        assert!(!is_relative_or_on_a_drive(path), "{path}");
    }
}

#[test]
fn a_relative_path_and_a_path_on_a_drive_are_accepted() {
    for path in ACCEPTED_PATHS {
        assert!(is_relative_or_on_a_drive(path), "{path}");
    }
}

#[test]
fn a_network_folder_is_found_in_each_folder_field_and_in_an_inner_object() {
    for request in [
        json!({ "folder": r"\\host\share" }),
        json!({ "working_folder": r"\\host\share" }),
        json!({ "name": "web", "lead": { "working_folder": r"\\host\share" } }),
    ] {
        assert!(
            !all_folders_pass(fields(&request), is_relative_or_on_a_drive),
            "{request}"
        );
    }
}

#[test]
fn a_folder_on_a_drive_and_a_text_that_names_a_share_pass() {
    let request = json!({
        "working_folder": r"C:\work",
        "objective": r"\\host\share holds the logs",
        "temp": true,
    });

    assert!(all_folders_pass(
        fields(&request),
        is_relative_or_on_a_drive
    ));
}

#[test]
fn the_rule_applies_only_on_windows() {
    assert_eq!(may_open_agent_path("/home/me/f.txt"), !cfg!(windows));
    assert_eq!(
        may_open_agent_folders(fields(&json!({ "folder": "//host/share" }))),
        !cfg!(windows)
    );
}
