// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::{
    ACTIVE_ENTRY_CAP, MemoryId, MemoryRule, REPLACE_CAP, ScopeKind, WAITING_PROPOSAL_CAP_PER_AGENT,
    WAITING_PROPOSAL_CAP_PER_SCOPE,
};
use thiserror::Error;

/// A number of 0100/FR-006 that a write would pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MemoryCap {
    #[error("a project or a team has at most {ACTIVE_ENTRY_CAP} active entries")]
    ActiveEntries,
    #[error("agents replace one entry at most {REPLACE_CAP} times in 24 hours")]
    Replaces,
    #[error("at most {WAITING_PROPOSAL_CAP_PER_AGENT} proposals of one agent wait for the person")]
    ProposalsOfAgent,
    #[error(
        "at most {WAITING_PROPOSAL_CAP_PER_SCOPE} proposals of a project or a team wait for the person"
    )]
    ProposalsOfScope,
}

/// What a memory use case can fail with; in each case nothing changed.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum MemoryApplicationError {
    #[error(transparent)]
    Invalid(#[from] MemoryRule),
    #[error("an active entry has this title: {entry_id}")]
    TitleTaken { entry_id: MemoryId },
    /// The caller read an older version.
    #[error("the entry changed; its current version is {current}")]
    VersionChanged { current: u32 },
    #[error("the entry is not active")]
    NotActive,
    /// Only an archived or a rejected entry can come back.
    #[error("the entry is neither archived nor rejected")]
    NotRestorable,
    /// Another decision came first.
    #[error("this proposal does not wait any more")]
    NotWaiting,
    #[error("a removal of this entry waits for the person already")]
    RemovalWaits,
    #[error("an agent reviews this memory already")]
    ReviewOpen,
    #[error("a removal has no words to edit")]
    NothingToEdit,
    #[error("the entry changed after this proposal was made")]
    ProposalOutdated,
    /// Also the answer for everything outside the reach of an agent, so that
    /// it cannot learn that it exists (0100/FR-002).
    #[error("no such project, team, or memory entry")]
    NotFound,
    #[error(transparent)]
    CapReached(#[from] MemoryCap),
    /// The person decides about a delete, or the delete runs.
    #[error("the person decides about deleting this {}", .0.as_str())]
    ScopeClosed(ScopeKind),
    #[error("storage failure: {message}")]
    Storage {
        message: String,
        /// True when the disk, not the request, is at fault.
        is_disk_failure: bool,
    },
}
