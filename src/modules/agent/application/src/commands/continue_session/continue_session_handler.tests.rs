// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::TaskSession;
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ExitResult, TaskSessionId, TaskText};
use tempfile::TempDir;

use super::*;
use crate::common::interfaces::TaskStore;
use crate::test_support::{FAKE_OWN_SESSION_REASON, Office};

fn ended_session(office: &Office, name: &str, command: &str) -> (Agent, Session) {
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent(name, command, folder.keep().as_path(), AgentStatus::Stopped);
    let session = office
        .start_agent()
        .handle(agent.id)
        .expect("start")
        .session;
    office
        .end_session()
        .handle(agent.id, &agent_domain::value_objects::ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Exited)
        .expect("status");
    (agent, session)
}

#[test]
fn continuing_starts_the_cli_with_the_old_id_and_records_where_it_came_from() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    let cli_id = first.cli_session_id.clone().expect("id");

    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("continue");

    assert_eq!(outcome.session.continued_from, Some(first.id));
    assert_eq!(
        outcome.session.cli_session_id.as_deref(),
        Some(cli_id.as_str())
    );
    let started = office.terminals.started();
    assert_eq!(started.len(), 2);
    assert_eq!(started[1].arguments, ["--resume", cli_id.as_str()]);
    assert_eq!(office.sessions.all().len(), 2);
    assert_eq!(
        office.recorder.entries().last().map(|entry| entry.action),
        Some(AgentAction::Continue)
    );
    assert_eq!(outcome.agent.id, agent.id);
}

#[test]
fn the_startup_prompt_goes_only_to_a_new_session_and_not_to_a_continue() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    office
        .set_additions()
        .handle(
            agent.id,
            crate::common::additions_input::AdditionsInput {
                startup_prompt: Some("only once".to_owned()),
                ..Default::default()
            },
        )
        .expect("additions");

    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("continue");

    assert!(
        !office.terminals.started()[1]
            .arguments
            .contains(&"only once".to_owned())
    );
    assert_eq!(outcome.session.additions_snapshot.startup_prompt(), None);
}

#[test]
fn a_session_of_another_command_is_refused_with_the_reason_and_starts_nothing() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    office.change_definition(
        agent.id,
        &agent_domain::entities::DefinitionChange {
            command: Some("tracked".to_owned()),
            ..agent_domain::entities::DefinitionChange::default()
        },
    );

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");

    assert!(matches!(
        &error,
        ApplicationError::Refused(text)
            if text == "Started with another command or folder; it cannot be continued."
    ));
    assert_eq!(office.terminals.started().len(), 1);
    assert_eq!(office.sessions.all().len(), 1);
}

#[test]
fn a_cli_that_cannot_continue_is_refused_with_a_reason_and_starts_nothing() {
    let office = Office::new();
    let (_, first) = ended_session(&office, "Ana", "generic");

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");

    assert!(matches!(&error, ApplicationError::Refused(text) if text.contains("does not support")));
    assert_eq!(office.terminals.started().len(), 1);
}

#[test]
fn a_session_without_a_matched_id_is_refused_and_never_guessed() {
    let office = Office::new();
    // `tracked` learns its id only after the start, so a stored session
    // that was never matched has none.
    let (_, first) = ended_session(&office, "Ana", "tracked");
    let stored = office.sessions.all();
    assert_eq!(stored.len(), 1);
    let mut unmatched = stored[0].clone();
    unmatched.id = agent_domain::value_objects::SessionId::generate();
    unmatched.cli_session_id = None;
    office.sessions.insert(&unmatched).expect("insert");

    let error = office
        .continue_session()
        .handle(unmatched.id)
        .expect_err("refused");

    assert!(matches!(&error, ApplicationError::Refused(text) if text.contains("does not guess")));
    assert_eq!(office.terminals.started().len(), 1);
    assert!(first.cli_session_id.is_none());
}

#[test]
fn an_unknown_session_is_not_found() {
    let office = Office::new();

    let error = office
        .continue_session()
        .handle(agent_domain::value_objects::SessionId::generate())
        .expect_err("unknown");

    assert!(matches!(error, ApplicationError::NotFound(_)));
    assert_eq!(office.recorder.entries().len(), 0);
}

#[test]
fn a_continue_that_is_refused_leaves_the_running_session_running() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    office
        .agents
        .update_status(agent.id, AgentStatus::Working)
        .expect("status");
    let folder = agent.working_folder.clone().expect("folder");
    std::fs::remove_dir_all(folder).expect("remove");

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("the folder is gone");

    assert!(matches!(error, ApplicationError::Invalid(_)), "{error:?}");
    assert_eq!(office.terminals.stopped().len(), 0);
    assert_eq!(
        office.agents.status_of(agent.id),
        Some(AgentStatus::Working)
    );
}

