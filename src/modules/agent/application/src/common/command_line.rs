// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::AgentCommand;

use crate::common::errors::ApplicationError;

/// Splits the command text into the program and its fixed arguments (the rule
/// lives in the domain, so a definition change and a start read a command the
/// same way).
///
/// # Errors
/// `Invalid` for a quote that is never closed, or a command whose first
/// word is empty.
pub fn split_command(command: &AgentCommand) -> Result<(String, Vec<String>), ApplicationError> {
    Ok(agent_domain::services::split_command(command)?)
}

#[cfg(test)]
#[path = "command_line.tests.rs"]
mod tests;
