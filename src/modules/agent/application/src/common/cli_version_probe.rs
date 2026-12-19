// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use agent_domain::value_objects::OfficeAdditions;

use crate::common::interfaces::StatusCommandRunner;
use crate::common::models::{CliVersion, StatusRun, StatusRunResult, UNSAFE_BATCH_TEXT};
use crate::common::sign_in_checker::environment_pairs;

/// How long the version check may run before the start runs as a general
/// command (0053/FR-001).
pub const VERSION_CHECK_TIMEOUT: Duration = Duration::from_secs(5);

const VERSION_ARGUMENT: &str = "--version";

/// What the version check of one start found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbedVersion {
    Found(CliVersion),
    /// As `Found`, for a version with a pre-release suffix as the CLI
    /// printed it: it counts as just below its release.
    FoundPreRelease(CliVersion, String),
    /// The check ran, or could not run, and gave no version; the text says
    /// what happened.
    NoVersion(String),
    TimedOut,
}

/// Asks a CLI for its version as the agent's session would run it: no
/// input, no terminal, and the process tree ends at the deadline. It runs
/// on the status command port, so the host gives it the program, the login
/// environment, and the same limits as the sign-in check (0053 D3).
#[derive(Clone)]
pub struct CliVersionProbe {
    runner: Arc<dyn StatusCommandRunner>,
}

impl CliVersionProbe {
    #[must_use]
    pub fn new(runner: Arc<dyn StatusCommandRunner>) -> Self {
        Self { runner }
    }

    /// Runs `program --version` in `working_folder` with the additions'
    /// variables. Nothing is kept: every call runs the program again.
    #[must_use]
    pub fn version(
        &self,
        program: &str,
        working_folder: &Path,
        additions: &OfficeAdditions,
    ) -> ProbedVersion {
        let run = StatusRun {
            program: program.to_owned(),
            arguments: vec![VERSION_ARGUMENT.to_owned()],
            working_folder: working_folder.to_path_buf(),
            environment_additions: environment_pairs(additions),
            // The host never skips this run for a sign-in key variable.
            key_variables: &[],
            timeout: VERSION_CHECK_TIMEOUT,
        };
        match self.runner.run(&run) {
            StatusRunResult::Ended { output, .. } => match CliVersion::first_in(&output) {
                Some(found) => match CliVersion::pre_release_suffix_in(&output) {
                    Some(suffix) => ProbedVersion::FoundPreRelease(found, suffix),
                    None => ProbedVersion::Found(found),
                },
                None => ProbedVersion::NoVersion(output),
            },
            StatusRunResult::TimedOut => ProbedVersion::TimedOut,
            StatusRunResult::CouldNotRun(text) => ProbedVersion::NoVersion(text),
            StatusRunResult::UnsafeBatch => ProbedVersion::NoVersion(UNSAFE_BATCH_TEXT.to_owned()),
            StatusRunResult::Skipped => {
                ProbedVersion::NoVersion("the check did not run".to_owned())
            }
        }
    }
}

#[cfg(test)]
#[path = "cli_version_probe.tests.rs"]
mod tests;