#[test]
fn continuing_after_the_running_child_ended_on_its_own_closes_it_and_starts_the_next() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    let running = office
        .start_new_task()
        .handle(agent.id)
        .expect("new task")
        .session;
    office
        .agents
        .update_status(agent.id, AgentStatus::Working)
        .expect("status");
    office.terminals.end_children_on_their_own();

    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("no false conflict");

    let stored = office
        .sessions
        .find(running.id)
        .expect("find")
        .expect("stored");
    assert_eq!(stored.exit_result, Some(ExitResult::Signal));
    assert_eq!(outcome.session.continued_from, Some(first.id));
}

const TASK_ID: &str = "T-2";
const LAST_TEXT: &str = "add search to the list";
const LOST_REASON: &str = "Session not found";

/// A task session that holds `run`, with `LAST_TEXT` submitted in it.
fn task_session_on(office: &Office, agent: &Agent, run: &Session) -> TaskSession {
    let task_session = TaskSession {
        id: TaskSessionId::generate(),
        agent_id: agent.id,
        task_id: TASK_ID.to_owned(),
        session_name: "shop T-2 add search".to_owned(),
        name_in_cli: false,
        cli_session_id: run.cli_session_id.clone(),
        can_reopen: true,
        started_at: run.started_at,
        last_used_at: run.started_at,
        last_text: Some(LAST_TEXT.to_owned()),
        submitted_at: Some(run.started_at),
    };
    office
        .tasks
        .insert_task_session(&task_session)
        .expect("task session");
    office
        .sessions
        .set_task_session_id(run.id, task_session.id)
        .expect("holds");
    task_session
}

#[test]
fn continuing_a_task_run_sets_the_task_text_and_records_the_reopen() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    let task_session = task_session_on(&office, &agent, &first);

    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("continue");

    assert_eq!(outcome.session.task_session_id, Some(task_session.id));
    let stored = office.agents.find(agent.id).expect("find").expect("agent");
    assert_eq!(stored.task.as_ref().map(TaskText::text), Some(LAST_TEXT));
    let reopened: Vec<_> = office
        .recorder
        .entries()
        .into_iter()
        .filter(|entry| entry.action == AgentAction::TaskSessionReopened)
        .collect();
    assert_eq!(reopened.len(), 1);
    assert_eq!(reopened[0].agent_id, agent.id);
    assert_eq!(reopened[0].failure, None);
    assert!(
        reopened[0]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains(TASK_ID))
    );
}

#[test]
fn a_task_session_that_the_cli_lost_is_refused_and_listed_as_cannot_reopen() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    let task_session = task_session_on(&office, &agent, &first);
    office.presence.lose_every_session(LOST_REASON);

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");

    assert!(
        matches!(&error, ApplicationError::Refused(text)
            if text.contains("cannot be reopened") && text.contains(LOST_REASON)),
        "{error:?}"
    );
    assert_eq!(office.terminals.started().len(), 1);
    assert_eq!(office.sessions.all().len(), 1);
    let stored = office
        .tasks
        .find_task_session(task_session.id)
        .expect("find")
        .expect("stored");
    assert!(!stored.can_reopen);
    let entry = office
        .recorder
        .entries()
        .into_iter()
        .find(|entry| entry.action == AgentAction::TaskSessionReopened)
        .expect("a reopen record");
    assert_eq!(entry.failure.as_deref(), Some(LOST_REASON));
    assert_eq!(
        office
            .agents
            .find(agent.id)
            .expect("find")
            .expect("agent")
            .task,
        None
    );
}

#[test]
fn a_task_run_of_an_archived_agent_is_not_reopened_and_its_task_session_stays_reopenable() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    let task_session = task_session_on(&office, &agent, &first);
    office.agents.archive(agent.id);

    let refused = office
        .continue_session()
        .handle(first.id)
        .expect_err("archived");

    assert!(
        matches!(refused, ApplicationError::Archived(_)),
        "{refused:?}"
    );
    assert_eq!(office.terminals.started().len(), 1, "only the first start");
    assert!(
        office
            .tasks
            .find_task_session(task_session.id)
            .expect("find")
            .expect("stored")
            .can_reopen
    );
    assert!(
        office
            .recorder
            .entries()
            .iter()
            .all(|entry| entry.action != AgentAction::TaskSessionReopened),
        "no reopen is recorded for a refused one"
    );
}

#[test]
fn a_task_session_that_the_cli_could_not_check_is_listed_as_cannot_reopen() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    let task_session = task_session_on(&office, &agent, &first);
    office.presence.leave_every_session_unchecked(LOST_REASON);

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");

    assert!(
        matches!(&error, ApplicationError::Refused(text)
            if text.contains("cannot be reopened") && text.contains(LOST_REASON)),
        "{error:?}"
    );
    assert_eq!(office.terminals.started().len(), 1);
    let stored = office
        .tasks
        .find_task_session(task_session.id)
        .expect("find")
        .expect("stored");
    assert!(!stored.can_reopen);
}

