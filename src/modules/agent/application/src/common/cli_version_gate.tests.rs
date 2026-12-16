// SPDX-License-Identifier: AGPL-3.0-or-later

//! The version gate of every start of a CLI with a minimum version (0053
//! D3): the fake program `versioned` needs 1.6.1.

use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::ExitResult;
use tempfile::TempDir;

use crate::commands::resume_agent::ResumeOutcome;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::AgentStore;
use crate::common::models::{AgentAction, StatusRunResult};
use crate::test_support::Office;

const OLDER_REASON: &str = "versioned 1.6.0 is older than 1.6.1, so it runs as a general command";
const NO_VERSION_REASON: &str = "versioned gave no version, so it runs as a general command";
const TIMED_OUT_REASON: &str = "versioned did not answer the version check within 5 seconds, so it \
     runs as a general command";

fn ended(output: &str) -> StatusRunResult {
    StatusRunResult::Ended {
        exit_code: Some(0),
        output: output.to_owned(),
    }
}

fn versioned_agent(office: &Office) -> Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent(
        "Ana",
        "versioned",
        folder.keep().as_path(),
        AgentStatus::Stopped,
    )
}

fn answer(office: &Office, result: StatusRunResult) {
    office.status_commands.answer_version_with(result);
}

fn last_arguments(office: &Office) -> Vec<String> {
    office.terminals.started().pop().expect("a start").arguments
}

fn last_status_reason(office: &Office) -> Option<String> {
    office.terminals.started().pop().expect("a start").hook_note
}

fn is_a_general_start(office: &Office) -> bool {
    !last_arguments(office).contains(&"--session-id".to_owned())
}

/// An agent that ran once with the minimum version and ended, then a CLI
/// that answers `after`.
fn ended_agent_with_version_now(office: &Office, after: StatusRunResult) -> Agent {
    let agent = versioned_agent(office);
    office.start_agent().handle(agent.id).expect("start");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Interrupted)
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Stopped)
        .expect("status");
    answer(office, after);
    agent
}

#[test]
fn the_minimum_version_and_a_newer_one_start_with_the_adapter() {
    for output in ["1.6.1", "1.9.1\n"] {
        let office = Office::new();
        answer(&office, ended(output));
        let agent = versioned_agent(&office);

        let outcome = office.start_agent().handle(agent.id).expect("start");

        assert!(outcome.session.cli_session_id.is_some(), "{output}");
        assert!(!is_a_general_start(&office), "{output}");
        assert_ne!(last_status_reason(&office).as_deref(), Some(OLDER_REASON));
    }
}

#[test]
fn an_older_version_gives_a_general_start_that_says_why() {
    let office = Office::new();
    answer(&office, ended("1.6.0"));
    let agent = versioned_agent(&office);

    let outcome = office.start_agent().handle(agent.id).expect("start");

    assert_eq!(outcome.failure, None);
    assert_eq!(outcome.session.cli_session_id, None);
    assert!(is_a_general_start(&office));
    assert_eq!(last_status_reason(&office).as_deref(), Some(OLDER_REASON));
    // The agent keeps its program, which is what the kind is read from.
    assert_eq!(outcome.session.program.as_deref(), Some("versioned"));
}

#[test]
fn no_version_in_the_output_or_no_run_gives_a_general_start_with_the_second_reason() {
    for result in [
        ended(""),
        ended("versioned"),
        StatusRunResult::CouldNotRun("not found".to_owned()),
        StatusRunResult::Skipped,
    ] {
        let office = Office::new();
        answer(&office, result.clone());
        let agent = versioned_agent(&office);

        office.start_agent().handle(agent.id).expect("start");

        assert!(is_a_general_start(&office), "{result:?}");
        assert_eq!(
            last_status_reason(&office).as_deref(),
            Some(NO_VERSION_REASON)
        );
    }
}

#[test]
fn a_probe_that_timed_out_gives_a_general_start_with_the_third_reason() {
    let office = Office::new();
    answer(&office, StatusRunResult::TimedOut);
    let agent = versioned_agent(&office);

    office.start_agent().handle(agent.id).expect("start");

    assert!(is_a_general_start(&office));
    assert_eq!(
        last_status_reason(&office).as_deref(),
        Some(TIMED_OUT_REASON)
    );
}

