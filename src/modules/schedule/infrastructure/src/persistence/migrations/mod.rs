// SPDX-License-Identifier: AGPL-3.0-or-later

/// The ledger table that records how many scripts of this module ran.
pub const LEDGER_TABLE: &str = "schedule_schema_version";

/// The forward-only migration scripts in order. Script `n` brings the module's
/// tables to version `n`. A shipped script never changes; a new one is added
/// at the end.
pub const SCRIPTS: &[&str] = &[
    include_str!("0001_schedules.sql"),
    include_str!("0002_schedule_checks.sql"),
    include_str!("0003_schedule_target_kind.sql"),
    include_str!("0004_schedule_maker.sql"),
    include_str!("0005_schedule_switched_off_by_person.sql"),
    include_str!("0006_schedule_template_refused.sql"),
    include_str!("0007_schedule_imported.sql"),
    include_str!("0008_schedule_agent_archived.sql"),
    include_str!("0009_schedule_memory_reviews.sql"),
];
