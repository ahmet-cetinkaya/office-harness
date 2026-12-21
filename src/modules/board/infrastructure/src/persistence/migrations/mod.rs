// SPDX-License-Identifier: AGPL-3.0-or-later

/// The ledger table that records how many scripts of this module ran.
pub const LEDGER_TABLE: &str = "board_schema_version";

/// The forward-only migration scripts in order. Script `n` brings the module's
/// tables to version `n`. A shipped script never changes; a new one is added
/// at the end.
pub const SCRIPTS: &[&str] = &[
    include_str!("0001_board.sql"),
    include_str!("0002_board_links.sql"),
    include_str!("0003_card_times.sql"),
    include_str!("0004_card_comments_activity.sql"),
    include_str!("0005_comment_request_key.sql"),
    include_str!("0006_card_attachments.sql"),
];