#[test]
fn two_starts_probe_twice() {
    let office = Office::new();
    let agent = versioned_agent(&office);

    office.start_agent().handle(agent.id).expect("start");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Exited)
        .expect("status");
    office.start_agent().handle(agent.id).expect("start again");

    assert_eq!(office.status_commands.runs().len(), 2);
}

#[test]
fn a_program_without_a_minimum_version_is_never_probed() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent(
        "Ana",
        "claude",
        folder.keep().as_path(),
        AgentStatus::Stopped,
    );

    office.start_agent().handle(agent.id).expect("start");

    assert!(
        office.status_commands.runs().is_empty(),
        "a program with no minimum version is never asked for its version"
    );
}

#[test]
fn a_check_ahead_answers_the_start_without_a_second_run() {
    let office = Office::new();
    answer(&office, ended("1.6.0"));
    let agent = versioned_agent(&office);

    let scope = office
        .launcher()
        .check_starts_ahead(agent.id)
        .expect("checked");
    answer(&office, ended("1.9.1"));
    office.start_agent().handle(agent.id).expect("start");
    drop(scope);

    assert_eq!(office.status_commands.runs().len(), 1);
    assert_eq!(last_status_reason(&office).as_deref(), Some(OLDER_REASON));
}

#[test]
fn the_answer_of_a_check_ahead_is_gone_with_its_scope() {
    let office = Office::new();
    let agent = versioned_agent(&office);
    drop(office.launcher().check_starts_ahead(agent.id));

    office.start_agent().handle(agent.id).expect("start");

    assert_eq!(office.status_commands.runs().len(), 2);
}

#[test]
fn a_person_pick_of_a_session_that_cannot_continue_is_refused_and_starts_nothing() {
    let office = Office::new();
    let agent = ended_agent_with_version_now(&office, ended("1.6.0"));
    let session = office.sessions.all().pop().expect("session");

    let refusal = office
        .continue_session()
        .handle(session.id)
        .expect_err("refused");

    assert_eq!(
        refusal,
        ApplicationError::Refused(format!("cannot be continued: {OLDER_REASON}"))
    );
    assert_eq!(office.terminals.started().len(), 1);
    assert_eq!(
        office.agents.status_of(agent.id),
        Some(AgentStatus::Stopped)
    );
}

fn assert_new_general_session(office: &Office, outcome: &ResumeOutcome, action: AgentAction) {
    assert!(!outcome.continued);
    assert_eq!(outcome.reason.as_deref(), Some(OLDER_REASON));
    assert_eq!(office.terminals.started().len(), 2);
    assert!(is_a_general_start(office));
    assert_eq!(last_status_reason(office).as_deref(), Some(OLDER_REASON));
    let entry = office.recorder.entries().pop().expect("entry");
    assert_eq!(entry.action, action);
    assert_eq!(
        entry.detail.as_deref(),
        Some(format!("new session: {OLDER_REASON}").as_str())
    );
}

#[test]
fn a_bulk_resume_of_a_session_that_cannot_continue_starts_a_new_general_session() {
    let office = Office::new();
    let agent = ended_agent_with_version_now(&office, ended("1.6.0"));
    office
        .agents
        .update_status(agent.id, AgentStatus::Interrupted)
        .expect("status");

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    assert_new_general_session(&office, &outcome, AgentAction::Start);
}

#[test]
fn a_wake_of_a_session_that_cannot_continue_starts_a_new_general_session() {
    let office = Office::new();
    let agent = ended_agent_with_version_now(&office, ended("1.6.0"));
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");

    let outcome = office.resume_agent().wake(agent.id).expect("wake");

    assert_new_general_session(&office, &outcome, AgentAction::Wake);
}

#[test]
fn a_resume_after_a_check_ahead_probes_once_for_the_refused_continue_and_the_new_session() {
    let office = Office::new();
    let agent = ended_agent_with_version_now(&office, ended("1.6.0"));
    office
        .agents
        .update_status(agent.id, AgentStatus::Interrupted)
        .expect("status");
    let runs_before = office.status_commands.runs().len();

    let scope = office.launcher().check_starts_ahead(agent.id);
    office.resume_agent().resume(agent.id).expect("resume");
    drop(scope);

    assert_eq!(office.status_commands.runs().len(), runs_before + 1);
}
