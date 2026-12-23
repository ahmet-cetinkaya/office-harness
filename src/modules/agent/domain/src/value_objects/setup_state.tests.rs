// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const KEY: SettingKey = SettingKey::SetupState;

const FULL_STATE: &str = r#"{"state": "in_progress", "step": "ceo", "values": {"command": "claude", "ceoName": "Ada", "folder": "/work", "startCeo": true, "projectName": "", "projectFolder": "", "teamName": "", "leadName": ""}, "made": {"ceoId": null, "projectId": "p-1", "teamId": null, "leadId": null}}"#;

#[test]
fn the_empty_text_is_not_started_and_a_full_state_is_kept_as_given() {
    assert_eq!(parse_setup_state(KEY, "").as_deref(), Ok(""));
    assert_eq!(
        parse_setup_state(KEY, FULL_STATE).as_deref(),
        Ok(FULL_STATE)
    );
}

/// The text that the app writes; the app's own test compares it too, so a new
/// value cannot be stored on one side only.
const WRITTEN_BY_THE_APP: &str = include_str!("setup_state.written.json");

#[test]
fn what_the_app_writes_is_accepted() {
    assert_eq!(
        parse_setup_state(KEY, WRITTEN_BY_THE_APP).as_deref(),
        Ok(WRITTEN_BY_THE_APP)
    );
}

#[test]
fn every_state_and_step_word_is_accepted() {
    for state in STATES {
        for step in STEPS {
            let text = format!(r#"{{"state": "{state}", "step": "{step}"}}"#);
            assert_eq!(parse_setup_state(KEY, &text), Ok(text), "{state} {step}");
        }
    }
}

#[test]
fn a_text_that_is_not_the_documented_object_is_refused() {
    let long_value = format!(
        r#"{{"state": "done", "step": "done", "values": {{"command": "{}"}}}}"#,
        "a".repeat(SETUP_VALUE_MAX_CHARS + 1)
    );
    for text in [
        "not json",
        "[]",
        r#"{"step": "ceo"}"#,
        r#"{"state": "in_progress"}"#,
        r#"{"state": "paused", "step": "ceo"}"#,
        r#"{"state": "done", "step": "last"}"#,
        r#"{"state": "done", "step": "done", "extra": 1}"#,
        r#"{"state": "done", "step": "done", "values": {"command": 5}}"#,
        r#"{"state": "done", "step": "done", "values": {"startCeo": "yes"}}"#,
        r#"{"state": "done", "step": "done", "values": {"colour": "red"}}"#,
        r#"{"state": "done", "step": "done", "values": []}"#,
        r#"{"state": "done", "step": "done", "made": {"ceoId": 7}}"#,
        r#"{"state": "done", "step": "done", "made": {"agentId": "a"}}"#,
        long_value.as_str(),
    ] {
        assert!(
            matches!(
                parse_setup_state(KEY, text),
                Err(AgentError::InvalidSetupState {
                    field: "setup_state",
                    ..
                })
            ),
            "{text}"
        );
    }
}

#[test]
fn a_value_of_exactly_the_longest_length_is_accepted() {
    let text = format!(
        r#"{{"state": "done", "step": "done", "values": {{"command": "{}"}}}}"#,
        "a".repeat(SETUP_VALUE_MAX_CHARS)
    );
    assert_eq!(parse_setup_state(KEY, &text), Ok(text));
}

#[test]
fn a_text_over_eight_kib_is_refused_as_too_large() {
    let text = format!(
        r#"{{"state": "done", "step": "done"}}{}"#,
        " ".repeat(SETUP_STATE_MAX_BYTES)
    );
    assert_eq!(
        parse_setup_state(KEY, &text),
        Err(AgentError::TooLarge {
            field: "setup_state",
            max: SETUP_STATE_MAX_BYTES,
        })
    );
}

#[test]
fn the_position_names_the_state_and_the_step_or_not_started() {
    assert_eq!(setup_position(""), ("not_started".to_owned(), None));
    assert_eq!(
        setup_position(FULL_STATE),
        ("in_progress".to_owned(), Some("ceo".to_owned()))
    );
}
