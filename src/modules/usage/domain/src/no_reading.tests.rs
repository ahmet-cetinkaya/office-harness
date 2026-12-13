// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn every_code_reads_back_to_its_reason() {
    for reason in NoReading::ALL {
        assert_eq!(NoReading::from_code(reason.code()), Some(reason));
    }
}

#[test]
fn an_unknown_code_is_no_reason() {
    assert_eq!(NoReading::from_code("something_else"), None);
}

#[test]
fn the_codes_are_the_published_texts() {
    let codes: Vec<&str> = NoReading::ALL.iter().map(|reason| reason.code()).collect();

    assert_eq!(
        codes,
        [
            "cli_unsupported",
            "no_settings_file",
            "hook_status_off",
            "not_yet",
            "unknown_form",
            "record_check_failed",
            "record_unreadable",
            "managed_status_line",
            "project_status_line",
            "project_settings_unreadable",
            "no_status_line_data",
            "status_line_off_on_system",
            "usage_not_stored",
        ]
    );
}
