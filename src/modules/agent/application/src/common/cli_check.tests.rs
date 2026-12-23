// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

use super::*;
use crate::common::models::StatusRunResult;
use crate::common::sign_in_check::SIGN_IN_TIMEOUT;
use crate::test_support::{FakeAdapters, FakeStatusCommands};

const SCRATCH_FOLDER: &str = "/scratch/home";

/// A machine where every program is found except the ones it lists.
#[derive(Default)]
struct FakeHost {
    missing: Vec<&'static str>,
}

impl CheckHost for FakeHost {
    fn finds_program(&self, program: &str, _working_folder: &Path) -> bool {
        !self.missing.contains(&program)
    }

    fn check_folder(&self) -> PathBuf {
        PathBuf::from(SCRATCH_FOLDER)
    }
}

fn check_with(host: FakeHost) -> (CliCheck, Arc<FakeStatusCommands>) {
    let runner = Arc::new(FakeStatusCommands::default());
    let check = CliCheck::new(
        Arc::new(FakeAdapters),
        Arc::clone(&runner) as Arc<dyn StatusCommandRunner>,
        Arc::new(host),
        SIGN_IN_TIMEOUT,
    );
    (check, runner)
}

fn ended(exit_code: i32, output: &str) -> StatusRunResult {
    StatusRunResult::Ended {
        exit_code: Some(exit_code),
        output: output.to_owned(),
    }
}

#[test]
fn a_status_command_that_exits_zero_is_signed_in_and_runs_in_the_check_folder() {
    let (check, runner) = check_with(FakeHost::default());

    let result = check.check("signin").expect("check");

    assert_eq!(
        result,
        CliCheckResult {
            outcome: CliCheckOutcome::SignedIn,
            program: "signin".to_owned(),
            reason: None,
        }
    );
    let runs = runner.runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].arguments, ["auth", "status"]);
    assert_eq!(runs[0].working_folder, PathBuf::from(SCRATCH_FOLDER));
    assert_eq!(runs[0].environment_additions, []);
    assert_eq!(runs[0].timeout, SIGN_IN_TIMEOUT);
}

#[test]
fn a_non_zero_exit_with_a_word_is_not_signed_in_and_quotes_one_visible_line() {
    let (check, runner) = check_with(FakeHost::default());
    let long_line = format!("Not logged in \u{1b}[31m{}", "x".repeat(300));
    runner.answer_with(ended(1, &format!("{{\n{long_line}\nmore")));

    let result = check.check("signin").expect("check");

    assert_eq!(result.outcome, CliCheckOutcome::NotSignedIn);
    let reason = result.reason.expect("reason");
    assert!(reason.starts_with("signin is not signed in"), "{reason}");
    assert!(
        reason.contains("in your own terminal, then choose \"Check again\"."),
        "{reason}"
    );
    assert!(!reason.contains("start the agent"), "{reason}");
    let quoted = reason.rsplit("It showed: ").next().expect("quoted line");
    assert!(quoted.chars().count() <= 200, "{quoted}");
    assert!(!quoted.contains('\u{1b}'), "{quoted:?}");
}

#[test]
fn a_status_command_that_gave_no_answer_cannot_be_checked_and_says_why() {
    let cases = [
        (StatusRunResult::TimedOut, "timed_out"),
        (
            StatusRunResult::CouldNotRun("spawn failed".to_owned()),
            "could_not_run",
        ),
        (StatusRunResult::UnsafeBatch, "could_not_run"),
        (ended(2, "something else"), "unclear"),
        (StatusRunResult::Skipped, "sign_in_key_set"),
    ];
    for (run_result, reason) in cases {
        let (check, runner) = check_with(FakeHost::default());
        runner.answer_with(run_result.clone());

        let result = check.check("signin").expect("check");

        assert_eq!(
            result.outcome,
            CliCheckOutcome::CannotCheck,
            "{run_result:?}"
        );
        assert_eq!(result.reason.as_deref(), Some(reason), "{run_result:?}");
    }
}

#[test]
fn a_cli_without_a_known_check_and_a_command_with_own_arguments_run_nothing() {
    let (check, runner) = check_with(FakeHost::default());

    let unknown = check.check("generic").expect("check");
    let own_arguments = check.check("signin --model x").expect("check");

    assert_eq!(unknown.outcome, CliCheckOutcome::CannotCheck);
    assert_eq!(unknown.reason.as_deref(), Some("no_known_check"));
    assert_eq!(own_arguments.outcome, CliCheckOutcome::CannotCheck);
    assert_eq!(own_arguments.reason.as_deref(), Some("own_arguments"));
    assert_eq!(runner.runs(), []);
}

#[test]
fn a_program_that_is_not_installed_is_not_found_before_anything_else_is_read() {
    let (check, runner) = check_with(FakeHost {
        missing: vec!["signin", "generic"],
    });

    for command in ["signin", "signin --model x", "generic"] {
        let result = check.check(command).expect("check");

        assert_eq!(result.outcome, CliCheckOutcome::NotFound, "{command}");
        assert_eq!(result.program, command.split(' ').next().expect("program"));
        assert_eq!(result.reason, None);
    }
    assert_eq!(runner.runs(), []);
}

#[test]
fn an_empty_or_unparsable_command_is_refused_as_invalid() {
    let (check, runner) = check_with(FakeHost::default());

    for command in ["", "   ", "signin \"unclosed"] {
        assert!(
            matches!(check.check(command), Err(ApplicationError::Invalid(_))),
            "{command:?}"
        );
    }
    assert_eq!(runner.runs(), []);
}

#[test]
fn the_wire_words_of_the_outcomes_are_fixed() {
    assert_eq!(CliCheckOutcome::SignedIn.as_str(), "signed_in");
    assert_eq!(CliCheckOutcome::NotSignedIn.as_str(), "not_signed_in");
    assert_eq!(CliCheckOutcome::CannotCheck.as_str(), "cannot_check");
    assert_eq!(CliCheckOutcome::NotFound.as_str(), "not_found");
}
