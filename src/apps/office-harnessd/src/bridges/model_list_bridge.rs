// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::time::Duration;

use agent_application::common::interfaces::ModelListRunner;
use agent_application::common::models::{ListedModel, ModelListFailure, ModelListProgram};
use agent_domain::value_objects::RESERVED_ENV_PREFIX;
use agent_infrastructure::services::{Environment, ListCommand, run_model_list_command};
use terminal_domain::services::is_batch_script;
use terminal_infrastructure::services::resolve_npm_shim;

use super::session_confinement::SessionConfinement;
use super::terminal_launcher::{PrepareRequest, PreparedProgram, TerminalLauncher};

const TIME_LIMIT: Duration = Duration::from_secs(10);
/// Keeps color codes out of the output; an own value of the person stays.
const NO_COLOR: (&str, &str) = ("NO_COLOR", "1");
/// Stops `cmd.exe` from running a program of its current folder.
const NO_PROGRAM_OF_CURRENT_FOLDER: (&str, &str) = ("NoDefaultCurrentDirectoryInExePath", "1");

/// The agent module's `ModelListRunner`: it finds the program as a start
/// finds it, runs it in the home folder of the OS user, never in a folder of
/// a project or an agent, and hides the private files from it as from a
/// session, or does not run it (0103/FR-007). The office's own variables never
/// reach it.
pub struct ModelListBridge {
    launcher: TerminalLauncher,
    confinement: Arc<SessionConfinement>,
}

impl ModelListBridge {
    #[must_use]
    pub fn new(launcher: TerminalLauncher, confinement: Arc<SessionConfinement>) -> Self {
        Self {
            launcher,
            confinement,
        }
    }
}

impl ModelListRunner for ModelListBridge {
    fn run(
        &self,
        listed: ModelListProgram,
        variables: &[(String, String)],
    ) -> Result<Vec<ListedModel>, ModelListFailure> {
        // Another folder could hold files that the program runs, so without a
        // home folder there is no list.
        let folder = std::env::home_dir()
            .filter(|folder| folder.is_absolute())
            .ok_or(ModelListFailure::EndedWithError)?;
        let prepared = self
            .launcher
            .prepare(&PrepareRequest {
                program: listed.program().to_owned(),
                working_folder: folder.clone(),
                additions: variables.to_vec(),
            })
            .map_err(|_| ModelListFailure::NotFound)?;
        let (program, arguments) = command_line(listed, &prepared);
        let (program, arguments) = self
            .confinement
            .hidden_command(&program, arguments)
            .map_err(|_| ModelListFailure::NotHidden)?;
        run_model_list_command(&ListCommand {
            listed,
            program: program.as_ref(),
            arguments: &arguments,
            folder: &folder,
            environment: &environment_of(prepared),
            time_limit: TIME_LIMIT,
        })
    }
}

/// The program and the arguments to run. The target of an npm shim runs
/// without `cmd.exe`, as in a session.
fn command_line(listed: ModelListProgram, prepared: &PreparedProgram) -> (String, Vec<String>) {
    let program = prepared.program.to_string_lossy().into_owned();
    let arguments: Vec<String> = listed
        .list_arguments()
        .iter()
        .map(|&argument| argument.to_owned())
        .collect();
    if cfg!(windows)
        && is_batch_script(&program)
        && let Some(target) = resolve_npm_shim(&program, &arguments, &prepared.environment)
    {
        return target;
    }
    (program, arguments)
}

fn environment_of(prepared: PreparedProgram) -> Environment {
    let mut environment: Environment = prepared
        .environment
        .into_iter()
        .filter(|(name, _)| !name.starts_with(RESERVED_ENV_PREFIX))
        .collect();
    for (name, value) in [NO_COLOR, NO_PROGRAM_OF_CURRENT_FOLDER] {
        environment
            .entry(name.to_owned())
            .or_insert_with(|| value.to_owned());
    }
    environment
}

#[cfg(test)]
#[path = "model_list_bridge.tests.rs"]
mod tests;
