// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::sync::Arc;

use backup_application::{OfficeRules, OfficeSnapshot, OfficeWriter};
use backup_domain::write;

use super::*;
use crate::bridges::office_backup_fixtures::{
    Harness, IMPORTED_AT, ManualClock, golden_document, us1_document,
};

#[test]
fn an_empty_office_names_no_kind() {
    let harness = Harness::new();

    let kinds = OfficeRulesBridge::new(harness.connection.clone())
        .kinds_present()
        .expect("kinds");

    assert!(kinds.is_empty(), "{kinds:?}");
}

#[test]
fn an_office_with_records_names_every_kind_in_one_fixed_order() {
    let harness = Harness::new();
    let document = us1_document();
    harness
        .bridge
        .write(&document, IMPORTED_AT)
        .expect("import");

    let kinds = OfficeRulesBridge::new(harness.connection.clone())
        .kinds_present()
        .expect("kinds");

    assert_eq!(
        kinds,
        [
            "agents",
            "projects",
            "teams",
            "templates",
            "schedules",
            "cards",
            "tasks"
        ]
    );
}

#[test]
fn the_current_settings_are_the_stored_text_of_the_carried_keys() {
    let harness = Harness::new();
    harness
        .lock()
        .execute_batch(
            "INSERT INTO agent_settings (key, value) VALUES ('temp_cap', '9'), ('last_view', 'x')",
        )
        .expect("settings");

    let settings = OfficeRulesBridge::new(harness.connection.clone())
        .current_settings()
        .expect("settings");

    assert_eq!(settings.temp_cap.as_deref(), Some("9"));
    assert_eq!(settings.quiet_period_ms, None);
}

#[test]
fn the_rules_pass_the_golden_file_and_the_office_of_the_first_story() {
    let harness = Harness::new();
    let rules = OfficeRulesBridge::new(harness.connection.clone());

    assert_eq!(rules.check(&golden_document(), IMPORTED_AT), Ok(()));
    assert_eq!(rules.check(&us1_document(), IMPORTED_AT), Ok(()));
}

/// The office lets a name, a flag, and a command hold a control character, so
/// the file that an export writes of them must pass the preview.
#[test]
fn an_exported_control_character_in_a_name_a_flag_and_a_command_passes_the_preview() {
    let mut document = us1_document();
    document.agents[2].name = "Max\u{1b}[1m".to_owned();
    document.agents[2].flags = vec!["--note=\u{7}".to_owned()];
    document.agents[2].command = "claude\u{1b}".to_owned();
    let source = Harness::new();
    source
        .bridge
        .write(&document, IMPORTED_AT)
        .expect("import");
    let exported = source.bridge.read().expect("read").document;
    let text = write(&exported).expect("text");

    let preview = Harness::new()
        .import_service(Arc::new(ManualClock::default()))
        .preview(text.as_bytes(), IMPORTED_AT);

    assert!(preview.is_ok(), "the preview refused: {preview:?}");
}
