// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::enums::AgentStatus;
use tempfile::TempDir;

use super::*;
use crate::test_support::{ForgettingRedactor, Office};

fn add_agent(office: &Office, status: AgentStatus) -> Agent {
    let folder = TempDir::new().expect("folder");
    office.add_agent("Ana", "claude", folder.path(), status)
}

fn stored_persona(office: &Office, agent_id: AgentId) -> Option<String> {
    office
        .agents
        .find(agent_id)
        .expect("find")
        .expect("agent")
        .persona
        .map(|persona| persona.as_str().to_owned())
}

#[test]
fn a_working_agent_takes_a_persona_without_a_new_definition_version() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Working);

    let saved = office
        .set_persona()
        .handle(agent.id, Some("Careful.\r\nAsk first."))
        .expect("accepted");

    assert!(saved.is_changed);
    assert_eq!(
        stored_persona(&office, agent.id).as_deref(),
        Some("Careful.\nAsk first.")
    );
    assert_eq!(saved.agent.definition_version, agent.definition_version);
    let entries = office.recorder.entries();
    let entry = entries.last().expect("entry");
    assert_eq!(entry.action, AgentAction::PersonaChange);
    assert_eq!(
        entry.detail.as_deref(),
        Some("from none to \"Careful.\u{240a}Ask first.\"")
    );
}

#[test]
fn a_blank_or_missing_text_clears_the_persona() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office
        .set_persona()
        .handle(agent.id, Some("Calm"))
        .expect("set");

    for text in [Some("  \n "), None] {
        office
            .set_persona()
            .handle(agent.id, text)
            .expect("cleared");
        assert_eq!(stored_persona(&office, agent.id), None);
    }
    let entries = office.recorder.entries();
    assert_eq!(entries.len(), 2, "the second clear changes nothing");
    assert_eq!(entries[1].detail.as_deref(), Some("from \"Calm\" to none"));
}

#[test]
fn a_text_that_breaks_a_rule_is_refused_and_changes_nothing() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);

    for (text, message) in [
        (
            "tab\there",
            "A persona holds line breaks and no other control character",
        ),
        (&*"x".repeat(2001), "A persona has at most 2,000 characters"),
    ] {
        let error = office
            .set_persona()
            .handle(agent.id, Some(text))
            .expect_err("refused");
        assert_eq!(error, ApplicationError::Invalid(message.to_owned()));
    }
    assert_eq!(stored_persona(&office, agent.id), None);
    assert_eq!(office.recorder.entries(), Vec::new());
}

#[test]
fn an_archived_agent_keeps_its_persona() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    office.agents.archive(agent.id);

    let error = office
        .set_persona()
        .handle(agent.id, Some("Calm"))
        .expect_err("archived");

    assert!(matches!(error, ApplicationError::Archived(_)), "{error:?}");
    assert_eq!(stored_persona(&office, agent.id), None);
}

#[test]
fn a_secret_that_changes_during_a_save_leaves_no_value_in_the_text_or_the_record() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    let old = Persona::parse("Old hunter22.")
        .expect("rules")
        .expect("text");
    office
        .agents
        .write_persona(agent.id, Some(&old))
        .expect("as an earlier version stored it");
    let handler = SetPersonaHandler::new(
        office.agents.clone(),
        office.journal(),
        ForgettingRedactor::gate_of("hunter22"),
    );

    handler
        .handle(agent.id, Some("New hunter22."))
        .expect("saved");

    assert_eq!(
        stored_persona(&office, agent.id).as_deref(),
        Some("New [secret API_KEY].")
    );
    assert_eq!(
        office
            .recorder
            .entries()
            .last()
            .expect("entry")
            .detail
            .as_deref(),
        Some("from \"Old [secret API_KEY].\" to \"New [secret API_KEY].\"")
    );
}

#[test]
fn a_persona_that_its_placeholder_makes_too_long_is_refused_and_the_old_one_stays() {
    let office = Office::new();
    let agent = add_agent(&office, AgentStatus::Stopped);
    let handler = SetPersonaHandler::new(
        office.agents.clone(),
        office.journal(),
        ForgettingRedactor::gate_of("hunter22"),
    );
    let text = format!("{}hunter22", "a".repeat(1_992));

    let error = handler.handle(agent.id, Some(&text)).expect_err("too long");

    assert_eq!(error, ApplicationError::from(AgentError::PersonaTooLong));
    assert_eq!(stored_persona(&office, agent.id), None);
}
