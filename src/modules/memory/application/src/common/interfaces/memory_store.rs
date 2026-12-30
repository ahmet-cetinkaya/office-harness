// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use kernel::Timestamp;
use memory_domain::{
    Author, CheckState, EarlierTitle, EntryState, EntryVersion, Flag, ListedEntry, MemoryEntry,
    MemoryId, Proposal, Scope, ScopeNews,
};

use crate::common::errors::MemoryApplicationError;

/// An active entry as the daily check looks at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedEntry {
    pub id: MemoryId,
    pub version: u32,
    pub title: String,
    pub source: Option<String>,
    /// The office found the source as a file at an earlier look.
    pub was_source_file: bool,
    /// The latest read, write, confirm, approval, or import.
    pub touched_at: Timestamp,
}

/// A source that was saved since the last look.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnseenSource {
    pub entry_id: MemoryId,
    pub scope: Scope,
    pub source: String,
}

/// What one daily check of a scope found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub flags: Vec<Flag>,
    pub at: Timestamp,
    pub has_checked_sources: bool,
}

/// One part of a change of the person. None of them counts as a write of an
/// agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryStep {
    /// Makes the version the current one.
    ReplaceVersion {
        entry_id: MemoryId,
        version: EntryVersion,
    },
    /// Keeps a version in the history that was never the current one.
    KeepVersion {
        entry_id: MemoryId,
        version: EntryVersion,
    },
    /// Gives the current version the word of the person.
    Approve {
        entry_id: MemoryId,
    },
    /// An entry that is not active any more loses its pin, and one that gets
    /// active is neither new nor changed.
    SetState {
        entry_id: MemoryId,
        state: EntryState,
        at: Timestamp,
    },
    SetPin {
        entry_id: MemoryId,
        pinned_at: Option<Timestamp>,
    },
    Confirm {
        entry_id: MemoryId,
        at: Timestamp,
    },
    RejectProposal {
        id: MemoryId,
        at: Timestamp,
    },
    /// Every proposal for the entry that still waits.
    RejectWaiting {
        entry_id: MemoryId,
        at: Timestamp,
    },
    /// A proposal that became a version.
    RemoveProposal {
        id: MemoryId,
    },
    /// With its versions and proposals.
    Delete {
        entry_id: MemoryId,
    },
}

/// The kept entries. Each write is one step: it is kept whole or not at all,
/// and it removes what is then over a cap of 0100/FR-007. Every method fails
/// only with `Storage`.
#[allow(clippy::missing_errors_doc, reason = "the trait names the one error")]
pub trait MemoryStore: Send + Sync {
    fn entry(&self, id: MemoryId) -> Result<Option<MemoryEntry>, MemoryApplicationError>;

    /// The kept versions of an entry, the newest first.
    fn versions(&self, id: MemoryId) -> Result<Vec<EntryVersion>, MemoryApplicationError>;

    /// The changes and removals that were proposed for an entry, the newest first.
    fn proposals(&self, entry_id: MemoryId) -> Result<Vec<Proposal>, MemoryApplicationError>;

    fn proposal(&self, id: MemoryId) -> Result<Option<Proposal>, MemoryApplicationError>;

    /// The active entry of the scope whose title has this key.
    fn active_titled(
        &self,
        scope: &Scope,
        title_key: &str,
    ) -> Result<Option<MemoryId>, MemoryApplicationError>;

    /// Every active entry of the scope.
    fn active_entries(&self, scope: &Scope) -> Result<Vec<MemoryEntry>, MemoryApplicationError>;

    /// The pinned active entries of every scope, the newest pin first.
    fn pinned_entries(&self) -> Result<Vec<MemoryEntry>, MemoryApplicationError>;

    fn active_count(&self, scope: &Scope) -> Result<usize, MemoryApplicationError>;

    /// Proposed entries, changes, and removals in the scope.
    fn waiting_count_in(&self, scope: &Scope) -> Result<usize, MemoryApplicationError>;

    /// Proposed entries, changes, and removals of the agent in every scope.
    fn waiting_count_of(&self, agent_id: &str) -> Result<usize, MemoryApplicationError>;

