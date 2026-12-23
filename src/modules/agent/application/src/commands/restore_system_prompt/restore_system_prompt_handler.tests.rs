// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use tempfile::TempDir;

use super::*;
use crate::test_support::{ForgettingRedactor, Office};

const DEFAULT_TEXT: &str = "The default text of the role.";

fn add_agent(office: &Office, name: &str) -> Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent(name, "claude", folder.path(), AgentStatus::Working)
}

fn with_custom_text(office: &Office, name: &str, text: &str) -> Agent {
    let agent = add_agent(office, name);
    office.agents.write_expert_mode(agent.id, true).expect("on");
    office
        .set_system_prompt()
        .handle(agent.id, text)
        .expect("saved");
    agent
}

fn stored(office: &Office, agent_id: AgentId) -> Option<String> {
    office
        .agents
        .find(agent_id)
        .expect("find")
        .expect("agent")
        .system_prompt
        .map(|text| text.as_str().to_owned())
}

#[test]
fn a_restore_clears_the_custom_text_and_records_the_old_and_the_new_text_in_use() {
    let office = Office::new();
    office.briefings.default_system_prompt_is(DEFAULT_TEXT);
    let agent = with_custom_text(&office, "Ana", "Mine.x");

    let restored = office
        .restore_system_prompt()
        .handle(agent.id)
        .expect("restored");

    assert!(restored.is_changed);
    assert_eq!(stored(&office, agent.id), None);
    let entries = office.recorder.entries();
    let entry = entries.last().expect("entry");
    assert_eq!(entry.action, AgentAction::SystemPromptRestore);
    assert_eq!(
        entry.detail.as_deref(),
        Some("from \"Mine.x\" to \"The default text of the role.\"")
    );
}

#[test]
fn a_restore_needs_no_expert_mode() {
    let office = Office::new();
    office.briefings.default_system_prompt_is(DEFAULT_TEXT);
    let agent = with_custom_text(&office, "Ana", "Mine.");
    office
        .set_expert_mode()
        .handle(agent.id, false)
        .expect("off");

    office
        .restore_system_prompt()
        .handle(agent.id)
        .expect("restored");

    assert_eq!(stored(&office, agent.id), None);
}

#[test]
fn an_agent_with_no_custom_text_writes_and_records_nothing() {
    let office = Office::new();
    office.briefings.default_system_prompt_is(DEFAULT_TEXT);
    let agent = add_agent(&office, "Ana");
    let before = office.recorder.entries().len();

    let restored = office
        .restore_system_prompt()
        .handle(agent.id)
        .expect("restored");

    assert!(!restored.is_changed);
    assert_eq!(office.recorder.entries().len(), before);
}

#[test]
fn a_second_restore_after_the_first_changes_nothing_and_records_nothing() {
    let office = Office::new();
    let agent = with_custom_text(&office, "Ana", "Mine.");
    office
        .restore_system_prompt()
        .handle(agent.id)
        .expect("restored");
    let before = office.recorder.entries().len();

    let again = office
        .restore_system_prompt()
        .handle(agent.id)
        .expect("restored again");

    assert!(!again.is_changed);
    assert_eq!(office.recorder.entries().len(), before);
}

#[test]
fn a_ceo_with_no_guide_shows_no_new_text_in_the_record() {
    let office = Office::new();
    let agent = with_custom_text(&office, "Ana", "Mine.");

    office
        .restore_system_prompt()
        .handle(agent.id)
        .expect("restored");

    let entries = office.recorder.entries();
    assert_eq!(
        entries.last().expect("entry").detail.as_deref(),
        Some("from \"Mine.\" to none")
    );
}

#[test]
fn restoring_one_agent_leaves_another_agents_text() {
    let office = Office::new();
    let first = with_custom_text(&office, "Ana", "First.");
    let second = with_custom_text(&office, "Bo", "Second.");

    office
        .restore_system_prompt()
        .handle(first.id)
        .expect("restored");

    assert_eq!(stored(&office, first.id), None);
    assert_eq!(stored(&office, second.id).as_deref(), Some("Second."));
}

#[test]
fn an_unknown_agent_is_not_found_and_an_archived_agent_is_refused() {
    let office = Office::new();
    assert!(matches!(
        office.restore_system_prompt().handle(AgentId::generate()),
        Err(ApplicationError::NotFound(_))
    ));
    let agent = with_custom_text(&office, "Ana", "Mine.");
    office.agents.archive(agent.id);

    assert!(matches!(
        office.restore_system_prompt().handle(agent.id),
        Err(ApplicationError::Archived(_))
    ));
    assert_eq!(stored(&office, agent.id).as_deref(), Some("Mine."));
}

#[test]
fn a_secret_that_changes_during_a_restore_leaves_no_value_in_the_record() {
    let office = Office::new();
    office.briefings.default_system_prompt_is(DEFAULT_TEXT);
    let agent = with_custom_text(&office, "Ana", "Use hunter22.");
    let handler = RestoreSystemPromptHandler::new(
        office.agents.clone(),
        office.briefings.clone(),
        office.journal(),
        ForgettingRedactor::gate_of("hunter22"),
    );

    handler.handle(agent.id).expect("restored");

    assert_eq!(
        office
            .recorder
            .entries()
            .last()
            .expect("entry")
            .detail
            .as_deref(),
        Some("from \"Use [secret API_KEY].\" to \"The default text of the role.\"")
    );
}
