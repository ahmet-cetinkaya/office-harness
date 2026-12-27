// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;

use crate::{Author, Content, EntryState, MemoryId, Scope};

pub const ACTIVE_ENTRY_CAP: usize = 200;
pub const KEPT_VERSION_CAP: usize = 50;
pub const KEPT_ARCHIVED_CAP: usize = 200;
/// Rejected entries and rejected proposals of a scope, counted together.
pub const KEPT_REJECTED_CAP: usize = 200;
pub const WAITING_PROPOSAL_CAP_PER_AGENT: usize = 20;
pub const WAITING_PROPOSAL_CAP_PER_SCOPE: usize = 200;
/// How often agents may replace one entry within `REPLACE_CAP_PERIOD_MS`.
pub const REPLACE_CAP: usize = 10;
pub const REPLACE_CAP_PERIOD_MS: i64 = 24 * 60 * 60 * 1_000;

/// One note of a project or a team in its current version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryEntry {
    pub id: MemoryId,
    pub scope: Scope,
    pub state: EntryState,
    pub version: u32,
    pub content: Content,
    pub author: Author,
    /// The person wrote or approved the current version.
    pub has_person_word: bool,
    pub changed_at: Timestamp,
    pub last_read_at: Option<Timestamp>,
    pub pinned_at: Option<Timestamp>,
}

impl MemoryEntry {
    /// A replace by an agent waits for the person, also in the agent's own
    /// team: otherwise its words would stand under a mark of the person
    /// (0100/A7).
    #[must_use]
    pub const fn is_kept_by_person(&self) -> bool {
        self.pinned_at.is_some() || self.has_person_word
    }
}

/// One kept version of an entry. Version 1 is the add.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryVersion {
    pub number: u32,
    pub content: Content,
    pub author: Author,
    pub has_person_word: bool,
    pub written_at: Timestamp,
    /// An undo brought it back, so it is no write of its author.
    pub is_undo: bool,
}

/// A replace of an active entry that waits for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub id: MemoryId,
    pub entry_id: MemoryId,
    /// The version that the author read.
    pub base_version: u32,
    /// What the entry would say; for a removal what it says now.
    pub content: Content,
    /// Why the entry should go. `None` for a proposed change.
    pub removal_reason: Option<String>,
    pub author: Author,
    pub made_at: Timestamp,
    pub is_rejected: bool,
}
