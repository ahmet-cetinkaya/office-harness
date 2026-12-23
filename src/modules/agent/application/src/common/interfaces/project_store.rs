// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use agent_domain::entities::Project;
use agent_domain::value_objects::{DisplayName, ProjectId};

use crate::common::errors::PortError;

/// The stored projects.
pub trait ProjectStore: Send + Sync {
    /// # Errors
    /// `Duplicate` when another project has the name, ignoring case.
    fn insert(&self, project: &Project) -> Result<(), PortError>;

    /// # Errors
    /// `Storage`.
    fn find(&self, id: ProjectId) -> Result<Option<Project>, PortError>;

    /// # Errors
    /// `Storage`.
    fn list(&self) -> Result<Vec<Project>, PortError>;

    /// Gives the project a new name.
    ///
    /// # Errors
    /// `Duplicate` when another project has the name, ignoring case, and
    /// `NotFound` when the project does not exist.
    fn rename(&self, id: ProjectId, name: &DisplayName) -> Result<(), PortError>;

    /// Gives the project another folder while its folder is still `current`,
    /// and answers whether it was. Each session of an agent that starts in
    /// that folder and has no stored folder gets `current` first, so it never
    /// looks as if it started in the new one (0037/FR-007).
    ///
    /// # Errors
    /// `NotFound` when the project does not exist.
    fn set_folder(&self, id: ProjectId, current: &Path, folder: &Path) -> Result<bool, PortError>;

    /// # Errors
    /// `ProjectInUse`, naming the agents and teams, when agents or teams still use the project,
    /// and `NotFound` when it does not exist.
    fn delete(&self, id: ProjectId, team_names: &[String]) -> Result<(), PortError>;
}
