// SPDX-License-Identifier: AGPL-3.0-or-later

//! Project rules: the name rule of agents and projects, and a folder that is
//! absolute on some system. The folder is never looked up: it may be on
//! another machine, and that machine may run another system.

use agent_domain::errors::AgentError;
use agent_domain::value_objects::DisplayName;
use backup_domain::{OfficeDocument, Refusal, is_absolute_on_some_system};

use super::names::{UniqueNames, record_of};

const SECTION: &str = "projects";
pub const ABSOLUTE_PATH_REASON: &str = "must be an absolute path";

/// # Errors
/// The `Refusal` of the first project that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut names = UniqueNames::new(SECTION);
    for (index, record) in document.projects.iter().enumerate() {
        let place = record_of(SECTION, index);
        let name = DisplayName::parse("project name", &record.name)
            .map_err(|error| Refusal::new(&place, "name", name_reason(&error)))?;
        if !is_absolute_on_some_system(&record.folder) {
            return Err(Refusal::new(&place, "folder", ABSOLUTE_PATH_REASON));
        }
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
