// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

use agent_application::common::interfaces::{CheckHost, StatusCommandRunner};
use agent_application::common::models::{StatusRun, StatusRunResult};
use agent_domain::value_objects::RESERVED_ENV_PREFIX;
use agent_infrastructure::services::{Environment, run_status_command};
use terminal_domain::services::{first_batch_refusal, is_batch_script};

use super::terminal_launcher::{PrepareRequest, TerminalLauncher};

/// The variables that name the home folder of the OS user.
const HOME_VARIABLES: [&str; 2] = ["HOME", "USERPROFILE"];

/// The agent module's `StatusCommandRunner`: the status command gets the
/// program and the login environment that the agent's session would get,
/// with its office additions (0019 D7). The office's own variables, the
/// agent-call credential among them, never reach it: the credential is only
/// issued later, for the session, and every reserved name is dropped here.
/// A batch script that cannot receive the command safely is not run at all,
/// by the rule that refuses the same line for a session.
///
/// It also serves the CLI check of the first-run setup (0078): it finds a
/// program as a start does, and the check runs in the home folder of the OS
/// user.
pub struct StatusCommandBridge {
    launcher: TerminalLauncher,
}

impl StatusCommandBridge {
    #[must_use]
    pub fn new(launcher: TerminalLauncher) -> Self {
        Self { launcher }
    }
}

impl StatusCommandRunner for StatusCommandBridge {
    fn run(&self, run: &StatusRun) -> StatusRunResult {
        let prepared = match self.launcher.prepare(&PrepareRequest {
            program: run.program.clone(),
            working_folder: run.working_folder.clone(),
            additions: run.environment_additions.clone(),
        }) {
            Ok(prepared) => prepared,
            Err(error) => return StatusRunResult::CouldNotRun(error.to_string()),
        };
        let environment: Environment = prepared
            .environment
            .into_iter()
            .filter(|(name, _)| !name.starts_with(RESERVED_ENV_PREFIX))
            .collect();
        // A key in the login environment can sign the CLI in where its status
        // command may not see it (0019/FR-010): no run, the start goes on.
        let sets_key = run.key_variables.iter().any(|name| {
            environment
                .get(*name)
                .is_some_and(|value| !value.is_empty())
        });
        if sets_key {
            return StatusRunResult::Skipped;
        }
        let program = prepared.program.to_string_lossy();
        if refuses_unsafe_batch(&program, &run.arguments) {
            return StatusRunResult::UnsafeBatch;
        }
        run_status_command(
            &prepared.program,
            &run.arguments,
            &run.working_folder,
            &environment,
            run.timeout,
        )
    }
}

impl CheckHost for StatusCommandBridge {
    fn finds_program(&self, program: &str, working_folder: &Path) -> bool {
        self.launcher
            .prepare(&PrepareRequest {
                program: program.to_owned(),
                working_folder: working_folder.to_path_buf(),
                additions: Vec::new(),
            })
            .is_ok()
    }

    fn check_folder(&self) -> PathBuf {
        home_folder()
    }
}

/// The home folder of the OS user, where a command runs that belongs to no
/// agent.
pub(super) fn home_folder() -> PathBuf {
    HOME_VARIABLES
        .iter()
        .find_map(|name| std::env::var_os(name).filter(|value| !value.is_empty()))
        .map_or_else(std::env::temp_dir, PathBuf::from)
}

/// True when `program` is a batch script and it or one of `arguments` holds
/// a character that `cmd.exe` cannot receive safely.
fn refuses_unsafe_batch(program: &str, arguments: &[String]) -> bool {
    is_batch_script(program) && first_batch_refusal(program, arguments).is_some()
}

#[cfg(test)]
#[path = "status_command_bridge.tests.rs"]
mod tests;
