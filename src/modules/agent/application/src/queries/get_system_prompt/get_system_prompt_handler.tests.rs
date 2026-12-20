// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use kernel::StreamRedactor;
use tempfile::TempDir;

use super::*;
use crate::test_support::Office;

fn add_agent(office: &Office) -> agent_domain::entities::Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped)
}

fn handler(office: &Office) -> GetSystemPromptHandler {
    GetSystemPromptHandler::new(
        office.agents.clone(),
        office.briefings.clone(),
        Arc::new(kernel::NoRedaction),
    )
}

#[test]
fn an_agent_with_no_custom_text_shows_the_default_with_its_length() {
    let office = Office::new();
    office.briefings.default_system_prompt_is("Default text.");
    let agent = add_agent(&office);

    let view = handler(&office).handle(agent.id).expect("view");

    assert_eq!(view.text, "Default text.");
    assert_eq!(view.source, SystemPromptSource::Default);
    assert_eq!((view.length, view.max_length), (13, 4_000));
    assert!(!view.is_expert_mode && !view.can_restore);
}

#[test]
fn a_custom_text_wins_and_can_be_restored_even_with_expert_mode_off() {
    let office = Office::new();
    office.briefings.default_system_prompt_is("Default text.");
    let agent = add_agent(&office);
    office.agents.write_expert_mode(agent.id, true).expect("on");
    office
        .set_system_prompt()
        .handle(agent.id, "Mine.")
        .expect("saved");
    office
        .agents
        .write_expert_mode(agent.id, false)
        .expect("off");

    let view = handler(&office).handle(agent.id).expect("view");

    assert_eq!(view.text, "Mine.");
    assert_eq!(view.source, SystemPromptSource::Custom);
    assert!(!view.is_expert_mode && view.can_restore);
}

#[test]
fn a_ceo_with_no_default_and_no_custom_text_shows_no_text() {
    let office = Office::new();
    let agent = add_agent(&office);

    let view = handler(&office).handle(agent.id).expect("view");

    assert_eq!((view.text.as_str(), view.length), ("", 0));
    assert_eq!(view.source, SystemPromptSource::Default);
}

struct Replacing;

impl TextRedactor for Replacing {
    fn redact_text(&self, text: &str) -> String {
        text.replace("hunter2", "[secret KEY]")
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        kernel::NoRedaction.stream()
    }
}

#[test]
fn a_stored_secret_value_shows_as_its_placeholder() {
    let office = Office::new();
    office.briefings.default_system_prompt_is("Key hunter2.");
    let agent = add_agent(&office);
    let handler = GetSystemPromptHandler::new(
        office.agents.clone(),
        office.briefings.clone(),
        Arc::new(Replacing),
    );

    let view = handler.handle(agent.id).expect("view");

    assert_eq!(view.text, "Key [secret KEY].");
    assert_eq!(view.length, 17);
}

#[test]
fn an_unknown_agent_is_not_found() {
    let office = Office::new();

    assert!(matches!(
        handler(&office).handle(AgentId::generate()),
        Err(ApplicationError::NotFound(_))
    ));
}
