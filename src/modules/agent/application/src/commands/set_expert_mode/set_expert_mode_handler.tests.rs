// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use tempfile::TempDir;

use super::*;
use crate::test_support::Office;

fn add_agent(office: &Office, name: &str) -> Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent(name, "claude", folder.path(), AgentStatus::Stopped)
}

fn is_on(office: &Office, agent_id: AgentId) -> bool {
    office
        .agents
        .find(agent_id)
        .expect("find")
        .expect("agent")
        .is_expert_mode
}

#[test]
fn expert_mode_is_off_for_a_new_agent_and_each_change_adds_one_record_without_text() {
    let office = Office::new();
    let agent = add_agent(&office, "Ana");
    assert!(!is_on(&office, agent.id));

    let on = office.set_expert_mode().handle(agent.id, true).expect("on");
    let off = office
        .set_expert_mode()
        .handle(agent.id, false)
        .expect("off");

    assert!(on.is_changed && off.is_changed);
    let entries = office.recorder.entries();
    let actions: Vec<_> = entries.iter().map(|entry| entry.action).collect();
    assert_eq!(
        actions[actions.len() - 2..],
        [AgentAction::ExpertModeOn, AgentAction::ExpertModeOff]
    );
    assert!(
        entries[entries.len() - 2..]
            .iter()
            .all(|entry| entry.detail.is_none())
    );
}

#[test]
fn a_call_that_changes_nothing_writes_and_records_nothing() {
    let office = Office::new();
    let agent = add_agent(&office, "Ana");
    let before = office.recorder.entries().len();

    let unchanged = office
        .set_expert_mode()
        .handle(agent.id, false)
        .expect("off");

    assert!(!unchanged.is_changed);
    assert_eq!(office.recorder.entries().len(), before);
}

#[test]
fn turning_it_on_for_one_agent_changes_no_other_agent() {
    let office = Office::new();
    let first = add_agent(&office, "Ana");
    let second = add_agent(&office, "Bo");
    let third = add_agent(&office, "Cy");

    office.set_expert_mode().handle(first.id, true).expect("on");

    assert!(is_on(&office, first.id));
    assert!(!is_on(&office, second.id) && !is_on(&office, third.id));
}

#[test]
fn an_unknown_agent_is_not_found_and_an_archived_agent_is_refused() {
    let office = Office::new();
    assert!(matches!(
        office.set_expert_mode().handle(AgentId::generate(), true),
        Err(ApplicationError::NotFound(_))
    ));
    let agent = add_agent(&office, "Ana");
    office.agents.archive(agent.id);

    assert!(matches!(
        office.set_expert_mode().handle(agent.id, true),
        Err(ApplicationError::Archived(_))
    ));
}
