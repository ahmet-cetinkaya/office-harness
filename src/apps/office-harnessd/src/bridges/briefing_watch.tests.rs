// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::BriefingSource;
use agent_domain::value_objects::{AgentCommand, DisplayName, MachineId};

use super::*;

fn agent_running(command: &str) -> Agent {
    let mut agent = Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", "Ana").expect("name"),
        AgentCommand::parse(command).expect("command"),
        Some(std::env::temp_dir()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(1),
    )
    .expect("agent");
    agent.status = AgentStatus::Working;
    agent
}

fn given(agent: &Agent, way: BriefingWay) -> GivenBriefing {
    GivenBriefing {
        agent_id: agent.id,
        text: "given".to_owned(),
        given_at: Timestamp::from_unix_millis(2),
        way,
        source: BriefingSource::SessionStart,
        reason: None,
        cut_parts: Vec::new(),
    }
}

#[test]
fn a_briefed_agent_of_a_known_kind_takes_updates_while_it_waits_or_works() {
    let mut agent = agent_running("claude");
    let given = given(&agent, BriefingWay::StartInstructions);

    assert!(takes_briefing_updates(&agent, Some(&given)));
    agent.status = AgentStatus::WaitingForInput;
    assert!(takes_briefing_updates(&agent, Some(&given)));
}

#[test]
fn a_starting_asleep_or_stopped_agent_takes_no_update() {
    let mut agent = agent_running("claude");
    let given = given(&agent, BriefingWay::StartInstructions);

    for status in [
        AgentStatus::Starting,
        AgentStatus::Asleep,
        AgentStatus::Stopped,
        AgentStatus::Interrupted,
    ] {
        agent.status = status;
        assert!(!takes_briefing_updates(&agent, Some(&given)), "{status:?}");
    }
}

#[test]
fn an_agent_given_no_briefing_never_takes_an_update() {
    let agent = agent_running("claude");
    let none = given(&agent, BriefingWay::None);

    assert!(!takes_briefing_updates(&agent, Some(&none)));
}

#[test]
fn a_shell_never_takes_an_update_even_with_an_old_row_of_a_known_kind() {
    let shell = agent_running("bash");
    let old_row = given(&shell, BriefingWay::StartInstructions);

    assert!(!takes_briefing_updates(&shell, None));
    assert!(!takes_briefing_updates(&shell, Some(&old_row)));
    assert!(takes_briefing_updates(&agent_running("claude"), None));
}
