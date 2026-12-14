// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use crate::errors::AgentError;
use crate::value_objects::{DisplayName, ProjectId};

/// A named folder that agents work in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: ProjectId,
    pub name: DisplayName,
    pub folder: PathBuf,
}

impl Project {
    /// # Errors
    /// `RelativePath` when the folder is not absolute.
    pub fn new(id: ProjectId, name: DisplayName, folder: PathBuf) -> Result<Self, AgentError> {
        if !folder.is_absolute() {
            return Err(AgentError::RelativePath {
                field: "project folder",
            });
        }
        Ok(Self::stored(id, name, folder))
    }

    /// A project as the office stored it. Its folder is not judged again: an
    /// import may bring a folder of another system (0061).
    #[must_use]
    pub fn stored(id: ProjectId, name: DisplayName, folder: PathBuf) -> Self {
        Self { id, name, folder }
    }
}
