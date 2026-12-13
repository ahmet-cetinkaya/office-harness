// SPDX-License-Identifier: AGPL-3.0-or-later

/// The ledger table that records how many scripts of this module ran.
pub const COMPACTION_LEDGER_TABLE: &str = "compaction_schema_version";

/// The forward-only migration scripts in order. Script `n` brings the module's
/// tables to version `n`. A shipped script never changes; a new one is added
/// at the end.
pub const COMPACTION_SCRIPTS: &[&str] = &[include_str!("0001_compaction.sql")];
