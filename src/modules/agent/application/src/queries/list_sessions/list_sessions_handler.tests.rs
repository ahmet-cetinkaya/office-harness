// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::ExitResult;
use tempfile::TempDir;

use agent_domain::entities::{DefinitionChange, Session, TaskSession};
use agent_domain::value_objects::{OfficeAdditions, SessionId, TaskSessionId};
use kernel::{AgentId, Timestamp};

use crate::common::interfaces::{SessionStore, TaskStore};
use crate::common::models::StoredSessionName;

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

    assert!(!views[0].view.can_continue());
    assert_eq!(
        views[0].view.cannot_continue_reason.as_deref(),
        Some(OTHER_ORIGIN_REASON)
    );
}

#[test]
fn a_change_of_flags_only_keeps_the_session_continuable() {
    let office = Office::new();
    let agent = agent_with_ended_session(&office, "claude");
    change_command(&office, &agent, "claude --verbose");

    let views = office.list_sessions().handle(agent.id).expect("list");

    assert!(views[0].view.can_continue());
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

    assert_eq!(views[0].view.session.program.as_deref(), Some("tracked"));
    assert_eq!(
        views[1].view.cannot_continue_reason.as_deref(),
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
    assert!(
        office.list_sessions().handle(agent.id).expect("list")[0]
            .view
            .can_continue()
    );

    office.change_definition(
        agent.id,
        &DefinitionChange {
            project_id: Some(Some(second.id)),
            ..DefinitionChange::default()
        },
    );

    let views = office.list_sessions().handle(agent.id).expect("list");
    assert_eq!(
        views[0].view.cannot_continue_reason.as_deref(),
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
    assert_eq!(views[0].view.session.id, second.id);
    assert_eq!(views[1].view.session.id, first.id);
    assert!(views[1].view.can_continue());
    assert_eq!(
        views[0].view.cannot_continue_reason.as_deref(),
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

    assert!(!views[0].view.can_continue());
    assert!(
        views[0]
            .view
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

const FIRST_RUN_SECONDS: i64 = 1_000;
const CLI_SESSION_ID: &str = "cli-id";

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_unix_millis(seconds * 1_000)
}

/// The agent of the task tests, with a CLI that can continue a session.
fn claude_agent(office: &Office) -> agent_domain::entities::Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent(
        "Ana",
        "claude",
        folder.keep().as_path(),
        AgentStatus::Stopped,
    )
}

fn add_task_session(
    office: &Office,
    agent_id: AgentId,
    task_id: &str,
    task_name: &str,
) -> TaskSession {
    office
        .tasks
        .insert_or_find_task(task_id, task_name, at(0))
        .expect("task");
    let task_session = TaskSession {
        id: TaskSessionId::generate(),
        agent_id,
        task_id: task_id.to_owned(),
        session_name: format!("{task_name} {task_id}"),
        name_in_cli: true,
        cli_session_id: Some(CLI_SESSION_ID.to_owned()),
        can_reopen: true,
        started_at: at(FIRST_RUN_SECONDS),
        last_used_at: at(FIRST_RUN_SECONDS),
        last_text: None,
        submitted_at: None,
    };
    office
        .tasks
        .insert_task_session(&task_session)
        .expect("insert");
    task_session
}

/// An ended run at `started_seconds`, holding the task session when given.
fn add_run(
    office: &Office,
    agent_id: AgentId,
    started_seconds: i64,
    task_session: Option<&TaskSession>,
) -> Session {
    let mut run = Session::begin(
        SessionId::generate(),
        agent_id,
        Some(CLI_SESSION_ID.to_owned()),
        None,
        OfficeAdditions::default(),
        at(started_seconds),
    );
    if let Some(task_session) = task_session {
        run = run.holding_task_session(task_session.id);
    }
    run.end(ExitResult::Code(0), at(started_seconds + 1));
    office.sessions.insert(&run).expect("insert run");
    run
}

#[test]
fn a_task_session_with_two_runs_is_one_line_built_from_its_latest_run() {
    let office = Office::new();
    let agent = claude_agent(&office);
    let first_task = add_task_session(&office, agent.id, "T-1", "Fix login");
    let second_task = add_task_session(&office, agent.id, "T-2", "Write docs");
    add_run(&office, agent.id, 10, Some(&first_task));
    add_run(&office, agent.id, 20, Some(&second_task));
    add_run(&office, agent.id, 30, Some(&first_task));
    let latest_second = add_run(&office, agent.id, 40, Some(&second_task));

    let lines = office.list_sessions().handle(agent.id).expect("list");

    assert_eq!(lines.len(), 2);
    let newest = lines[0].task.as_ref().expect("task line");
    assert_eq!(lines[0].view.session.id, latest_second.id);
    assert_eq!(newest.task_session, second_task);
    assert_eq!(newest.task_name, "Write docs");
    assert!(lines[0].view.can_continue());
    let older = lines[1].task.as_ref().expect("task line");
    assert_eq!(older.task_session.task_id, "T-1");
    assert_eq!(older.task_name, "Fix login");
}

#[test]
fn a_run_without_a_task_session_stays_its_own_line() {
    let office = Office::new();
    let agent = claude_agent(&office);
    let task_session = add_task_session(&office, agent.id, "T-1", "Fix login");
    let plain = add_run(&office, agent.id, 10, None);
    add_run(&office, agent.id, 20, Some(&task_session));
    add_run(&office, agent.id, 30, Some(&task_session));

    let lines = office.list_sessions().handle(agent.id).expect("list");

    assert_eq!(lines.len(), 2);
    assert!(lines[0].task.is_some());
    assert_eq!(lines[1].view.session.id, plain.id);
    assert!(lines[1].task.is_none());
    assert!(lines[1].view.can_continue());
}

#[test]
fn each_line_has_the_name_of_its_session_or_none() {
    let office = Office::new();
    let agent = agent_with_ended_session(&office, "claude");
    let run = office
        .list_sessions()
        .handle(agent.id)
        .expect("list")
        .remove(0);
    assert_eq!(run.name, StoredSessionName::default());
    let named = StoredSessionName {
        name: Some("Fix login".to_owned()),
        is_in_cli: true,
        is_named_by_person: false,
    };
    office.session_names.put(run.view.session.id, named.clone());

    let lines = office.list_sessions().handle(agent.id).expect("list");

    assert_eq!(lines[0].name, named);
}

#[test]
fn a_task_session_that_cannot_be_reopened_says_so_on_its_line() {
    let office = Office::new();
    let agent = claude_agent(&office);
    let mut task_session = add_task_session(&office, agent.id, "T-1", "Fix login");
    task_session.can_reopen = false;
    office
        .tasks
        .update_task_session(&task_session)
        .expect("update");
    add_run(&office, agent.id, 10, Some(&task_session));

    let lines = office.list_sessions().handle(agent.id).expect("list");

    assert!(
        !lines[0]
            .task
            .as_ref()
            .expect("task line")
            .task_session
            .can_reopen
    );
}

#[test]
fn a_run_that_points_to_a_missing_task_session_fails_the_list() {
    let office = Office::new();
    let agent = claude_agent(&office);
    let missing = TaskSession {
        id: TaskSessionId::generate(),
        ..add_task_session(&office, agent.id, "T-1", "Fix login")
    };
    add_run(&office, agent.id, 10, Some(&missing));

    assert!(matches!(
        office.list_sessions().handle(agent.id),
        Err(ApplicationError::NotFound(_))
    ));
}

#[test]
fn a_failed_start_of_a_task_session_keeps_its_line_on_the_run_that_started() {
    let office = Office::new();
    let agent = claude_agent(&office);
    let task_session = add_task_session(&office, agent.id, "T-1", "Fix login");
    let started = add_run(&office, agent.id, 10, Some(&task_session));
    let mut failed = Session::begin(
        SessionId::generate(),
        agent.id,
        None,
        Some(started.id),
        OfficeAdditions::default(),
        at(20),
    )
    .holding_task_session(task_session.id);
    failed.end(ExitResult::SpawnError("not found".to_owned()), at(20));
    office.sessions.insert(&failed).expect("insert run");

    let lines = office.list_sessions().handle(agent.id).expect("list");

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].view.session.id, failed.id);
    assert!(lines[0].task.is_none());
    assert_eq!(lines[1].view.session.id, started.id);
    assert!(lines[1].task.is_some());
    assert!(lines[1].view.can_continue());
}
