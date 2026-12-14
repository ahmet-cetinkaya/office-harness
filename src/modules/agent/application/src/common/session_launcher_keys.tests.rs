// SPDX-License-Identifier: AGPL-3.0-or-later

//! The conversation key of every start (0055 D2): a continue keeps the key of
//! the first session of its chain; any other start ends the conversation at
//! its `starting` write and takes the key of its own row.

use agent_domain::entities::{Agent, Session};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ExitResult, SessionName, TaskSessionId};

use super::{agent_with, not_signed_in};
use crate::common::interfaces::{AgentStore, SessionStore};
use crate::common::session_launcher::LaunchKind;
use crate::test_support::{Office, SessionKeyCall};

const CLI_SESSION_ID: &str = "cli-session-1";

fn starting(agent: &Agent, continues: bool) -> SessionKeyCall {
    SessionKeyCall::Starting {
        agent_id: agent.id,
        continues,
    }
}

fn stored(agent: &Agent, first: &Session) -> SessionKeyCall {
    SessionKeyCall::Stored {
        agent_id: agent.id,
        key: first.id.to_string(),
    }
}

fn new_task(office: &Office, agent: &mut Agent) -> Session {
    office
        .launcher()
        .launch(agent, &LaunchKind::NewTask)
        .expect("start")
        .session
}

/// Ends the run as a CLI exit that left a CLI session to continue, and puts
/// the agent in `status`.
fn end_run(office: &Office, agent: &mut Agent, run: &Session, status: AgentStatus) {
    office
        .sessions
        .set_cli_session_id(run.id, CLI_SESSION_ID)
        .expect("cli id");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, status)
        .expect("status");
    *agent = office.agents.find(agent.id).expect("find").expect("agent");
}

fn continue_run(office: &Office, agent: &mut Agent, run: &Session) -> Session {
    end_run(office, agent, run, AgentStatus::Exited);
    office
        .launcher()
        .launch(
            agent,
            &LaunchKind::Continue {
                from: run,
                cli_session_id: CLI_SESSION_ID,
            },
        )
        .expect("continue")
        .session
}

#[test]
fn a_new_task_ends_the_conversation_at_starting_and_takes_the_key_of_its_own_row() {
    let office = Office::new();
    let mut agent = agent_with(&office, "claude", AgentStatus::Stopped);

    let run = new_task(&office, &mut agent);

    assert_eq!(
        office.session_keys.calls(),
        [starting(&agent, false), stored(&agent, &run)]
    );
}

#[test]
fn every_continue_of_a_chain_keeps_the_key_of_its_first_session() {
    let office = Office::new();
    let mut agent = agent_with(&office, "claude", AgentStatus::Stopped);
    let first = new_task(&office, &mut agent);
    let second = continue_run(&office, &mut agent, &first);

    continue_run(&office, &mut agent, &second);

    assert_eq!(
        office.session_keys.calls(),
        [
            starting(&agent, false),
            stored(&agent, &first),
            starting(&agent, true),
            stored(&agent, &first),
            starting(&agent, true),
            stored(&agent, &first),
        ]
    );
}

#[test]
fn a_resume_and_a_wake_that_continue_keep_the_key() {
    let office = Office::new();
    let mut agent = agent_with(&office, "claude", AgentStatus::Stopped);
    let first = new_task(&office, &mut agent);
    end_run(&office, &mut agent, &first, AgentStatus::Interrupted);
    let resumed = office.resume_agent().resume(agent.id).expect("resume");
    end_run(
        &office,
        &mut agent,
        &resumed.start.session,
        AgentStatus::Asleep,
    );

    let woken = office.resume_agent().wake(agent.id).expect("wake");

    assert!(resumed.continued && woken.continued);
    assert_eq!(
        office.session_keys.calls()[2..],
        [
            starting(&agent, true),
            stored(&agent, &first),
            starting(&agent, true),
            stored(&agent, &first),
        ]
    );
}

#[test]
fn a_task_session_run_takes_a_new_key() {
    let office = Office::new();
    let mut agent = agent_with(&office, "claude", AgentStatus::Stopped);
    let first = new_task(&office, &mut agent);
    end_run(&office, &mut agent, &first, AgentStatus::Exited);
    let session_name = SessionName::form(None, "fix the build", "T-1", None);

    let run = office
        .launcher()
        .launch(
            &mut agent,
            &LaunchKind::TaskSession {
                task_session_id: TaskSessionId::generate(),
                session_name: &session_name,
                cli_session_id: None,
            },
        )
        .expect("task run")
        .session;

    assert_eq!(
        office.session_keys.calls()[2..],
        [starting(&agent, false), stored(&agent, &run)]
    );
}

#[test]
fn a_start_that_never_started_takes_the_key_of_its_row() {
    let office = Office::new();
    not_signed_in(&office);
    let mut agent = agent_with(&office, "signin", AgentStatus::Stopped);

    let outcome = office
        .launcher()
        .launch(&mut agent, &LaunchKind::NewTask)
        .expect("start");

    assert!(outcome.failure.is_some());
    assert_eq!(
        office.session_keys.calls(),
        [starting(&agent, false), stored(&agent, &outcome.session)]
    );
}

#[test]
fn a_failed_session_insert_stores_no_key() {
    let office = Office::new();
    let mut agent = agent_with(&office, "claude", AgentStatus::Stopped);
    office.sessions.fail_next_insert();

    let result = office.launcher().launch(&mut agent, &LaunchKind::NewTask);

    assert!(result.is_err());
    assert_eq!(office.session_keys.calls(), [starting(&agent, false)]);
}
