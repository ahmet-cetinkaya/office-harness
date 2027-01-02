// SPDX-License-Identifier: AGPL-3.0-or-later

/// The ledger table that records how many scripts of this module ran.
pub const LEDGER_TABLE: &str = "hierarchy_schema_version";

/// The forward-only migration scripts in order. Script `n` brings the
/// module's tables to version `n`. A shipped script never changes; a new one
/// is added at the end.
pub const SCRIPTS: &[&str] = &[
    include_str!("0001_teams.sql"),
    include_str!("0002_holds.sql"),
    include_str!("0003_team_created_at.sql"),
    include_str!("0004_kept_entries.sql"),
    include_str!("0005_team_without_lead.sql"),
    include_str!("0006_kept_entries_one_limit.sql"),
];
