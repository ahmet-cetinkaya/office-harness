// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use tempfile::TempDir;

use super::*;
use crate::test_support::Office;

fn add_agent(office: &Office, status: AgentStatus) -> Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent("Ana", "claude", folder.path(), status)
}

fn stored_switch(office: &Office, agent_id: AgentId) -> bool {
    office
        .agents
        .find(agent_id)
        .expect("find")
        .expect("agent")
        .keep_awake
}

#[test]
fn a_new_agent_has_the_switch_on() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    assert!(stored_switch(&office, agent.id));
}

#[test]
fn a_working_agent_takes_the_switch_without_a_new_definition_version() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Working);

    let saved = office
        .set_keep_awake()
        .handle(agent.id, false)
        .expect("accepted");

    assert!(saved.is_changed);
    assert!(!stored_switch(&office, agent.id));
    assert_eq!(saved.agent.definition_version, agent.definition_version);
    let entries = office.recorder.entries();
    let entry = entries.last().expect("entry");
    assert_eq!(entry.action, AgentAction::KeepAwakeChange);
    assert_eq!(entry.detail.as_deref(), Some("off"));
}

#[test]
fn a_save_that_changes_nothing_records_nothing() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    let saved = office
        .set_keep_awake()
        .handle(agent.id, true)
        .expect("accepted");

    assert!(!saved.is_changed);
    assert_eq!(office.recorder.entries(), Vec::new());
}

#[test]
fn turning_the_switch_on_again_records_on() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office
        .set_keep_awake()
        .handle(agent.id, false)
        .expect("off");

    office.set_keep_awake().handle(agent.id, true).expect("on");

    let entries = office.recorder.entries();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[1].detail.as_deref(), Some("on"));
}

#[test]
fn an_unknown_agent_changes_nothing() {
    let office = Office::new();

    let error = office
        .set_keep_awake()
        .handle(AgentId::generate(), false)
        .expect_err("unknown");

    assert!(matches!(error, ApplicationError::NotFound(_)), "{error:?}");
    assert_eq!(office.recorder.entries(), Vec::new());
}

#[test]
fn an_archived_agent_keeps_its_switch() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office.agents.archive(agent.id);

    let error = office
        .set_keep_awake()
        .handle(agent.id, false)
        .expect_err("archived");

    assert!(matches!(error, ApplicationError::Archived(_)), "{error:?}");
    assert!(stored_switch(&office, agent.id));
}
