// SPDX-License-Identifier: AGPL-3.0-or-later

//! The git side of the branch comparison (0062): the agent's branch against
//! its recorded base, read again on every call, with every run a read run
//! of the office's git runner.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use agent_application::common::interfaces::FileViewError;
use agent_application::common::models::{
    BaseKind, BranchComparison, CappedCount, Compared, ComparedTip, DiffState, FileDiff,
};
use agent_application::common::worktree_link::{is_linked_worktree, linked_git_folder};
use agent_domain::services::{
    BINARY_PREFIX_BYTES, COUNT_CAP, MAX_STATUS_OUTPUT_BYTES, RelativePath, is_binary,
};
use agent_domain::value_objects::{AgentWorktree, is_commit_id};

use crate::services::folder_reader::now;
use crate::services::git_parsing::{
    DiffBody, RawRecord, SUBMODULE_MODE, diff_body, diff_names_only, joined_file_sections,
    names_other_changes, parse_raw,
};
use crate::services::git_reader::{
    DIFF_OPTIONS, Repository, STATUS_TOO_LARGE, changed_file, failed_or_too_large, file_diff,
    listed_files, open_repository, text_diff,
};
use crate::services::git_runner::{GitFailure, LazyGitRunner, STDOUT_LIMIT_BYTES};

const NOT_THE_WORKTREE: &str = "the folder is not the worktree that the office made for this agent";
const HEAD_UNREADABLE: &str = "git cannot read the commit of the checkout";
const HEAD: &str = "HEAD";
const UNREADABLE_ANSWER: &str = "git answered in a form the office cannot read";
const BASE_MISSING: &str = "the base cannot be found";
const NO_SHARED_HISTORY: &str = "the base and the tip have no shared history";
const NO_COMMIT: &str = "the checkout has no commit";
/// Git reads a path as a folder prefix too, so the diff of such a file
/// would carry the files of that folder, past their own secret rule (OD-18).
pub(crate) const CHANGED_FOLDER_REFUSAL: &str =
    "this file has the name of a changed folder, so its diff is not shown alone";
/// The options of the one diff of a comparison: lines are always shown as
/// text with three lines of context and fixed prefixes, and a submodule is
/// shown by its commits, so no setting changes the text or starts git
/// inside a submodule (D7).
const PINNED_DIFF_OPTIONS: [&str; 5] = [
    "--text",
    "--unified=3",
    "--src-prefix=a/",
    "--dst-prefix=b/",
    "--submodule=short",
];
/// The file type bits of a git mode.
const FILE_TYPE_MASK: u32 = 0o170_000;
const OCTAL: u32 = 8;
/// A side of a change that does not exist has this blob id, all zeros.
const MISSING_SIDE: char = '0';
const BRANCH_REF_PREFIX: &str = "refs/heads/";
const DOT_GIT: &str = ".git";
/// The file of a linked worktree's git folder that names the worktree's
/// `.git` file.
const GITDIR_FILE: &str = "gitdir";
/// Every run of the comparison: a replace reference could make the tip
/// read as the base and hide the agent's work (D17).
const NO_REPLACE_OBJECTS: &str = "--no-replace-objects";
/// One more than the cap, so a count above it shows.
const COUNT_LIMIT: usize = COUNT_CAP + 1;

/// Compares an agent's branch with its base, with git found on first use.
pub struct GitCompare {
    runner: Arc<LazyGitRunner>,
}

impl GitCompare {
    #[must_use]
    pub fn new(runner: Arc<LazyGitRunner>) -> Self {
        Self { runner }
    }

