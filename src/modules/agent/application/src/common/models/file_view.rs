// SPDX-License-Identifier: AGPL-3.0-or-later

//! The answers of the read-only file view of an agent (0016).

use kernel::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Folder,
    File,
    Link,
    /// A pipe, a socket, or a device.
    Other,
}

/// Where a link leads, seen from the root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkTarget {
    Folder,
    File,
    Other,
    Outside,
    /// Missing, or a loop.
    Broken,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderEntry {
    pub name: String,
    pub kind: EntryKind,
    pub size: Option<u64>,
    pub secret: bool,
    pub target: Option<LinkTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderListing {
    pub root: String,
    pub path: String,
    pub entries: Vec<FolderEntry>,
    pub more: usize,
    pub read_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentState {
    Secret,
    TooLarge,
    Binary,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileContent {
    pub path: String,
    pub state: ContentState,
    pub size: u64,
    /// Only for `ContentState::Text`.
    pub bytes: Option<Vec<u8>>,
    pub read_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Modified,
    Added,
    Deleted,
    Renamed,
    TypeChanged,
    Untracked,
    Conflicted,
    Submodule,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub kind: ChangeKind,
    pub old_path: Option<String>,
    pub secret: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeList {
    pub repository: bool,
    pub files: Vec<ChangedFile>,
    pub more: usize,
    pub read_at: Timestamp,
    /// The full id of the last commit; `None` without a commit or outside a
    /// repository. A reference to the old side of the list names it.
    pub head: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffState {
    Secret,
    TooLarge,
    Binary,
    None,
    Diff,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub state: DiffState,
    /// The size of the diff, when known.
    pub size: Option<u64>,
    /// Only for `DiffState::Diff`.
    pub bytes: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitSummary {
    pub id: String,
    pub short_id: String,
    pub subject: String,
    pub author: String,
    pub time: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitPage {
    pub repository: bool,
    pub commits: Vec<CommitSummary>,
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitDetail {
    pub id: String,
    pub parents: Vec<String>,
    pub author: String,
    pub email: String,
    pub time: Timestamp,
    pub message: String,
    pub files: Vec<ChangedFile>,
    pub more: usize,
}

/// What the recorded base of an agent's worktree names (0062).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseKind {
    Branch,
    Commit,
}

/// A count of commits, exact up to `COUNT_CAP`; above it the count is the
/// cap and `is_more` is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CappedCount {
    pub count: usize,
    pub is_more: bool,
}

/// What the worktree has checked out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComparedTip {
    /// A branch, by its name without `refs/heads/`.
    Branch(String),
    /// A commit with no branch, by its full id.
    Detached(String),
}

/// A comparison of the agent's branch with its base that could be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compared {
    pub base: String,
    pub base_kind: BaseKind,
    pub tip: ComparedTip,
    pub agent_branch: String,
    pub tip_is_agent_branch: bool,
    pub merge_base: String,
    pub merge_base_ambiguous: bool,
    pub ahead: CappedCount,
    pub behind: CappedCount,
    pub files: Vec<ChangedFile>,
    pub more: usize,
    pub read_at: Timestamp,
}

/// The answer of `agent.files.compare`: the comparison, or the state that
/// names why it cannot be made (0062 FR-005).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchComparison {
    Compared(Compared),
    BaseMissing {
        base: String,
        base_kind: BaseKind,
        read_at: Timestamp,
    },
    NoSharedHistory {
        base: String,
        base_kind: BaseKind,
        read_at: Timestamp,
    },
    NoCommit {
        read_at: Timestamp,
    },
}
