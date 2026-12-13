// SPDX-License-Identifier: AGPL-3.0-or-later

/// The kinds of action record entry that the compaction module writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactionAction {
    CompactionRun,
    CompactionRule,
}
