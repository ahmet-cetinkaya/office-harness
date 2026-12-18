// SPDX-License-Identifier: AGPL-3.0-or-later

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

#[test]
fn an_agent_of_a_known_kind_takes_updates_while_it_works_or_waits() {
    let mut agent = agent_running("claude");

    assert!(takes_briefing_updates(&agent));
    agent.status = AgentStatus::WaitingForInput;
    assert!(takes_briefing_updates(&agent));
}

#[test]
fn a_starting_asleep_or_stopped_agent_takes_no_update() {
    let mut agent = agent_running("claude");

    for status in [
        AgentStatus::Starting,
        AgentStatus::Asleep,
        AgentStatus::Stopped,
        AgentStatus::Interrupted,
    ] {
        agent.status = status;
        assert!(!takes_briefing_updates(&agent), "{status:?}");
    }
}

#[test]
fn a_shell_or_a_script_never_takes_an_update() {
    assert!(!takes_briefing_updates(&agent_running("bash")));
    assert!(!takes_briefing_updates(&agent_running("build-script")));
}