    /// The header and the files of the comparison, or the state that names
    /// why it cannot be made.
    ///
    /// # Errors
    /// `Failed` when the checkout is not the recorded worktree, or git is
    /// missing or does not answer.
    pub fn compare(
        &self,
        root: &Path,
        worktree: &AgentWorktree,
    ) -> Result<BranchComparison, FileViewError> {
        let comparer = self.open(root, worktree)?;
        let points = match comparer.points()? {
            Reading::Ready(points) => points,
            Reading::Stopped(stop) => return Ok(comparer.stopped_state(stop)),
        };
        let ahead = comparer.count(&points.base_id, &points.tip_id)?;
        let behind = comparer.count(&points.tip_id, &points.base_id)?;
        let records = comparer.changed_records(&points)?;
        let (files, more) = listed_files(records.into_iter().map(|record| record.change));
        Ok(BranchComparison::Compared(Compared {
            base: worktree.base.clone(),
            base_kind: comparer.base_kind(),
            tip_is_agent_branch: points.tip == ComparedTip::Branch(worktree.branch.clone()),
            tip: points.tip,
            agent_branch: worktree.branch.clone(),
            merge_base: points.merge_base,
            merge_base_ambiguous: points.merge_base_ambiguous,
            ahead,
            behind,
            files,
            more,
            read_at: now(),
        }))
    }

    /// The diff of one file of the comparison, found again for this call:
    /// the checks of `compare`, the full list, the folder check, the secret
    /// rule, the binary rule, then the diff (D8).
    ///
    /// # Errors
    /// As for `compare`; `Failed` when the comparison cannot be made now,
    /// or the file has the name of a changed folder.
    pub fn compare_diff(
        &self,
        root: &Path,
        worktree: &AgentWorktree,
        path: &RelativePath,
        reveal: bool,
    ) -> Result<FileDiff, FileViewError> {
        let comparer = self.open(root, worktree)?;
        let points = match comparer.points()? {
            Reading::Ready(points) => points,
            Reading::Stopped(stop) => return Err(FileViewError::Failed(stop.reason().to_owned())),
        };
        let path = path.to_text();
        let records = comparer.changed_records(&points)?;
        let Some(record) = records.iter().find(|record| record.change.path == path) else {
            return Ok(file_diff(&path, DiffState::None));
        };
        if names_other_changes(records.iter().map(|other| &other.change), &record.change) {
            return Err(FileViewError::Failed(CHANGED_FOLDER_REFUSAL.to_owned()));
        }
        if changed_file(record.change.clone()).secret && !reveal {
            return Ok(file_diff(&path, DiffState::Secret));
        }
        if comparer.has_binary_side(record)? {
            return Ok(file_diff(&path, DiffState::Binary));
        }
        comparer.file_diff(&points, record)
    }

    /// The repository of `root`, once the checkout is known to be the
    /// recorded worktree (D2).
    fn open<'a>(
        &'a self,
        root: &'a Path,
        worktree: &'a AgentWorktree,
    ) -> Result<Comparer<'a>, FileViewError> {
        if !is_linked_worktree(&worktree.folder, &worktree.repository) {
            return Err(not_the_worktree());
        }
        let repository = open_repository(&self.runner, root)?.ok_or_else(not_the_worktree)?;
        let comparer = Comparer {
            repository,
            worktree,
        };
        if !comparer.is_recorded_checkout()? {
            return Err(not_the_worktree());
        }
        Ok(comparer)
    }
}

/// The commits a comparison is made between, or the state that stops it.
enum Reading {
    Ready(Points),
    Stopped(Stop),
}

/// Why no comparison can be made (FR-005).
#[derive(Debug, Clone, Copy)]
enum Stop {
    NoCommit,
    BaseMissing,
    NoSharedHistory,
}

impl Stop {
    fn reason(self) -> &'static str {
        match self {
            Self::NoCommit => NO_COMMIT,
            Self::BaseMissing => BASE_MISSING,
            Self::NoSharedHistory => NO_SHARED_HISTORY,
        }
    }
}

struct Points {
    base_id: String,
    tip: ComparedTip,
    tip_id: String,
    merge_base: String,
    merge_base_ambiguous: bool,
}

/// The checkout as git reads it: a branch with or without a commit, or a
/// detached commit.
enum Head {
    Commit(ComparedTip, String),
    Unborn,
}

/// The repository of a checked worktree, and the record it is compared by.
struct Comparer<'a> {
    repository: Repository<'a>,
    worktree: &'a AgentWorktree,
}

