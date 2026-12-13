// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::PathBuf;

use super::*;

const ID: &str = "0a1b2c3d-0000-4000-8000-000000000001";

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read(path).expect("fixture")
}

fn share_of(name: &str) -> Field<f64> {
    read_status_line(&fixture(name)).context_share
}

#[test]
fn a_number_from_zero_to_one_hundred_is_the_share() {
    assert_eq!(
        share_of("statusline-percent-number.json"),
        Field::Value(12.5)
    );
    assert_eq!(share_of("statusline-percent-zero.json"), Field::Value(0.0));
    assert_eq!(
        share_of("statusline-percent-hundred.json"),
        Field::Value(100.0)
    );
}

#[test]
fn a_share_out_of_range_or_of_another_type_is_unknown_form() {
    assert_eq!(
        share_of("statusline-percent-over-100.json"),
        Field::UnknownForm
    );
    assert_eq!(
        share_of("statusline-percent-negative.json"),
        Field::UnknownForm
    );
    assert_eq!(
        share_of("statusline-percent-string.json"),
        Field::UnknownForm
    );
    let over = br#"{"context_window":{"used_percentage":100.5}}"#;
    assert_eq!(read_status_line(over).context_share, Field::UnknownForm);
    let minus = br#"{"context_window":{"used_percentage":-1}}"#;
    assert_eq!(read_status_line(minus).context_share, Field::UnknownForm);
    let not_an_object = br#"{"context_window":"x"}"#;
    assert_eq!(
        read_status_line(not_an_object).context_share,
        Field::UnknownForm
    );
}

#[test]
fn null_and_a_missing_field_are_absent() {
    assert_eq!(share_of("statusline-percent-null.json"), Field::Absent);
    assert_eq!(share_of("statusline-percent-absent.json"), Field::Absent);
    assert_eq!(share_of("statusline-no-context-window.json"), Field::Absent);
    assert_eq!(read_status_line(b"{}").context_share, Field::Absent);
}

#[test]
fn a_body_that_is_not_an_object_has_no_id_and_an_unknown_share() {
    for body in [&b"not json"[..], b"[1]", b"\"text\"", b""] {
        let data = read_status_line(body);
        assert_eq!(data.cli_session_id, None);
        assert_eq!(data.context_share, Field::UnknownForm);
    }
}

#[test]
fn only_a_lowercase_uuid_session_id_is_kept() {
    let kept = read_status_line(&fixture("statusline-percent-number.json"));
    assert_eq!(kept.cli_session_id.as_deref(), Some(ID));
    let forged = read_status_line(&fixture("statusline-session-id-forms.json"));
    assert_eq!(forged.cli_session_id, None);
    for text in ["../x", "a/b", "0A1B2C3D-0000-4000-8000-000000000001", "7"] {
        let body = format!(r#"{{"session_id":"{text}"}}"#);
        assert_eq!(read_status_line(body.as_bytes()).cli_session_id, None);
    }
    assert_eq!(
        read_status_line(br#"{"session_id":7}"#).cli_session_id,
        None
    );
}

#[test]
fn an_array_in_place_of_the_body_is_not_read_as_an_object() {
    let data = read_status_line(br#"[null,{"used_percentage":5}]"#);

    assert_eq!(data.cli_session_id, None);
    assert_eq!(data.context_share, Field::UnknownForm);
}

#[test]
fn no_marker_text_from_other_fields_reaches_a_returned_value() {
    let marker = "MARKER-0054-PRIVATE-TEXT";
    let body = format!(
        r#"{{"session_id":"{ID}","transcript_path":"/{marker}","cwd":"/{marker}","cost":{{"total_cost_usd":1.5,"note":"{marker}"}},"context_window":{{"used_percentage":7,"note":"{marker}"}},"model":{{"display_name":"{marker}"}}}}"#
    );

    let data = read_status_line(body.as_bytes());

    assert_eq!(data.cli_session_id.as_deref(), Some(ID));
    assert_eq!(data.context_share, Field::Value(7.0));
    assert!(!format!("{data:?}").contains(marker));
}

#[test]
fn the_rate_limits_of_a_body_are_ignored() {
    for name in [
        "statusline-rate-limits.json",
        "statusline-rate-limits-five-hour-only.json",
        "statusline-rate-limits-empty-object.json",
        "statusline-rate-limits-spend-limit.json",
        "statusline-rate-limits-bad-form.json",
    ] {
        let data = read_status_line(&fixture(name));
        assert_eq!(data.cli_session_id.as_deref(), Some(ID), "{name}");
        assert_eq!(data.context_share, Field::Value(12.5), "{name}");
    }
}
