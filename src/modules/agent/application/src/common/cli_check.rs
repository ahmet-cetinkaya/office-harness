// SPDX-License-Identifier: AGPL-3.0-or-later

//! The CLI check of the first-run setup (0078 D3): the sign-in check of a
//! start (0019), run for a command before any agent exists. It plans, runs,
//! and reads the status command with the code that a start uses, so no rule of
//! a start changes.

use std::sync::Arc;
use std::time::Duration;

use agent_domain::value_objects::AgentCommand;

use crate::common::command_line::split_command;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{CheckHost, CliAdapters, StatusCommandRunner};
use crate::common::models::StatusRun;
use crate::common::sign_in_check::{
    NoAnswerReason, NotSignedInSource, SignInAnswer, answer, not_signed_in_reason_at_setup,
};
use crate::common::sign_in_checker::has_other_arguments;

const REASON_NO_KNOWN_CHECK: &str = "no_known_check";
const REASON_OWN_ARGUMENTS: &str = "own_arguments";
const REASON_KEY_VARIABLE: &str = "sign_in_key_set";
const REASON_TIMED_OUT: &str = "timed_out";
const REASON_COULD_NOT_RUN: &str = "could_not_run";
const REASON_UNCLEAR: &str = "unclear";

/// How the check ended, as the wire names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliCheckOutcome {
    SignedIn,
    NotSignedIn,
    CannotCheck,
    NotFound,
}

impl CliCheckOutcome {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SignedIn => "signed_in",
            Self::NotSignedIn => "not_signed_in",
            Self::CannotCheck => "cannot_check",
            Self::NotFound => "not_found",
        }
    }
}

/// The answer of one check. `reason` is the sentence of a not-signed-in
/// answer, with the one quoted line (0019/FR-007), or the word that says why
/// no check could tell; it is `None` when the CLI is signed in or not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliCheckResult {
    pub outcome: CliCheckOutcome,
    pub program: String,
    pub reason: Option<String>,
}

impl CliCheckResult {
    fn new(outcome: CliCheckOutcome, program: &str, reason: Option<String>) -> Self {
        Self {
            outcome,
            program: program.to_owned(),
            reason,
        }
    }

    fn cannot_check(program: &str, reason: &str) -> Self {
        Self::new(
            CliCheckOutcome::CannotCheck,
            program,
            Some(reason.to_owned()),
        )
    }
}

/// Checks whether the CLI that a command names is installed and signed in.
#[derive(Clone)]
pub struct CliCheck {
    adapters: Arc<dyn CliAdapters>,
    status_commands: Arc<dyn StatusCommandRunner>,
    host: Arc<dyn CheckHost>,
    timeout: Duration,
}

impl CliCheck {
    #[must_use]
    pub fn new(
        adapters: Arc<dyn CliAdapters>,
        status_commands: Arc<dyn StatusCommandRunner>,
        host: Arc<dyn CheckHost>,
        timeout: Duration,
    ) -> Self {
        Self {
            adapters,
            status_commands,
            host,
            timeout,
        }
    }

    /// # Errors
    /// `Invalid` when the command is empty or cannot be split, as
    /// `agent.create` refuses it.
    pub fn check(&self, command_text: &str) -> Result<CliCheckResult, ApplicationError> {
        let command = AgentCommand::parse(command_text)?;
        let (program, fixed_arguments) = split_command(&command)?;
        let folder = self.host.check_folder();
        if !self.host.finds_program(&program, &folder) {
            return Ok(CliCheckResult::new(
                CliCheckOutcome::NotFound,
                &program,
                None,
            ));
        }
        let sign_in = self.adapters.for_program(&program).sign_in();
        let Some(status) = sign_in.status else {
            return Ok(CliCheckResult::cannot_check(
                &program,
                REASON_NO_KNOWN_CHECK,
            ));
        };
        if has_other_arguments(&program, &fixed_arguments) {
            return Ok(CliCheckResult::cannot_check(&program, REASON_OWN_ARGUMENTS));
        }
        let run = StatusRun {
            program: program.clone(),
            arguments: status
                .arguments
                .iter()
                .map(|&argument| argument.to_owned())
                .collect(),
            working_folder: folder,
            environment_additions: Vec::new(),
            key_variables: status.key_variables,
            timeout: self.timeout,
        };
        let result = self.status_commands.run(&run);
        Ok(match answer(&result, &status, self.timeout) {
            SignInAnswer::SignedIn => {
                CliCheckResult::new(CliCheckOutcome::SignedIn, &program, None)
            }
            SignInAnswer::NotSignedIn { line } => CliCheckResult::new(
                CliCheckOutcome::NotSignedIn,
                &program,
                Some(not_signed_in_reason_at_setup(
                    &sign_in,
                    NotSignedInSource::StatusCommand {
                        command: &status,
                        has_model_options: !fixed_arguments.is_empty(),
                    },
                    &line,
                )),
            ),
            SignInAnswer::NotChecked => CliCheckResult::cannot_check(&program, REASON_KEY_VARIABLE),
            SignInAnswer::NoAnswer(reason) => {
                CliCheckResult::cannot_check(&program, no_answer_word(&reason))
            }
        })
    }
}

/// The word of a check that gave no answer. A change of the agent during the
/// check belongs to a start; no agent exists here, so it reads as unclear.
const fn no_answer_word(reason: &NoAnswerReason) -> &'static str {
    match reason {
        NoAnswerReason::TimedOut(_) => REASON_TIMED_OUT,
        NoAnswerReason::CouldNotRun(_) => REASON_COULD_NOT_RUN,
        NoAnswerReason::Unclear | NoAnswerReason::AgentChanged => REASON_UNCLEAR,
    }
}

#[cfg(test)]
#[path = "cli_check.tests.rs"]
mod tests;
