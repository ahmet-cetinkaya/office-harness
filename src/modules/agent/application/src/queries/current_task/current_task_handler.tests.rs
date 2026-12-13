// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::{Session, TaskSession};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ExitResult, OfficeAdditions, SessionId, TaskSessionId};
use kernel::Timestamp;
use tempfile::TempDir;

use super::*;
use crate::common::interfaces::TaskStore;
use crate::test_support::Office;

fn handler(office: &Office) -> CurrentTaskHandler {
    CurrentTaskHandler::new(office.sessions.clone(), office.tasks.clone())
}

fn run(agent_id: AgentId, task_session_id: Option<TaskSessionId>) -> Session {
    let run = Session::begin(
        SessionId::generate(),
        agent_id,
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(1),
    );
    match task_session_id {
        Some(id) => run.holding_task_session(id),
        None => run,
    }
}

#[test]
fn the_current_task_is_the_task_session_of_the_latest_run() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    office
        .tasks
        .insert_or_find_task("T-1", "Fix login", Timestamp::from_unix_millis(0))
        .expect("task");
    let task_session = TaskSession {
        id: TaskSessionId::generate(),
        agent_id: agent.id,
        task_id: "T-1".to_owned(),
        session_name: "Fix login T-1".to_owned(),
        name_in_cli: true,
        cli_session_id: None,
        can_reopen: true,
        started_at: Timestamp::from_unix_millis(1),
        last_used_at: Timestamp::from_unix_millis(1),
        last_text: None,
        submitted_at: None,
    };
    office
        .tasks
        .insert_task_session(&task_session)
        .expect("insert");
    office
        .sessions
        .insert(&run(agent.id, Some(task_session.id)))
        .expect("insert run");

    let current = handler(&office).handle(agent.id).expect("current");

    let line = current.expect("task line");
    assert_eq!(line.task_session.task_id, "T-1");
    assert_eq!(line.task_name, "Fix login");
}

#[test]
fn a_latest_run_without_a_task_session_gives_no_current_task() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    assert_eq!(handler(&office).handle(agent.id).expect("none"), None);
    office
        .sessions
        .insert(&run(agent.id, None))
        .expect("insert run");

    assert_eq!(handler(&office).handle(agent.id).expect("none"), None);
}

#[test]
fn a_run_whose_cli_never_started_is_not_the_current_task() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    office
        .tasks
        .insert_or_find_task("T-1", "Fix login", Timestamp::from_unix_millis(0))
        .expect("task");
    let task_session = TaskSession {
        id: TaskSessionId::generate(),
        agent_id: agent.id,
        task_id: "T-1".to_owned(),
        session_name: "Fix login T-1".to_owned(),
        name_in_cli: true,
        cli_session_id: None,
        can_reopen: true,
        started_at: Timestamp::from_unix_millis(1),
        last_used_at: Timestamp::from_unix_millis(1),
        last_text: None,
        submitted_at: None,
    };
    office
        .tasks
        .insert_task_session(&task_session)
        .expect("insert");
    office
        .sessions
        .insert(&run(agent.id, Some(task_session.id)))
        .expect("insert run");
    let mut failed = run(agent.id, None);
    failed.started_at = Timestamp::from_unix_millis(9);
    failed.exit_result = Some(ExitResult::SpawnError("no such program".to_owned()));
    office.sessions.insert(&failed).expect("insert failed run");

    let current = handler(&office).handle(agent.id).expect("current");

    assert_eq!(current.expect("task line").task_session.task_id, "T-1");
}
