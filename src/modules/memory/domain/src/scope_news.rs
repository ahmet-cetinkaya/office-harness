// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{EntryState, MemoryEntry};

/// What the person has not seen or decided in a scope (0101/FR-006), and where
/// the scope stands. The writes of agents take numbers that only grow; a write
/// of the person takes none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScopeNews {
    /// Active entries that an agent added after `seen_change`.
    pub new: u32,
    /// Active entries that an agent changed after `seen_change`, the new ones
    /// left out.
    pub changed: u32,
    /// Proposed entries and proposed changes.
    pub waiting: u32,
    /// The number of the newest write of an agent that the scope still holds.
    pub newest_change: i64,
    /// The newest one that the person has seen.
    pub seen_change: i64,
    /// Another number after every change, those of the person too.
    pub revision: i64,
}

impl ScopeNews {
    #[must_use]
    pub const fn is_quiet(&self) -> bool {
        self.new == 0 && self.changed == 0 && self.waiting == 0
    }
}

/// An entry with the numbers of the writes of agents that added it and that
/// changed it last; 0 where it was the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedEntry {
    pub entry: MemoryEntry,
    pub added_change: i64,
    pub latest_change: i64,
}

impl ListedEntry {
    #[must_use]
    pub fn is_new_after(&self, seen_change: i64) -> bool {
        self.entry.state == EntryState::Active && self.added_change > seen_change
    }

    #[must_use]
    pub fn is_changed_after(&self, seen_change: i64) -> bool {
        self.entry.state == EntryState::Active
            && self.added_change <= seen_change
            && self.latest_change > seen_change
    }
}
