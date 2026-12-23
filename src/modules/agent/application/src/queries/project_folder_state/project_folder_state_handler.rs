// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::services::is_network_path;
use agent_domain::value_objects::ProjectId;

use crate::common::errors::ApplicationError;
use crate::common::interfaces::{FolderCheck, ProjectStore};
use crate::common::lookup::require_project;

/// Whether the folder of a project exists on this machine
/// (`project.folder_state`, 0097/FR-003).
#[derive(Clone)]
pub struct ProjectFolderStateHandler {
    projects: Arc<dyn ProjectStore>,
    folders: Arc<dyn FolderCheck>,
}

impl ProjectFolderStateHandler {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectStore>, folders: Arc<dyn FolderCheck>) -> Self {
        Self { projects, folders }
    }

    /// `None` for a network path, which is not looked at, so that showing a
    /// project contacts no host.
    ///
    /// # Errors
    /// `NotFound` for a gone project, or `Storage`.
    pub fn handle(&self, project_id: ProjectId) -> Result<Option<bool>, ApplicationError> {
        let folder = require_project(&*self.projects, project_id)?.folder;
        Ok((!is_network_path(&folder)).then(|| self.folders.is_folder(&folder)))
    }
}

#[cfg(test)]
#[path = "project_folder_state_handler.tests.rs"]
mod tests;
