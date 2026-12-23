// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::TaskSession;
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ExitResult, OfficeAdditions, TaskSessionId};
use kernel::Timestamp;
use tempfile::TempDir;

use super::*;
use crate::test_support::{ForgettingRedactor, Office, unreplaced_texts};

const VALUE: &str = "hq7Lm29xZpa1";

fn lead() -> Actor {
    Actor::Agent(AgentId::generate())
}

fn agent_with_session(office: &Office) -> (Agent, Session) {
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Working);
    let run = run_of(&agent, 1);
    office.sessions.insert(&run).expect("insert");
    (agent, run)
}

fn run_of(agent: &Agent, millis: i64) -> Session {
    Session::begin(
        SessionId::generate(),
        agent.id,
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(millis),
    )
}

fn hold_task(office: &Office, agent: &Agent, run: &Session) {
    let at = Timestamp::from_unix_millis(1);
    office
        .tasks
        .insert_or_find_task("T-2", "add search", at)
        .expect("task");
    let task_session = TaskSession {
        id: TaskSessionId::generate(),
        agent_id: agent.id,
        task_id: "T-2".to_owned(),
        session_name: "add search T-2".to_owned(),
        name_in_cli: true,
        cli_session_id: None,
        can_reopen: true,
        started_at: at,
        last_used_at: at,
        last_text: None,
        submitted_at: None,
    };
    office
        .tasks
        .insert_task_session(&task_session)
        .expect("task session");
    office
        .sessions
        .set_task_session_id(run.id, task_session.id)
        .expect("holds");
}

fn last_detail(office: &Office) -> Option<String> {
    let entries = office.recorder.entries();
    let entry = entries.last().expect("entry");
    assert_eq!(entry.action, AgentAction::SessionRename);
    entry.detail.clone()
}

#[test]
fn a_working_agent_gets_the_name_and_the_record_shows_both_names() {
    let office = Office::new();
    let (agent, run) = agent_with_session(&office);
    let rename = office.rename_session(unreplaced_texts());

    let first = rename
        .handle(agent.id, Some("Fix login"), &lead())
        .expect("renamed");
    assert_eq!(first.run_id, run.id);
    assert_eq!(first.name.name.as_deref(), Some("Fix login"));
    assert!(!first.name.is_in_cli);
    assert!(!first.name.is_named_by_person);
    assert_eq!(
        last_detail(&office).as_deref(),
        Some("from none to \"Fix login\"")
    );

    rename
        .handle(agent.id, Some("Fix logout"), &lead())
        .expect("renamed again");
    assert_eq!(
        last_detail(&office).as_deref(),
        Some("from \"Fix login\" to \"Fix logout\"")
    );
}

#[test]
fn a_bad_name_changes_and_records_nothing() {
    let office = Office::new();
    let (agent, run) = agent_with_session(&office);
    let rename = office.rename_session(unreplaced_texts());
    rename
        .handle(agent.id, Some("Old"), &lead())
        .expect("renamed");
    let too_long = "x".repeat(81);

    for text in [
        None,
        Some(""),
        Some(&*too_long),
        Some("a\nb"),
        Some("a\u{202e}b"),
        Some(" a"),
        Some("a "),
    ] {
        let refused = rename.handle(agent.id, text, &lead());
        assert!(
            matches!(refused, Err(ApplicationError::Invalid(_))),
            "{refused:?}"
        );
    }

    let stored = office.session_names.name_of(run.id).expect("read");
    assert_eq!(stored.expect("name").name.as_deref(), Some("Old"));
    assert_eq!(office.recorder.entries().len(), 1);
}

#[test]
fn an_agent_cannot_replace_a_name_of_the_person_until_the_person_clears_it() {
    let office = Office::new();
    let (agent, _) = agent_with_session(&office);
    let rename = office.rename_session(unreplaced_texts());
    rename
        .handle(agent.id, Some("Mine"), &Actor::User)
        .expect("named");

    let refused = rename.handle(agent.id, Some("Theirs"), &lead());
    assert_eq!(
        refused,
        Err(ApplicationError::Refused(NAMED_BY_PERSON.to_owned()))
    );

    let cleared = rename
        .handle(agent.id, None, &Actor::User)
        .expect("cleared");
    assert_eq!(cleared.name, StoredSessionName::default());
    assert_eq!(
        last_detail(&office).as_deref(),
        Some("from \"Mine\" to none")
    );
    assert!(rename.handle(agent.id, Some("Theirs"), &lead()).is_ok());
}

#[test]
fn a_cleared_task_session_gets_the_name_of_its_task_again() {
    let office = Office::new();
    let (agent, run) = agent_with_session(&office);
    hold_task(&office, &agent, &run);
    let rename = office.rename_session(unreplaced_texts());
    rename
        .handle(agent.id, Some("Mine"), &Actor::User)
        .expect("named");

    let cleared = rename
        .handle(agent.id, None, &Actor::User)
        .expect("cleared");

    assert_eq!(cleared.name.name.as_deref(), Some("add search T-2"));
    assert!(!cleared.name.is_named_by_person);
}

#[test]
fn an_agent_without_a_started_session_has_nothing_to_rename() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    let rename = office.rename_session(unreplaced_texts());
    let no_session = Err(ApplicationError::Invalid(NO_SESSION.to_owned()));
    assert_eq!(
        rename.handle(agent.id, Some("Name"), &Actor::User),
        no_session
    );

    let mut failed = run_of(&agent, 1);
    failed.end(
        ExitResult::SpawnError("no such file".to_owned()),
        Timestamp::from_unix_millis(2),
    );
    office.sessions.insert(&failed).expect("insert");
    assert_eq!(
        rename.handle(agent.id, Some("Name"), &Actor::User),
        no_session
    );
}

#[test]
fn a_secret_that_changes_meanwhile_is_neither_stored_nor_recorded() {
    let office = Office::new();
    let (agent, run) = agent_with_session(&office);
    let rename = office.rename_session(ForgettingRedactor::gate_of(VALUE));

    rename
        .handle(agent.id, Some(&format!("Use {VALUE}")), &Actor::User)
        .expect("renamed");

    let stored = office.session_names.name_of(run.id).expect("read");
    let name = stored.expect("name").name.expect("text");
    assert!(!name.contains(VALUE), "{name}");
    assert!(name.contains("[secret"), "{name}");
    let detail = last_detail(&office).expect("detail");
    assert!(!detail.contains(VALUE), "{detail}");
}
