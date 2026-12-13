// SPDX-License-Identifier: AGPL-3.0-or-later

//! The git side of the branch comparison (0062): the agent's branch against
//! its recorded base, read again on every call, with every run a read run
//! of the office's git runner.

use std::path::Path;
use std::sync::Arc;

use agent_application::common::interfaces::FileViewError;
use agent_application::common::models::{BranchComparison, FileDiff};
use agent_domain::services::RelativePath;
use agent_domain::value_objects::AgentWorktree;

use crate::services::git_runner::LazyGitRunner;

const NOT_BUILT: &str = "the comparison is not built yet";

/// Compares an agent's branch with its base, with git found on first use.
pub struct GitCompare {
    runner: Arc<LazyGitRunner>,
}

impl GitCompare {
    #[must_use]
    pub fn new(runner: Arc<LazyGitRunner>) -> Self {
        Self { runner }
    }

    /// # Errors
    /// `Failed` until the comparison is built.
    pub fn compare(
        &self,
        _root: &Path,
        _worktree: &AgentWorktree,
    ) -> Result<BranchComparison, FileViewError> {
        let _ = &self.runner;
        Err(FileViewError::Failed(NOT_BUILT.to_owned()))
    }

    /// # Errors
    /// `Failed` until the comparison is built.
    #[expect(clippy::unused_self, reason = "the diff is built in a later step")]
    pub fn compare_diff(
        &self,
        _root: &Path,
        _worktree: &AgentWorktree,
        _path: &RelativePath,
        _reveal: bool,
    ) -> Result<FileDiff, FileViewError> {
        Err(FileViewError::Failed(NOT_BUILT.to_owned()))
    }
}