#[test]
fn the_additions_flags_reach_the_presence_check() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    task_session_on(&office, &agent, &first);
    office
        .set_additions()
        .handle(
            agent.id,
            crate::common::additions_input::AdditionsInput {
                flags: vec!["--session-dir".to_owned(), "/x".to_owned()],
                ..Default::default()
            },
        )
        .expect("additions");

    office
        .continue_session()
        .handle(first.id)
        .expect("continue");

    assert_eq!(
        office.presence.flags_seen(),
        vec![vec!["--session-dir".to_owned(), "/x".to_owned()]]
    );
}

#[test]
fn a_lost_session_without_a_task_session_is_still_continued() {
    let office = Office::new();
    let (_, first) = ended_session(&office, "Ana", "claude");
    office.presence.lose_every_session(LOST_REASON);

    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("continue");

    assert_eq!(outcome.session.task_session_id, None);
    assert_eq!(
        office
            .recorder
            .entries()
            .into_iter()
            .filter(|entry| entry.action == AgentAction::TaskSessionReopened)
            .count(),
        0
    );
}

#[test]
fn resume_and_wake_continue_the_run_that_holds_the_task_session() {
    for wake in [false, true] {
        let office = Office::new();
        let (agent, first) = ended_session(&office, "Ana", "claude");
        let task_session = task_session_on(&office, &agent, &first);
        let status = if wake {
            AgentStatus::Asleep
        } else {
            AgentStatus::Interrupted
        };
        office
            .agents
            .update_status(agent.id, status)
            .expect("status");

        let handler = office.resume_agent();
        let outcome = if wake {
            handler.wake(agent.id)
        } else {
            handler.resume(agent.id)
        }
        .expect("resume");

        assert!(outcome.continued);
        assert_eq!(outcome.start.session.continued_from, Some(first.id));
        assert_eq!(outcome.start.session.task_session_id, Some(task_session.id));
    }
}

#[test]
fn a_session_of_an_archived_agent_is_not_continued() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "claude");
    office.agents.archive(agent.id);

    let refused = office
        .continue_session()
        .handle(first.id)
        .expect_err("archived");

    assert!(
        matches!(refused, ApplicationError::Archived(_)),
        "{refused:?}"
    );
    assert_eq!(office.terminals.started().len(), 1, "only the first start");
}

const CHECKED_REASON: &str = "checked no longer stores session x for this folder";
const UNCHECKED_REASON: &str = "the folder could not be listed";

#[test]
fn a_session_that_a_checking_cli_still_stores_is_continued_after_one_check() {
    let office = Office::new();
    let (_, first) = ended_session(&office, "Ana", "checked");

    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("continue");

    assert_eq!(outcome.session.continued_from, Some(first.id));
    assert_eq!(office.presence.flags_seen().len(), 1);
    assert_eq!(office.terminals.started()[1].session_note, None);
}

#[test]
fn a_session_that_a_checking_cli_lost_is_refused_with_the_reason_and_starts_nothing() {
    let office = Office::new();
    let (_, first) = ended_session(&office, "Ana", "checked");
    office.presence.lose_every_session(CHECKED_REASON);

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");

    assert!(
        matches!(&error, ApplicationError::Refused(text)
            if text == &format!("cannot be continued: {CHECKED_REASON}")),
        "{error:?}"
    );
    assert_eq!(office.terminals.started().len(), 1);
    assert_eq!(office.sessions.all().len(), 1);
}

#[test]
fn a_session_that_a_checking_cli_could_not_judge_is_continued_with_a_note() {
    let office = Office::new();
    let (_, first) = ended_session(&office, "Ana", "checked");
    office
        .presence
        .leave_every_session_unchecked(UNCHECKED_REASON);

    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("continue");

    assert_eq!(outcome.session.continued_from, Some(first.id));
    assert_eq!(
        office.terminals.started()[1].session_note.as_deref(),
        Some(
            "the office could not check that checked still stores this session: \
             the folder could not be listed"
        )
    );
}

#[test]
fn a_command_that_chooses_its_own_session_is_refused_with_its_reason() {
    let office = Office::new();
    let (_, first) = ended_session(&office, "Ana", "chooser");

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");

    assert!(
        matches!(&error, ApplicationError::Refused(text)
            if text == &format!("cannot be continued: {FAKE_OWN_SESSION_REASON}")),
        "{error:?}"
    );
    assert_eq!(office.terminals.started().len(), 1);
}

#[test]
fn a_task_session_of_a_checking_cli_is_checked_once_and_unchecked_counts_as_lost() {
    let office = Office::new();
    let (agent, first) = ended_session(&office, "Ana", "checked");
    let task_session = task_session_on(&office, &agent, &first);
    office
        .presence
        .leave_every_session_unchecked(UNCHECKED_REASON);

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");

    assert!(
        matches!(&error, ApplicationError::Refused(text)
            if text.contains("cannot be reopened") && text.contains(UNCHECKED_REASON)),
        "{error:?}"
    );
    assert_eq!(office.presence.flags_seen().len(), 1);
    assert_eq!(office.terminals.started().len(), 1);
    let stored = office
        .tasks
        .find_task_session(task_session.id)
        .expect("find")
        .expect("stored");
    assert!(!stored.can_reopen);
}
