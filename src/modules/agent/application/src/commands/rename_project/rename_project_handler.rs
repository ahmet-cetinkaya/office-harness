// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Project;
use agent_domain::errors::AgentError;
use agent_domain::value_objects::{DisplayName, ProjectId};
use kernel::NameRule;
use thiserror::Error;

use crate::common::errors::{ApplicationError, PortError};
use crate::common::interfaces::ProjectStore;
use crate::common::lookup::require_project;

const NAME_FIELD: &str = "project name";

/// What `project.rename` carries. `expected_name` is the name the window
/// showed when the field opened (0040 D2).
#[derive(Debug, Clone)]
pub struct RenameProjectRequest {
    pub project_id: ProjectId,
    pub name: String,
    pub expected_name: String,
}

/// Why a rename changed nothing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RenameRefusal {
    /// The new name breaks the name rule.
    #[error("{message}")]
    Name { rule: NameRule, message: String },
    /// The name changed after the window showed it.
    #[error("the project is now named {current}")]
    Stale { current: String },
    #[error(transparent)]
    Other(#[from] ApplicationError),
}

/// Renames a project (`project.rename`, 0040 FR-005).
#[derive(Clone)]
pub struct RenameProjectHandler {
    projects: Arc<dyn ProjectStore>,
}

impl RenameProjectHandler {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectStore>) -> Self {
        Self { projects }
    }

    /// # Errors
    /// `Name` for an empty, long, or taken name; `Stale` when the stored
    /// name is not `expected_name`; `Other` for a gone project or a storage
    /// failure.
    pub fn handle(&self, request: &RenameProjectRequest) -> Result<Project, RenameRefusal> {
        let project = require_project(&*self.projects, request.project_id)?;
        if project.name.as_str() != request.expected_name {
            return Err(RenameRefusal::Stale {
                current: project.name.to_string(),
            });
        }
        let name = DisplayName::parse(NAME_FIELD, &request.name).map_err(name_refusal)?;
        self.projects
            .rename(project.id, &name)
            .map_err(|error| taken_refusal(error, &name))?;
        Ok(Project { name, ..project })
    }
}

fn name_refusal(error: AgentError) -> RenameRefusal {
    let rule = match &error {
        AgentError::Empty { .. } => NameRule::Empty,
        AgentError::TooLong { .. } => NameRule::TooLong,
        _ => return RenameRefusal::Other(error.into()),
    };
    RenameRefusal::Name {
        rule,
        message: error.to_string(),
    }
}

fn taken_refusal(error: PortError, name: &DisplayName) -> RenameRefusal {
    match error {
        PortError::Duplicate { .. } => RenameRefusal::Name {
            rule: NameRule::Taken,
            message: format!("{NAME_FIELD} {name} is already used"),
        },
        other => RenameRefusal::Other(other.into()),
    }
}

#[cfg(test)]
#[path = "rename_project_handler.tests.rs"]
mod tests;
