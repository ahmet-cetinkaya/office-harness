// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::Arc;

use agent_domain::entities::{Agent, Project};
use agent_domain::value_objects::ProjectId;
use kernel::visible_text;
use thiserror::Error;

use crate::common::action_journal::ActionJournal;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, FolderCheck, ProjectStore};
use crate::common::lookup::require_project;
use crate::common::models::AgentAction;

/// What `project.set_folder` carries. `expected_folder` is the folder that
/// the asker saw.
#[derive(Debug, Clone)]
pub struct SetProjectFolderRequest {
    pub project_id: ProjectId,
    pub folder: PathBuf,
    pub expected_folder: PathBuf,
}

/// Why a folder change changed nothing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum FolderRefusal {
    #[error("the folder must be an absolute path")]
    Relative,
    #[error("this folder does not exist on this machine")]
    NotAFolder,
    /// The folder changed after the asker saw it.
    #[error("the folder of the project is now {current}")]
    Stale { current: String },
    #[error(transparent)]
    Other(#[from] ApplicationError),
}

/// The project after a save, and whether the save changed its folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFolderSaved {
    pub project: Project,
    pub is_changed: bool,
}

/// Gives a project another folder (`project.set_folder`, 0097/FR-001). It
/// touches no agent and no file: each agent that starts in the folder uses
/// the new one from its next start.
#[derive(Clone)]
pub struct SetProjectFolderHandler {
    projects: Arc<dyn ProjectStore>,
    agents: Arc<dyn AgentStore>,
    folders: Arc<dyn FolderCheck>,
    journal: ActionJournal,
}

impl SetProjectFolderHandler {
    #[must_use]
    pub fn new(
        projects: Arc<dyn ProjectStore>,
        agents: Arc<dyn AgentStore>,
        folders: Arc<dyn FolderCheck>,
        journal: ActionJournal,
    ) -> Self {
        Self {
            projects,
            agents,
            folders,
            journal,
        }
    }

    /// Saving the folder of now changes and records nothing.
    ///
    /// # Errors
    /// `Stale` when the stored folder is not `expected_folder`, `Relative`
    /// and `NotAFolder` for a folder that no agent could start in, and
    /// `Other` for a gone project or a storage failure.
    pub fn handle(
        &self,
        request: &SetProjectFolderRequest,
    ) -> Result<ProjectFolderSaved, FolderRefusal> {
        let project = require_project(&*self.projects, request.project_id)?;
        if project.folder != request.expected_folder {
            return Err(stale(&project));
        }
        if project.folder == request.folder {
            return Ok(ProjectFolderSaved {
                project,
                is_changed: false,
            });
        }
        self.check(&request.folder)?;
        let is_kept = self
            .projects
            .set_folder(project.id, &project.folder, &request.folder)
            .map_err(ApplicationError::from)?;
        if !is_kept {
            return Err(stale(&require_project(&*self.projects, project.id)?));
        }
        self.record(&project, &request.folder)?;
        Ok(ProjectFolderSaved {
            project: Project {
                folder: request.folder.clone(),
                ..project
            },
            is_changed: true,
        })
    }

    fn check(&self, folder: &Path) -> Result<(), FolderRefusal> {
        if !folder.is_absolute() {
            return Err(FolderRefusal::Relative);
        }
        if !self.folders.is_folder(folder) {
            return Err(FolderRefusal::NotAFolder);
        }
        Ok(())
    }

    /// One entry for each agent that starts in the folder, archived ones and
    /// temps included.
    fn record(&self, before: &Project, folder: &Path) -> Result<(), ApplicationError> {
        let detail = visible_text(&format!(
            "{}: from {} to {}",
            before.name,
            before.folder.display(),
            folder.display()
        ));
        for agent in self.agents.list()? {
            if starts_in(&agent, before.id) {
                self.journal.record_detailed(
                    agent.id,
                    AgentAction::ProjectFolderChange,
                    None,
                    Some(&detail),
                )?;
            }
        }
        Ok(())
    }
}

fn starts_in(agent: &Agent, project_id: ProjectId) -> bool {
    agent.project_id == Some(project_id) && agent.starts_in_project_folder()
}

fn stale(project: &Project) -> FolderRefusal {
    FolderRefusal::Stale {
        current: project.folder.display().to_string(),
    }
}

#[cfg(test)]
#[path = "set_project_folder_handler.tests.rs"]
mod tests;
