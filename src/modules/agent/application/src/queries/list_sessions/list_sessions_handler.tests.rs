// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::ExitResult;
use tempfile::TempDir;

use agent_domain::entities::DefinitionChange;

use super::*;
use crate::test_support::{Office, agent_in_project};

const OTHER_ORIGIN_REASON: &str = "Started with another command or folder; it cannot be continued.";

fn any_origin() -> SessionOrigin {
    SessionOrigin {
        program: None,
        folder: None,
    }
}

/// An agent whose only session ended and could be continued.
fn agent_with_ended_session(office: &Office, command: &str) -> agent_domain::entities::Agent {
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent(
        "Ana",
        command,
        folder.keep().as_path(),
        AgentStatus::Stopped,
    );
    office.start_agent().handle(agent.id).expect("start");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Exited)
        .expect("status");
    agent
}

fn change_command(office: &Office, agent: &agent_domain::entities::Agent, command: &str) {
    office.change_definition(
        agent.id,
        &DefinitionChange {
            command: Some(command.to_owned()),
            ..DefinitionChange::default()
        },
    );
}

#[test]
fn a_session_started_before_a_command_change_cannot_be_continued() {
    let office = Office::new();
    let agent = agent_with_ended_session(&office, "claude");
    change_command(&office, &agent, "tracked");

    let views = office.list_sessions().handle(agent.id).expect("list");

    assert!(!views[0].can_continue());
    assert_eq!(
        views[0].cannot_continue_reason.as_deref(),
        Some(OTHER_ORIGIN_REASON)
    );
}

#[test]
fn a_change_of_flags_only_keeps_the_session_continuable() {
    let office = Office::new();
    let agent = agent_with_ended_session(&office, "claude");
    change_command(&office, &agent, "claude --verbose");

    let views = office.list_sessions().handle(agent.id).expect("list");

    assert!(views[0].can_continue());
}

#[test]
fn a_session_started_after_a_command_change_does_not_continue_the_old_one() {
    let office = Office::new();
    let agent = agent_with_ended_session(&office, "claude");
    change_command(&office, &agent, "tracked");
    office.start_new_task().handle(agent.id).expect("new task");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Exited)
        .expect("status");

    let views = office.list_sessions().handle(agent.id).expect("list");

    assert_eq!(views[0].session.program.as_deref(), Some("tracked"));
    assert_eq!(
        views[1].cannot_continue_reason.as_deref(),
        Some(OTHER_ORIGIN_REASON)
    );
}

#[test]
fn a_project_change_for_an_agent_without_a_folder_blocks_the_old_session() {
    let office = Office::new();
    let (first, second) = (
        project_in_folder(&office, "One"),
        project_in_folder(&office, "Two"),
    );
    let mut agent = agent_in_project("Ana", first.id);
    agent.working_folder = None;
    office.agents.insert(&agent).expect("insert");
    office.start_agent().handle(agent.id).expect("start");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Exited)
        .expect("status");
    assert!(office.list_sessions().handle(agent.id).expect("list")[0].can_continue());

    office.change_definition(
        agent.id,
        &DefinitionChange {
            project_id: Some(Some(second.id)),
            ..DefinitionChange::default()
        },
    );

    let views = office.list_sessions().handle(agent.id).expect("list");
    assert_eq!(
        views[0].cannot_continue_reason.as_deref(),
        Some(OTHER_ORIGIN_REASON)
    );
}

#[test]
fn a_session_without_an_origin_matches_any_definition() {
    let office = Office::new();
    let agent = agent_with_ended_session(&office, "claude");
    change_command(&office, &agent, "tracked");
    let mut session = office.sessions.all().remove(0);
    session.program = None;
    session.folder = None;

    let adapters = crate::test_support::FakeAdapters;
    let changed = office.agents.find(agent.id).expect("find").expect("agent");
    let origin = SessionOrigin::current(&*office.projects, &changed).expect("origin");

    assert_eq!(
        continuation_of(&session, &*adapters.for_program("tracked"), &origin).map(str::to_owned),
        Ok(session.cli_session_id.clone().expect("id"))
    );
}

fn project_in_folder(office: &Office, name: &str) -> agent_domain::entities::Project {
    let folder = TempDir::new().expect("folder");
    let project = agent_domain::entities::Project::new(
        agent_domain::value_objects::ProjectId::generate(),
        agent_domain::value_objects::DisplayName::parse("project name", name).expect("name"),
        folder.keep(),
    )
    .expect("project");
    office.projects.insert(&project).expect("insert");
    project
}

#[test]
fn sessions_come_newest_first_and_an_ended_one_with_an_id_can_continue() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    let first = office
        .start_agent()
        .handle(agent.id)
        .expect("start")
        .session;
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Exited)
        .expect("status");
    let second = office
        .start_new_task()
        .handle(agent.id)
        .expect("new task")
        .session;

    let views = office.list_sessions().handle(agent.id).expect("list");

    assert_eq!(views.len(), 2);
    assert_eq!(views[0].session.id, second.id);
    assert_eq!(views[1].session.id, first.id);
    assert!(views[1].can_continue());
    assert_eq!(
        views[0].cannot_continue_reason.as_deref(),
        Some("the session is still running")
    );
}

#[test]
fn a_generic_command_never_can_continue_and_says_why() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "generic", folder.path(), AgentStatus::Stopped);
    office.start_agent().handle(agent.id).expect("start");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");

    let views = office.list_sessions().handle(agent.id).expect("list");

    assert!(!views[0].can_continue());
    assert!(
        views[0]
            .cannot_continue_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("does not support"))
    );
}

#[test]
fn an_unmatched_id_and_a_session_that_never_started_each_give_a_reason() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "tracked", folder.path(), AgentStatus::Stopped);
    let mut unmatched = office
        .start_agent()
        .handle(agent.id)
        .expect("start")
        .session;
    unmatched.cli_session_id = None;
    unmatched.end(ExitResult::Code(0), kernel::Timestamp::from_unix_millis(5));
    let mut never_started = unmatched.clone();
    never_started.id = agent_domain::value_objects::SessionId::generate();
    never_started.exit_result = Some(ExitResult::SpawnError("x".to_owned()));

    let adapters = crate::test_support::FakeAdapters;
    let tracked = adapters.for_program("tracked");

    assert!(
        continuation_of(&unmatched, &*tracked, &any_origin())
            .expect_err("unmatched")
            .contains("does not guess")
    );
    assert_eq!(
        continuation_of(&never_started, &*tracked, &any_origin()).expect_err("never started"),
        "the session never started"
    );
}

#[test]
fn a_lost_session_can_be_continued() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "tracked", folder.path(), AgentStatus::Stopped);
    let mut lost = office
        .start_agent()
        .handle(agent.id)
        .expect("start")
        .session;
    lost.cli_session_id = Some("cli-1".to_owned());
    lost.end(ExitResult::Lost, kernel::Timestamp::from_unix_millis(5));
    let adapters = crate::test_support::FakeAdapters;
    let tracked = adapters.for_program("tracked");

    assert_eq!(
        continuation_of(&lost, &*tracked, &any_origin()),
        Ok("cli-1")
    );
}
