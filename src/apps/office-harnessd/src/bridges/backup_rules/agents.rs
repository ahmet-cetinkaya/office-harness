// SPDX-License-Identifier: AGPL-3.0-or-later

//! Agent rules: name, command, folder, and the office additions (flags,
//! environment names, startup prompt). The place in the tree is `tree.rs`.

use std::path::PathBuf;

use agent_domain::entities::Agent;
use agent_domain::errors::AgentError;
use agent_domain::value_objects::{
    AgentCommand, DisplayName, EnvEntry, MachineId, OfficeAdditions, ProjectId,
};
use backup_domain::{OfficeDocument, Refusal};
use kernel::{AgentId, Timestamp};

use super::names::{UniqueNames, record_of};
use super::projects::name_reason;

const SECTION: &str = "agents";

/// # Errors
/// The `Refusal` of the first agent that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut names = UniqueNames::new(SECTION);
    for (index, record) in document.agents.iter().enumerate() {
        let place = record_of(SECTION, index);
        let name = DisplayName::parse("agent name", &record.name)
            .map_err(|error| Refusal::new(&place, "name", name_reason(&error)))?;
        let command = AgentCommand::parse(&record.command)
            .map_err(|_| Refusal::new(&place, "command", "must not be blank"))?;
        Agent::new(
            AgentId::generate(),
            name.clone(),
            command,
            record.working_folder.as_ref().map(PathBuf::from),
            record.project.as_ref().map(|_| ProjectId::generate()),
            MachineId::generate(),
            Timestamp::from_unix_millis(record.created_at),
        )
        .map_err(|error| folder_refusal(&place, &error))?;
        check_additions(
            &record.flags,
            record.env_names.iter().map(String::as_str),
            record.startup_prompt.as_deref(),
        )
        .map_err(|(field, reason)| Refusal::new(&place, field, reason))?;
        names.add(index, name.uniqueness_key())?;
    }
    Ok(())
}

fn folder_refusal(place: &str, error: &AgentError) -> Refusal {
    let reason = match error {
        AgentError::RelativePath { .. } => "must be an absolute path",
        _ => "needs a working folder or a project",
    };
    Refusal::new(place, "working_folder", reason)
}

/// The office additions through the constructors of the agent module. The
/// error is the field and the reason, with no value; a template body uses the
/// same check.
///
/// # Errors
/// The field and the reason of the first rule that the additions break.
pub fn check_additions<'a>(
    flags: &[String],
    env_names: impl Iterator<Item = &'a str>,
    startup_prompt: Option<&str>,
) -> Result<(), (&'static str, &'static str)> {
    let mut env = Vec::new();
    for name in env_names {
        env.push(EnvEntry::parse(name, None).map_err(|error| match error {
            AgentError::ReservedEnvName { .. } => {
                ("env_names", "is a name reserved for the server")
            }
            _ => ("env_names", "is not a valid variable name"),
        })?);
    }
    OfficeAdditions::new(flags.to_vec(), env, startup_prompt.map(str::to_owned))
        .map(|_| ())
        .map_err(|error| match error {
            AgentError::EmptyFlag { .. } => ("flags", "must not be empty"),
            AgentError::ContainsNul { .. } => ("flags", "must not hold a NUL character"),
            _ => (
                "startup_prompt",
                "holds a control character other than tab and line feed",
            ),
        })
}