    /// How often agents replaced the entry after `since`.
    fn agent_replaces_after(
        &self,
        id: MemoryId,
        since: Timestamp,
    ) -> Result<usize, MemoryApplicationError>;

    /// Keeps a new entry and its first version.
    fn insert(&self, entry: &MemoryEntry) -> Result<(), MemoryApplicationError>;

    /// Keeps the time of the last read of an entry, and says whether that took
    /// a flag away.
    fn mark_read(&self, id: MemoryId, at: Timestamp) -> Result<bool, MemoryApplicationError>;

    /// Makes `version` the current one of an entry.
    fn replace(&self, id: MemoryId, version: &EntryVersion) -> Result<(), MemoryApplicationError>;

    fn propose(&self, proposal: &Proposal) -> Result<(), MemoryApplicationError>;

    /// The kept versions of every entry of the scope that the agent wrote a
    /// version of since the time.
    fn versions_written_since(
        &self,
        scope: &Scope,
        agent_id: &str,
        since: Timestamp,
    ) -> Result<HashMap<MemoryId, Vec<EntryVersion>>, MemoryApplicationError>;

    /// The agents and temps that wrote in the scope, each as it was at its
    /// latest write, by name.
    fn writers(&self, scope: &Scope) -> Result<Vec<Author>, MemoryApplicationError>;

    fn check_state(&self, scope: &Scope) -> Result<CheckState, MemoryApplicationError>;

    /// Switches the daily check; off removes its flags.
    fn switch_check(&self, scope: &Scope, is_on: bool) -> Result<(), MemoryApplicationError>;

    /// The flags of every entry of the scope.
    fn flags_in(&self, scope: &Scope) -> Result<Vec<Flag>, MemoryApplicationError>;

    fn flags_of(&self, id: MemoryId) -> Result<Vec<Flag>, MemoryApplicationError>;

    /// The active entries of the scope as the check looks at them.
    fn checked_entries(&self, scope: &Scope) -> Result<Vec<CheckedEntry>, MemoryApplicationError>;

    /// Active entries whose source the office has not looked at.
    fn unseen_sources(&self, at_most: usize) -> Result<Vec<UnseenSource>, MemoryApplicationError>;

    /// Keeps whether the source is a file, unless the entry has another source
    /// by now.
    fn keep_look(
        &self,
        id: MemoryId,
        source: &str,
        is_file: bool,
    ) -> Result<(), MemoryApplicationError>;

    /// Makes these the flags of the scope. One that was there keeps its time.
    fn keep_check(&self, scope: &Scope, result: &CheckResult)
    -> Result<(), MemoryApplicationError>;

    /// Runs changes of the person in their order, all of them or none.
    fn apply(&self, steps: &[EntryStep]) -> Result<(), MemoryApplicationError>;

    /// Every scope that has an entry.
    fn scopes(&self) -> Result<Vec<Scope>, MemoryApplicationError>;

    /// The entries of the scope in every state.
    fn entry_count(&self, scope: &Scope) -> Result<usize, MemoryApplicationError>;

    /// Removes every entry of the scope with its versions and proposals.
    fn delete_scope(&self, scope: &Scope) -> Result<(), MemoryApplicationError>;

    /// Every entry of the scope in every state.
    fn listed_entries(&self, scope: &Scope) -> Result<Vec<ListedEntry>, MemoryApplicationError>;

    /// Every change and removal that was proposed in the scope.
    fn proposals_in(&self, scope: &Scope) -> Result<Vec<Proposal>, MemoryApplicationError>;

    /// Each title that an active entry had before the one of now, once with
    /// the last time that it gave it up.
    fn earlier_titles(&self) -> Result<Vec<EarlierTitle>, MemoryApplicationError>;

    fn news(&self, scope: &Scope) -> Result<ScopeNews, MemoryApplicationError>;

    /// Keeps the number of the newest write that the person has seen, never a
    /// lower one than before.
    fn mark_seen(&self, scope: &Scope, change: i64) -> Result<(), MemoryApplicationError>;

    /// Replaces values in the texts of every entry, version, and proposal in
    /// every state, within the rules of 0100/D10, and says how many changed.
    fn replace_values(
        &self,
        replace: &dyn Fn(&str) -> String,
    ) -> Result<usize, MemoryApplicationError>;
}
