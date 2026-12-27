// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The given briefing (0068 D7) through the real services on a scratch data
//! folder: it is kept over a restart, and the view compares it with the one
//! the office would give now.

mod support;

use agent_application::common::models::{
    BriefingSource, BriefingState, ChangeDelivery, GivenBriefing,
};
use agent_domain::services::{BriefingWay, CutPart};
use agent_domain::value_objects::{AgentCommand, Persona};
use kernel::Timestamp;
use office_harnessd::bootstrap::{self, Services};
use office_harnessd::config::Config;
use support::{agent_named, config_in};

const GIVEN_AT_MILLIS: i64 = 1_700_000_000_000;

fn start(config: &Config) -> Services {
    let log = bootstrap::open_log(config).expect("log");
    bootstrap::start(config, &log).expect("start")
}

#[test]
fn a_given_briefing_survives_a_restart_and_shows_as_given() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let first = start(&config);
    let agent = agent_named(first.machine.id, "Ana");
    first.agents.insert(&agent).expect("agent");
    let current = first.briefing.current(agent.id).expect("current");
    let given = GivenBriefing {
        agent_id: agent.id,
        text: current.text,
        compared_text: Some(current.compared_text),
        given_at: Timestamp::from_unix_millis(GIVEN_AT_MILLIS),
        way: BriefingWay::Typed,
        source: BriefingSource::SessionStart,
        reason: None,
        cut_parts: vec![CutPart::RequestExamples],
        parts: Vec::new(),
        note: None,
        has_typed_text: true,
    };
    first.briefing.record_given(&given).expect("record");
    drop(first);

    let second = start(&config);

    assert_eq!(
        second.briefing.given(agent.id).expect("given"),
        Some(given.clone())
    );
    let view = second
        .briefing
        .view(agent.id, false, &agent.command)
        .expect("view");
    assert_eq!(view.state, BriefingState::Briefed);
    assert_eq!(view.way, Some(BriefingWay::Typed));
    assert_eq!(view.given_at, Some(given.given_at));
    assert_eq!(view.cut_parts, vec![CutPart::RequestExamples]);
}

#[test]
fn a_persona_set_after_the_briefing_shows_as_a_change_for_the_next_start() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    let services = start(&config);
    let agent = agent_named(services.machine.id, "Ana");
    services.agents.insert(&agent).expect("agent");
    let current = services.briefing.current(agent.id).expect("current");
    services
        .briefing
        .record_given(&GivenBriefing {
            agent_id: agent.id,
            text: current.text,
            compared_text: Some(current.compared_text),
            given_at: Timestamp::from_unix_millis(GIVEN_AT_MILLIS),
            way: BriefingWay::StartInstructions,
            source: BriefingSource::SessionStart,
            reason: None,
            cut_parts: Vec::new(),
            parts: Vec::new(),
            note: None,
            has_typed_text: false,
        })
        .expect("record");
    let persona = Persona::parse("Careful with tests").expect("persona");
    services
        .agents
        .write_persona(agent.id, persona.as_ref())
        .expect("persona");

    let view = services
        .briefing
        .view(agent.id, false, &agent.command)
        .expect("view");

    assert_eq!(view.state, BriefingState::Changed);
    assert_eq!(view.delivery, Some(ChangeDelivery::NextStart));
    assert!(
        view.current_text
            .is_some_and(|text| text.contains("Careful with tests"))
    );
}

#[test]
fn a_never_started_agent_of_an_unknown_kind_shows_no_briefing_with_the_reason() {
    let folder = tempfile::tempdir().expect("folder");
    let services = start(&config_in(&folder));
    let mut agent = agent_named(services.machine.id, "Ana");
    agent.command = AgentCommand::parse("bash").expect("command");
    services.agents.insert(&agent).expect("agent");

    let view = services
        .briefing
        .view(agent.id, false, &agent.command)
        .expect("view");

    assert_eq!(view.state, BriefingState::NoBriefing);
    assert_eq!(view.way, Some(BriefingWay::None));
    assert_eq!(
        view.reason.as_deref(),
        Some("The program is not a CLI that the office knows")
    );
}
