// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn only_a_start_a_session_or_sleep_locks_the_definition() {
    let locking: Vec<AgentStatus> = AgentStatus::ALL
        .into_iter()
        .filter(|status| status.locks_definition())
        .collect();

    assert_eq!(
        locking,
        [
            AgentStatus::Starting,
            AgentStatus::Working,
            AgentStatus::WaitingForInput,
            AgentStatus::Asleep,
        ]
    );
}

#[test]
fn a_stopped_exited_failed_or_interrupted_agent_keeps_its_definition_open() {
    for status in [
        AgentStatus::Stopped,
        AgentStatus::Exited,
        AgentStatus::Failed,
        AgentStatus::Interrupted,
    ] {
        assert!(!status.locks_definition(), "{status}");
    }
}

#[test]
fn an_asleep_agent_locks_the_definition_though_it_is_not_running() {
    assert!(AgentStatus::Asleep.locks_definition());
    assert!(!AgentStatus::Asleep.is_running());
}
