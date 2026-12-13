// SPDX-License-Identifier: AGPL-3.0-or-later

//! Project rules: the name rule of agents and projects, and an absolute
//! folder. The folder is never looked up: it may be on another machine.

use std::path::PathBuf;

use agent_domain::entities::Project;
use agent_domain::errors::AgentError;
use agent_domain::value_objects::{DisplayName, ProjectId};
use backup_domain::{OfficeDocument, Refusal};

use super::names::{UniqueNames, record_of};

const SECTION: &str = "projects";

/// # Errors
/// The `Refusal` of the first project that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut names = UniqueNames::new(SECTION);
    for (index, record) in document.projects.iter().enumerate() {
        let place = record_of(SECTION, index);
        let name = DisplayName::parse("project name", &record.name)
            .map_err(|error| Refusal::new(&place, "name", name_reason(&error)))?;
        Project::new(
            ProjectId::generate(),
            name.clone(),
            PathBuf::from(&record.folder),
        )
        .map_err(|_| Refusal::new(&place, "folder", "must be an absolute path"))?;
        names.add(index, name.uniqueness_key())?;
    }
    Ok(())
}

/// The reason of a display name that the office refuses, without the name.
#[must_use]
pub fn name_reason(error: &AgentError) -> String {
    match error {
        AgentError::TooLong { max, .. } => format!("must have at most {max} characters"),
        _ => "must not be blank".to_owned(),
    }
}
