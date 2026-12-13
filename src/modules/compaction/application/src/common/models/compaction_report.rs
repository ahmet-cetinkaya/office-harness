// SPDX-License-Identifier: AGPL-3.0-or-later

/// What a CLI session reports about its own compaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactionReport {
    Started,
    Ended,
    TurnFailed,
}
