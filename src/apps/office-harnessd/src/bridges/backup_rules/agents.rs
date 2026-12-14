// SPDX-License-Identifier: AGPL-3.0-or-later

//! Agent rules: name, command, folder, and the office additions (flags,
//! environment names, startup prompt). The place in the tree is `tree.rs`.

use agent_domain::errors::AgentError;
use agent_domain::value_objects::{AgentCommand, DisplayName, EnvEntry, OfficeAdditions};
use backup_domain::{Agent, OfficeDocument, Refusal, is_absolute_on_some_system};

use super::names::{UniqueNames, record_of};
use super::projects::{ABSOLUTE_PATH_REASON, name_reason};

const SECTION: &str = "agents";

/// # Errors
/// The `Refusal` of the first agent that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut names = UniqueNames::new(SECTION);
    for (index, record) in document.agents.iter().enumerate() {
        let place = record_of(SECTION, index);
        let name = DisplayName::parse("agent name", &record.name)
            .map_err(|error| Refusal::new(&place, "name", name_reason(&error)))?;
        AgentCommand::parse(&record.command)
            .map_err(|_| Refusal::new(&place, "command", "must not be blank"))?;
        check_folder(record).map_err(|reason| Refusal::new(&place, "working_folder", reason))?;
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

/// The folder rules of a new agent, with a folder that is absolute on some
/// system: the file may come from a machine that runs another system.
fn check_folder(record: &Agent) -> Result<(), &'static str> {
    match &record.working_folder {
        None if record.project.is_none() => Err("needs a working folder or a project"),
        Some(folder) if !is_absolute_on_some_system(folder) => Err(ABSOLUTE_PATH_REASON),
        _ => Ok(()),
    }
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
