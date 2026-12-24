// SPDX-License-Identifier: AGPL-3.0-or-later

//! Runs the list command of a program (0103/FR-007, FR-008): no shell, no
//! terminal, a null input, exactly the environment given, a deadline, and a
//! bounded output that stays in memory. What is left of its process group is
//! ended after a good end too.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use agent_application::common::models::{ListedModel, ModelListFailure, ModelListProgram};

use crate::services::bounded_child::{
    bounded_reader, end_tree, exited_output, own_process_group, wait_until,
};
use crate::services::helper_launch::NOT_STARTED_UNHIDDEN;
use crate::services::login_environment::Environment;
use crate::services::model_list_output::{ListOutput, read_models};

const OUTPUT_LIMIT_BYTES: usize = 4 * 1024 * 1024;

/// The command line that asks `listed` for its models, as the host found it.
#[derive(Debug, Clone, Copy)]
pub struct ListCommand<'a> {
    pub listed: ModelListProgram,
    pub program: &'a Path,
    pub arguments: &'a [String],
    pub folder: &'a Path,
    pub environment: &'a Environment,
    pub time_limit: Duration,
}

/// # Errors
/// Why the command gave no list.
pub fn run_model_list_command(
    command: &ListCommand<'_>,
) -> Result<Vec<ListedModel>, ModelListFailure> {
    let deadline = Instant::now() + command.time_limit;
    let mut child = Command::new(command.program);
    child
        .args(command.arguments)
        .current_dir(command.folder)
        .env_clear()
        .envs(command.environment)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    own_process_group(&mut child);
    let mut child = child
        .spawn()
        .map_err(|_| ModelListFailure::EndedWithError)?;
    let stdout = child
        .stdout
        .take()
        .map(|pipe| bounded_reader(pipe, OUTPUT_LIMIT_BYTES));
    let stderr = child
        .stderr
        .take()
        .map(|pipe| bounded_reader(pipe, OUTPUT_LIMIT_BYTES));
    if !wait_until(&mut child, deadline) {
        end_tree(&mut child);
        return Err(ModelListFailure::TimedOut);
    }
    let (stdout, stderr) = exited_output(&mut child, stdout.as_ref(), stderr.as_ref());
    end_tree(&mut child);
    let status = child.wait().map_err(|_| ModelListFailure::EndedWithError)?;
    let was_not_hidden =
        !status.success() && String::from_utf8_lossy(&stderr).contains(NOT_STARTED_UNHIDDEN);
    if was_not_hidden {
        return Err(ModelListFailure::NotHidden);
    }
    // A process that left the group can hold the pipe open, and then nobody
    // knows what the program printed.
    let Some((stdout, printed_bytes)) = stdout else {
        return Err(ModelListFailure::Unreadable);
    };
    if printed_bytes > OUTPUT_LIMIT_BYTES {
        return Err(ModelListFailure::Unreadable);
    }
    read_models(
        command.listed,
        &ListOutput {
            is_success: status.success(),
            stdout: &String::from_utf8_lossy(&stdout),
            stderr: &String::from_utf8_lossy(&stderr),
        },
    )
}

#[cfg(all(test, target_os = "linux"))]
#[path = "model_list_command.tests.rs"]
mod tests;
