// SPDX-License-Identifier: AGPL-3.0-or-later

/// The ledger table that records how many scripts of this module ran.
pub const LEDGER_TABLE: &str = "memory_schema_version";

/// The forward-only migration scripts in order. Script `n` brings the module's
/// tables to version `n`. A shipped script never changes; a new one is added
/// at the end.
pub const SCRIPTS: &[&str] = &[
    include_str!("0001_memory.sql"),
    include_str!("0002_pinned_entries.sql"),
    include_str!("0003_memory_scopes.sql"),
    include_str!("0004_confirmed_entries.sql"),
    include_str!("0005_memory_checks.sql"),
    include_str!("0006_undone_versions.sql"),
    include_str!("0007_search_by_meaning.sql"),
];
