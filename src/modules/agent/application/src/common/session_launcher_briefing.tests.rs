// SPDX-License-Identifier: AGPL-3.0-or-later

//! The briefing at a session start (0068 D2, D3, D7, D13): the argument ways
//! reach the command line as one argument, the row is kept after the spawn,
//! and a start that cannot pass the briefing hands it to the caller.

use agent_domain::enums::AgentStatus;
use agent_domain::services::BriefingWay;
use kernel::Actor;

use super::agent_with;
use crate::common::models::{AgentAction, BriefingSource};
use crate::common::session_launcher::StartOutcome;
use crate::test_support::Office;

const TEXT: &str = "You are Ana.\nUse the office channel.";

fn start(office: &Office, command: &str) -> (agent_domain::entities::Agent, StartOutcome) {
    let agent = agent_with(office, command, AgentStatus::Stopped);
    let outcome = office.start_agent().handle(agent.id).expect("start");
    (agent, outcome)
}

#[test]
fn a_new_claude_session_gets_the_briefing_as_one_argument_and_the_row_is_kept_after_the_spawn() {
    let office = Office::new();
    office.briefings.say(TEXT);

    let (agent, outcome) = start(&office, "claude");

    let started = office.terminals.started();
    let arguments = &started[0].arguments;
    let at = arguments
        .iter()
        .position(|argument| argument == "--append-system-prompt")
        .expect("the option");
    assert_eq!(arguments[at + 1], TEXT);
    assert_eq!(outcome.briefing_to_queue, None);
    let given = office.briefings.given_to(agent.id).expect("a row");
    assert_eq!(
        (given.way, given.source, given.text.as_str()),
        (
            BriefingWay::StartInstructions,
            BriefingSource::SessionStart,
            TEXT
        )
    );
    let entries = office.recorder.entries();
    let entry = entries
        .iter()
        .find(|entry| entry.action == AgentAction::BriefingGiven)
        .expect("a record");
    assert_eq!(entry.actor, Actor::Office);
    assert_eq!(entry.detail.as_deref(), Some("start_instructions"));
}

#[test]
fn a_script_starts_with_no_argument_and_gets_the_none_row_without_a_record() {
    let office = Office::new();
    office.briefings.say(TEXT);

    let (agent, _outcome) = start(&office, "./run.sh");

    assert!(
        !office.terminals.started()[0]
            .arguments
            .iter()
            .any(|argument| argument == TEXT)
    );
    let given = office.briefings.given_to(agent.id).expect("a none row");
    assert_eq!(given.way, BriefingWay::None);
    assert_eq!(given.text, "");
    assert!(given.reason.is_some());
    assert!(
        !office
            .recorder
            .entries()
            .iter()
            .any(|entry| entry.action == AgentAction::BriefingGiven)
    );
}

#[test]
fn a_batch_file_start_passes_no_argument_keeps_no_row_and_hands_the_text_to_the_caller() {
    let office = Office::new();
    office.briefings.say(TEXT);
    office.terminals.make_batch_script("claude");

    let (agent, outcome) = start(&office, "claude");

    assert!(
        !office.terminals.started()[0]
            .arguments
            .iter()
            .any(|argument| argument == TEXT)
    );
    assert_eq!(office.briefings.given_to(agent.id), None);
    let queued = outcome.briefing_to_queue.expect("the text to queue");
    assert_eq!(
        (queued.text.as_str(), queued.way),
        (TEXT, BriefingWay::Typed)
    );
}

#[test]
fn a_start_that_types_its_briefing_puts_it_at_the_head_of_the_queue_once() {
    let office = Office::new();
    office.briefings.say(TEXT);
    office.terminals.make_batch_script("claude");

    let (agent, _outcome) = start(&office, "claude");

    assert_eq!(office.briefings.queued(), vec![agent.id]);
}

#[test]
fn a_start_that_passes_its_briefing_as_an_argument_queues_nothing() {
    let office = Office::new();
    office.briefings.say(TEXT);

    let _started = start(&office, "claude");

    assert_eq!(office.briefings.queued(), Vec::new());
}

#[test]
fn a_start_that_fails_queues_nothing() {
    let office = Office::new();
    office.briefings.say(TEXT);
    office.terminals.make_batch_script("claude");
    office.terminals.make_unstartable("claude");
    let agent = agent_with(&office, "claude", AgentStatus::Stopped);

    let _refused = office.start_agent().handle(agent.id);

    assert_eq!(office.briefings.queued(), Vec::new());
}

#[test]
fn a_briefing_that_cannot_be_built_starts_the_session_without_it_and_keeps_the_reason() {
    let office = Office::new();

    let (agent, outcome) = start(&office, "claude");

    assert_eq!(outcome.failure, None);
    assert!(
        !office.terminals.started()[0]
            .arguments
            .iter()
            .any(|argument| argument == "--append-system-prompt")
    );
    assert_eq!(office.briefings.given_to(agent.id), None);
    assert_eq!(office.briefings.failures().len(), 1);
    assert_eq!(outcome.briefing_to_queue, None);
}
