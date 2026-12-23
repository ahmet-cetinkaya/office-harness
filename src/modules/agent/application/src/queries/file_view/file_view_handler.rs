// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Arc;

use agent_domain::entities::Agent;
use agent_domain::services::{MAX_SKIP, RelativePath};
use agent_domain::value_objects::{AgentWorktree, is_commit_id};
use kernel::AgentId;

use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, DiffRequest, FileView, ProjectStore, SessionStore};
use crate::common::lookup::{current_folder, refuse_archived, require_agent};
use crate::common::models::{
    BranchComparison, ChangeList, CommitDetail, CommitPage, FileContent, FileDiff, FolderListing,
};

const COMMIT_FORMAT: &str = "commit must be 40 or 64 lowercase hexadecimal characters";
const NO_OWN_WORKTREE: &str = "this agent has no own worktree";

/// The paths, commit, and reveal choice of one `agent.files.diff`, as the
/// request carries them.
#[derive(Debug, Clone, Copy)]
pub struct DiffQuestion<'a> {
    pub path: &'a str,
    pub old_path: Option<&'a str>,
    pub commit: Option<&'a str>,
    pub reveal: bool,
}

/// The read-only file view of one agent (`agent.files.*`, 0016): finds the
/// agent's current folder again on every call and asks the `FileView` port.
#[derive(Clone)]
pub struct FileViewHandler {
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    sessions: Arc<dyn SessionStore>,
    view: Arc<dyn FileView>,
}

impl FileViewHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
        sessions: Arc<dyn SessionStore>,
        view: Arc<dyn FileView>,
    ) -> Self {
        Self {
            agents,
            projects,
            sessions,
            view,
        }
    }

    /// Checks one path of a reference (0091/D13): the path form of every
    /// file read, and that the path stays inside the root through its links.
    /// A path that does not exist passes, so an old-side reference to a file
    /// that the working tree no longer holds can be sent.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent; `Invalid` for a path of a refused
    /// form; `Refused` for a path outside the root; `Internal` from the view.
    pub fn check_reference_path(
        &self,
        agent_id: AgentId,
        path: &str,
    ) -> Result<(), ApplicationError> {
        let path = RelativePath::parse("path", path)?;
        Ok(self.view.check_contained(&self.root_of(agent_id)?, &path)?)
    }

    /// # Errors
    /// `NotFound` for an unknown agent; `Invalid`, `Refused`, `Internal`
    /// from the view.
    pub fn list(&self, agent_id: AgentId, path: &str) -> Result<FolderListing, ApplicationError> {
        let path = RelativePath::parse_folder("path", path)?;
        Ok(self.view.list(&self.root_of(agent_id)?, &path)?)
    }

    /// # Errors
    /// As for `list`.
    pub fn read(
        &self,
        agent_id: AgentId,
        path: &str,
        reveal: bool,
    ) -> Result<FileContent, ApplicationError> {
        let path = RelativePath::parse("path", path)?;
        Ok(self.view.read(&self.root_of(agent_id)?, &path, reveal)?)
    }

    /// # Errors
    /// `NotFound` for an unknown agent; `Internal` from the view.
    pub fn changes(&self, agent_id: AgentId) -> Result<ChangeList, ApplicationError> {
        Ok(self.view.changes(&self.root_of(agent_id)?)?)
    }

    /// # Errors
    /// As for `list`; `Invalid` for a commit that is not a full commit id.
    pub fn diff(
        &self,
        agent_id: AgentId,
        question: &DiffQuestion<'_>,
    ) -> Result<FileDiff, ApplicationError> {
        let request = DiffRequest {
            path: RelativePath::parse("path", question.path)?,
            old_path: question
                .old_path
                .map(|old_path| RelativePath::parse("old_path", old_path))
                .transpose()?,
            commit: question.commit.map(full_commit_id).transpose()?,
            reveal: question.reveal,
        };
        Ok(self.view.diff(&self.root_of(agent_id)?, &request)?)
    }

    /// # Errors
    /// `NotFound` for an unknown agent; `Invalid` for a `skip` over
    /// 1,000,000; `Internal` from the view.
    pub fn history(&self, agent_id: AgentId, skip: u32) -> Result<CommitPage, ApplicationError> {
        if skip > MAX_SKIP {
            return Err(ApplicationError::Invalid(format!(
                "skip must be at most {MAX_SKIP}"
            )));
        }
        Ok(self.view.history(&self.root_of(agent_id)?, skip)?)
    }

    /// # Errors
    /// `NotFound` for an unknown agent; `Archived` for an archived one;
    /// `Invalid` for a commit that is not a full commit id or not one of the
    /// repository; `Internal` from the view.
    pub fn commit(
        &self,
        agent_id: AgentId,
        commit: &str,
    ) -> Result<CommitDetail, ApplicationError> {
        let commit = full_commit_id(commit)?;
        refuse_archived(&require_agent(&*self.agents, agent_id)?)?;
        Ok(self.view.commit(&self.root_of(agent_id)?, &commit)?)
    }

    /// The agent's branch against its recorded base (0062). The base, the
    /// branch, and the worktree come from the agent's record only.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent; `Invalid` for an agent without an
    /// own worktree; `Internal` from the view.
    pub fn compare(&self, agent_id: AgentId) -> Result<BranchComparison, ApplicationError> {
        let (root, worktree) = self.root_and_worktree(agent_id)?;
        Ok(self.view.compare(&root, &worktree)?)
    }

    /// The diff of one file of `compare`.
    ///
    /// # Errors
    /// As for `compare`; `Invalid` for a path that is not inside the root.
    pub fn compare_diff(
        &self,
        agent_id: AgentId,
        path: &str,
        reveal: bool,
    ) -> Result<FileDiff, ApplicationError> {
        let path = RelativePath::parse("path", path)?;
        let (root, worktree) = self.root_and_worktree(agent_id)?;
        Ok(self.view.compare_diff(&root, &worktree, &path, reveal)?)
    }

    /// The folder that the agent works in now.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Invalid` for an agent that has
    /// neither a working folder nor a project, and a store failure.
    pub fn root_of(&self, agent_id: AgentId) -> Result<PathBuf, ApplicationError> {
        let agent = require_agent(&*self.agents, agent_id)?;
        self.current_folder_of(&agent)
    }

    fn root_and_worktree(
        &self,
        agent_id: AgentId,
    ) -> Result<(PathBuf, AgentWorktree), ApplicationError> {
        let agent = require_agent(&*self.agents, agent_id)?;
        let worktree = agent
            .worktree
            .clone()
            .ok_or_else(|| ApplicationError::Invalid(NO_OWN_WORKTREE.to_owned()))?;
        Ok((self.current_folder_of(&agent)?, worktree))
    }

    fn current_folder_of(&self, agent: &Agent) -> Result<PathBuf, ApplicationError> {
        current_folder(&*self.sessions, &*self.projects, agent)
    }
}

/// A commit reaches git only in this form, so it can never read as an
/// option or a revision expression.
fn full_commit_id(text: &str) -> Result<String, ApplicationError> {
    if is_commit_id(text) {
        return Ok(text.to_owned());
    }
    Err(ApplicationError::Invalid(COMMIT_FORMAT.to_owned()))
}

#[cfg(test)]
#[path = "file_view_handler.tests.rs"]
mod tests;
