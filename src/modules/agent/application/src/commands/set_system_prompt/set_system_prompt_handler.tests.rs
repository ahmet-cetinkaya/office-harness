// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use kernel::{StreamRedactor, TextRedactor};
use tempfile::TempDir;

use super::*;
use crate::test_support::Office;

const DEFAULT_TEXT: &str = "The default text of the role.";

fn add_agent(office: &Office) -> Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent("Ana", "claude", folder.path(), AgentStatus::Working)
}

fn expert_agent(office: &Office) -> Agent {
    let agent = add_agent(office);
    office.agents.write_expert_mode(agent.id, true).expect("on");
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

fn records(office: &Office) -> usize {
    office.recorder.entries().len()
}

#[test]
fn a_save_while_expert_mode_is_off_is_refused_with_the_reason_and_stores_and_records_nothing() {
    let office = Office::new();
    let agent = add_agent(&office);
    let before = records(&office);

    let error = office
        .set_system_prompt()
        .handle(agent.id, "Be brief.")
        .expect_err("refused");

    assert_eq!(
        error,
        ApplicationError::Refused("Expert mode is off for this agent".to_owned())
    );
    assert_eq!(stored(&office, agent.id), None);
    assert_eq!(records(&office), before);
}

#[test]
fn a_switch_turned_off_after_the_load_still_refuses_the_save() {
    let office = Office::new();
    let agent = expert_agent(&office);
    office
        .set_system_prompt()
        .handle(agent.id, "First.")
        .expect("saved while on");
    office
        .agents
        .write_expert_mode(agent.id, false)
        .expect("off in another window");
    let before = records(&office);

    let error = office
        .set_system_prompt()
        .handle(agent.id, "Second.")
        .expect_err("refused");

    assert!(matches!(error, ApplicationError::Refused(_)));
    assert_eq!(stored(&office, agent.id).as_deref(), Some("First."));
    assert_eq!(records(&office), before);
}

#[test]
fn a_text_that_breaks_a_rule_is_refused_naming_the_rule_and_the_earlier_text_stays() {
    let office = Office::new();
    let agent = expert_agent(&office);
    office
        .set_system_prompt()
        .handle(agent.id, "Earlier.")
        .expect("saved");
    let cases = [
        ("a".repeat(4_001), "at most 4,000 characters"),
        ("tab\there".to_owned(), "no other control character"),
        ("bell\u{7}".to_owned(), "no other control character"),
        ("del\u{7f}".to_owned(), "no other control character"),
        ("next\u{85}line".to_owned(), "no other control character"),
        (" \n ".to_owned(), "must not be blank"),
    ];
    let before = records(&office);

    for (text, rule) in cases {
        let error = office
            .set_system_prompt()
            .handle(agent.id, &text)
            .expect_err("refused");

        let ApplicationError::Invalid(message) = error else {
            panic!("{error:?}");
        };
        assert!(message.contains(rule), "{message}");
    }

    assert_eq!(stored(&office, agent.id).as_deref(), Some("Earlier."));
    assert_eq!(records(&office), before);
}

#[test]
fn a_text_of_4000_characters_is_kept() {
    let office = Office::new();
    let agent = expert_agent(&office);
    let text = "a".repeat(4_000);

    office
        .set_system_prompt()
        .handle(agent.id, &text)
        .expect("saved");

    assert_eq!(stored(&office, agent.id), Some(text));
}

#[test]
fn a_first_save_records_the_default_text_as_the_old_one_and_the_new_text() {
    let office = Office::new();
    office.briefings.default_system_prompt_is(DEFAULT_TEXT);
    let agent = expert_agent(&office);

    let saved = office
        .set_system_prompt()
        .handle(agent.id, "Line one\r\nLine two")
        .expect("saved");

    assert_eq!(saved.agent.definition_version, agent.definition_version);
    let entries = office.recorder.entries();
    let entry = entries.last().expect("entry");
    assert_eq!(entry.action, AgentAction::SystemPromptChange);
    assert_eq!(
        entry.detail.as_deref(),
        Some("from \"The default text of the role.\" to \"Line one\u{240a}Line two\"")
    );
}

#[test]
fn a_later_save_records_the_custom_text_as_the_old_one_and_the_later_save_wins() {
    let office = Office::new();
    office.briefings.default_system_prompt_is(DEFAULT_TEXT);
    let agent = expert_agent(&office);

    for text in ["First.", "Second."] {
        office
            .set_system_prompt()
            .handle(agent.id, text)
            .expect("saved");
    }

    assert_eq!(stored(&office, agent.id).as_deref(), Some("Second."));
    let entries = office.recorder.entries();
    let details: Vec<_> = entries
        .iter()
        .filter(|entry| entry.action == AgentAction::SystemPromptChange)
        .map(|entry| entry.detail.clone().expect("detail"))
        .collect();
    assert_eq!(details[1], "from \"First.\" to \"Second.\"");
}

#[test]
fn a_save_of_the_text_already_in_use_is_kept_and_recorded() {
    let office = Office::new();
    office.briefings.default_system_prompt_is(DEFAULT_TEXT);
    let agent = expert_agent(&office);

    office
        .set_system_prompt()
        .handle(agent.id, DEFAULT_TEXT)
        .expect("saved");

    assert_eq!(stored(&office, agent.id).as_deref(), Some(DEFAULT_TEXT));
    assert_eq!(
        office
            .recorder
            .entries()
            .last()
            .expect("entry")
            .detail
            .as_deref(),
        Some(format!("from \"{DEFAULT_TEXT}\" to \"{DEFAULT_TEXT}\"").as_str())
    );
}

#[test]
fn turning_expert_mode_off_keeps_the_custom_text_in_use() {
    let office = Office::new();
    let agent = expert_agent(&office);
    office
        .set_system_prompt()
        .handle(agent.id, "Mine.")
        .expect("saved");

    office
        .set_expert_mode()
        .handle(agent.id, false)
        .expect("off");

    assert_eq!(stored(&office, agent.id).as_deref(), Some("Mine."));
}

/// Replaces each listed value by `[secret NAME]`, as the office does.
struct ReplacingRedactor(&'static str, &'static str);

impl TextRedactor for ReplacingRedactor {
    fn redact_text(&self, text: &str) -> String {
        text.replace(self.0, &format!("[secret {}]", self.1))
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        kernel::NoRedaction.stream()
    }
}

#[test]
fn the_record_holds_no_stored_secret_value() {
    let office = Office::new();
    office
        .briefings
        .default_system_prompt_is("The key is hunter2.");
    let agent = expert_agent(&office);
    let handler = SetSystemPromptHandler::new(
        office.agents.clone(),
        office.briefings.clone(),
        office.journal(),
        BriefingTextGate::new(Arc::new(ReplacingRedactor("hunter2", "API_KEY"))),
    );

    handler
        .handle(agent.id, "Use hunter2 only.")
        .expect("saved");

    let entries = office.recorder.entries();
    let detail = entries
        .last()
        .expect("entry")
        .detail
        .clone()
        .expect("detail");
    assert_eq!(
        detail,
        "from \"The key is [secret API_KEY].\" to \"Use [secret API_KEY] only.\""
    );
}

#[test]
fn an_unknown_agent_is_not_found_and_an_archived_agent_is_refused() {
    let office = Office::new();
    assert!(matches!(
        office
            .set_system_prompt()
            .handle(AgentId::generate(), "Text."),
        Err(ApplicationError::NotFound(_))
    ));
    let agent = expert_agent(&office);
    office.agents.archive(agent.id);

    assert!(matches!(
        office.set_system_prompt().handle(agent.id, "Text."),
        Err(ApplicationError::Archived(_))
    ));
    assert_eq!(stored(&office, agent.id), None);
}
