// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use backup_application::{OfficeRules, OfficeWriter};

use super::*;
use crate::bridges::office_backup_fixtures::{Harness, IMPORTED_AT, golden_document, us1_document};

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