impl Comparer<'_> {
    /// Every run of the comparison, with replace references off.
    fn run_bytes(&self, arguments: &[&str], stdout_limit: usize) -> Result<Vec<u8>, GitFailure> {
        let all: Vec<&str> = std::iter::once(NO_REPLACE_OBJECTS)
            .chain(arguments.iter().copied())
            .collect();
        self.repository.run_bytes(&all, stdout_limit)
    }

    fn run(&self, arguments: &[&str]) -> Result<String, GitFailure> {
        let output = self.run_bytes(arguments, STDOUT_LIMIT_BYTES)?;
        Ok(String::from_utf8_lossy(&output).into_owned())
    }

    fn first_line(&self, arguments: &[&str]) -> Result<String, FileViewError> {
        let output = self.run(arguments)?;
        Ok(output.lines().next().unwrap_or_default().to_owned())
    }

    /// True when the top of the repository is the worktree folder, the git
    /// folder is the one the folder's `.git` file names, and that git folder
    /// names the `.git` back: not a nested repository, not a `.git` file
    /// turned to another checkout (D2).
    fn is_recorded_checkout(&self) -> Result<bool, FileViewError> {
        let Some(folder) = canonical(&self.worktree.folder) else {
            return Ok(false);
        };
        let top = self.first_line(&["rev-parse", "--show-toplevel"])?;
        if canonical(Path::new(&top)).as_ref() != Some(&folder) {
            return Ok(false);
        }
        let git_folder = PathBuf::from(self.first_line(&["rev-parse", "--absolute-git-dir"])?);
        // A repository inside the folder can claim the folder as its work
        // tree; only the git folder the `.git` file names is the checkout.
        if canonical(&git_folder)
            != linked_git_folder(&folder).and_then(|linked| canonical(&linked))
        {
            return Ok(false);
        }
        let Ok(gitdir) = std::fs::read_to_string(git_folder.join(GITDIR_FILE)) else {
            return Ok(false);
        };
        let named = git_folder.join(gitdir.lines().next().unwrap_or_default());
        Ok(canonical(&named) == canonical(&folder.join(DOT_GIT)))
    }

    /// The answer of `compare` for a comparison that cannot be made.
    fn stopped_state(&self, stop: Stop) -> BranchComparison {
        let read_at = now();
        let base = self.worktree.base.clone();
        let base_kind = self.base_kind();
        match stop {
            Stop::NoCommit => BranchComparison::NoCommit { read_at },
            Stop::BaseMissing => BranchComparison::BaseMissing {
                base,
                base_kind,
                read_at,
            },
            Stop::NoSharedHistory => BranchComparison::NoSharedHistory {
                base,
                base_kind,
                read_at,
            },
        }
    }

    fn base_kind(&self) -> BaseKind {
        if is_commit_id(&self.worktree.base) {
            BaseKind::Commit
        } else {
            BaseKind::Branch
        }
    }

    /// The tip, the base, and their merge base, in the order of the states
    /// (D4): no commit, then a missing base, then no shared history.
    fn points(&self) -> Result<Reading, FileViewError> {
        let (tip, tip_id) = match self.head()? {
            Head::Commit(tip, tip_id) => (tip, tip_id),
            Head::Unborn => return Ok(Reading::Stopped(Stop::NoCommit)),
        };
        let Some(base_id) = self.base_id()? else {
            return Ok(Reading::Stopped(Stop::BaseMissing));
        };
        let merge_bases = match self.run(&["merge-base", "--all", &base_id, &tip_id]) {
            Ok(output) => output,
            Err(failure) if is_quiet_exit(&failure) => {
                return Ok(Reading::Stopped(Stop::NoSharedHistory));
            }
            Err(failure) => return Err(failure.into()),
        };
        let mut lines = merge_bases.lines();
        let merge_base = lines
            .next()
            .filter(|id| is_commit_id(id))
            .ok_or_else(|| FileViewError::Failed(UNREADABLE_ANSWER.to_owned()))?
            .to_owned();
        Ok(Reading::Ready(Points {
            base_id,
            tip,
            tip_id,
            merge_base,
            merge_base_ambiguous: lines.next().is_some(),
        }))
    }

    /// What HEAD names, and its commit.
    fn head(&self) -> Result<Head, FileViewError> {
        let branch = match self.run(&["symbolic-ref", "-q", HEAD]) {
            Ok(output) => output
                .lines()
                .next()
                .and_then(|name| name.strip_prefix(BRANCH_REF_PREFIX))
                .map(str::to_owned),
            Err(failure) if is_quiet_exit(&failure) => None,
            Err(failure) => return Err(failure.into()),
        };
        if let Some(id) = self.commit_of(HEAD)? {
            let tip = branch.map_or_else(|| ComparedTip::Detached(id.clone()), ComparedTip::Branch);
            return Ok(Head::Commit(tip, id));
        }
        // Only a branch that does not exist yet is a checkout with no
        // commit; any other HEAD that names no commit is broken.
        match branch {
            Some(name) if !self.has_branch(&name)? => Ok(Head::Unborn),
            _ => Err(FileViewError::Failed(HEAD_UNREADABLE.to_owned())),
        }
    }

    /// The commit the recorded base names, or `None` when it names none
    /// (D3). The name only ever follows `refs/heads/`, as an exact
    /// reference.
    fn base_id(&self) -> Result<Option<String>, FileViewError> {
        let id = if is_commit_id(&self.worktree.base) {
            self.worktree.base.clone()
        } else {
            let reference = format!("{BRANCH_REF_PREFIX}{}", self.worktree.base);
            match self.run(&["show-ref", "--verify", &reference]) {
                Ok(output) => output
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .to_owned(),
                Err(GitFailure::Exit(_)) => return Ok(None),
                Err(failure) => return Err(failure.into()),
            }
        };
        if !is_commit_id(&id) {
            return Ok(None);
        }
        self.commit_of(&id)
    }

    /// The commit `revision` peels to, or `None` when git names none.
    fn commit_of(&self, revision: &str) -> Result<Option<String>, FileViewError> {
        let peeled = format!("{revision}^{{commit}}");
        match self.run(&["rev-parse", "--verify", "--quiet", &peeled]) {
            Ok(output) => Ok(output.lines().next().map(str::to_owned)),
            Err(GitFailure::Exit(_)) => Ok(None),
            Err(failure) => Err(failure.into()),
        }
    }

    fn has_branch(&self, name: &str) -> Result<bool, FileViewError> {
        let reference = format!("{BRANCH_REF_PREFIX}{name}");
        match self.run(&["show-ref", "--verify", "--quiet", &reference]) {
            Ok(_) => Ok(true),
            Err(failure) if is_quiet_exit(&failure) => Ok(false),
            Err(failure) => Err(failure.into()),
        }
    }

    /// Every file inside the root that differs between the merge base and
    /// the tip, from the two trees only, so no uncommitted change enters
    /// (D6). Git limits it to the root and makes the paths relative.
    fn changed_records(&self, points: &Points) -> Result<Vec<RawRecord>, FileViewError> {
        let mut arguments = vec!["diff-tree", "-r", "-z", "--raw", "--no-abbrev"];
        arguments.extend(DIFF_OPTIONS);
        arguments.extend([
            points.merge_base.as_str(),
            points.tip_id.as_str(),
            "--",
            ".",
        ]);
        let output = self
            .run_bytes(&arguments, MAX_STATUS_OUTPUT_BYTES)
            .map_err(|failure| failed_or_too_large(failure, STATUS_TOO_LARGE))?;
        Ok(parse_raw(&output))
    }

    /// True when the first 8,000 bytes of either side hold a zero byte. The
    /// rule reads the content, so no attribute or setting decides it, and
    /// only the start of each blob is read (FR-004). A missing side and a
    /// submodule have no content.
    fn has_binary_side(&self, record: &RawRecord) -> Result<bool, FileViewError> {
        let sides = [
            (&record.old_mode, &record.old_blob),
            (&record.new_mode, &record.new_blob),
        ];
        for (mode, blob) in sides {
            if mode == SUBMODULE_MODE || blob.chars().all(|digit| digit == MISSING_SIDE) {
                continue;
            }
            // The rule of a full commit id: only full lowercase hex reaches git.
            if !is_commit_id(blob) {
                return Err(FileViewError::Failed(UNREADABLE_ANSWER.to_owned()));
            }
            let start = self.repository.run_prefix(
                &[NO_REPLACE_OBJECTS, "cat-file", "blob", blob],
                BINARY_PREFIX_BYTES,
            )?;
            if is_binary(&start) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The change text of one record between the merge base and the tip,
    /// without git's header lines, as `agent.files.diff` sends it (D7).
    fn file_diff(&self, points: &Points, record: &RawRecord) -> Result<FileDiff, FileViewError> {
        let path = &record.change.path;
        let mut arguments = vec!["diff"];
        arguments.extend(PINNED_DIFF_OPTIONS);
        arguments.extend(DIFF_OPTIONS);
        arguments.extend([
            points.merge_base.as_str(),
            points.tip_id.as_str(),
            "--",
            path,
        ]);
        arguments.extend(record.change.old_path.as_deref());
        let output = match self.run_bytes(&arguments, STDOUT_LIMIT_BYTES) {
            Ok(output) => output,
            Err(GitFailure::OutputTooLarge(size)) => {
                return Ok(FileDiff {
                    size: u64::try_from(size).ok(),
                    ..file_diff(path, DiffState::TooLarge)
                });
            }
            Err(failure) => return Err(failure.into()),
        };
        // The section count alone would pass one file of another name, for
        // instance a folder that git matched through its own unicode
        // normalization, so the names in the headers are checked too.
        let names: Vec<&str> = std::iter::once(path.as_str())
            .chain(record.change.old_path.as_deref())
            .collect();
        if !diff_names_only(&output, &names) {
            return Err(FileViewError::Failed(CHANGED_FOLDER_REFUSAL.to_owned()));
        }
        let output = joined_file_sections(&output, file_sections(record))
            .ok_or_else(|| FileViewError::Failed(CHANGED_FOLDER_REFUSAL.to_owned()))?;
        Ok(match diff_body(&output) {
            DiffBody::Empty => file_diff(path, DiffState::None),
            DiffBody::Binary => file_diff(path, DiffState::Binary),
            DiffBody::Text(start) => text_diff(path, &output[start..]),
        })
    }

    /// The commits `to` holds and `from` lacks, for the whole repository
    /// (D5).
    fn count(&self, from: &str, to: &str) -> Result<CappedCount, FileViewError> {
        let range = format!("{from}..{to}");
        let limit = format!("--max-count={COUNT_LIMIT}");
        let output = self.run(&["rev-list", "--count", &limit, &range, "--"])?;
        let count: usize = output
            .trim()
            .parse()
            .map_err(|_| FileViewError::Failed(UNREADABLE_ANSWER.to_owned()))?;
        Ok(CappedCount {
            count: count.min(COUNT_CAP),
            is_more: count > COUNT_CAP,
        })
    }
}

/// git's exit with no reason: a quiet "no" (`-q`, `--quiet`, or
/// `merge-base` with no common commit). A run ended by a signal is not one.
fn is_quiet_exit(failure: &GitFailure) -> bool {
    matches!(failure, GitFailure::Exit(reason) if reason.is_empty())
}

/// How many file sections git prints for a record: two when both sides
/// exist with different file types (git's `T`, a file that became a link
/// or a submodule, or the reverse), else one.
fn file_sections(record: &RawRecord) -> usize {
    let file_type =
        |mode: &str| u32::from_str_radix(mode, OCTAL).unwrap_or_default() & FILE_TYPE_MASK;
    let (old_type, new_type) = (file_type(&record.old_mode), file_type(&record.new_mode));
    if old_type != 0 && new_type != 0 && old_type != new_type {
        2
    } else {
        1
    }
}

fn canonical(path: &Path) -> Option<PathBuf> {
    path.canonicalize().ok()
}

fn not_the_worktree() -> FileViewError {
    FileViewError::Failed(NOT_THE_WORKTREE.to_owned())
}

#[cfg(test)]
#[path = "git_compare.tests.rs"]
mod tests;
