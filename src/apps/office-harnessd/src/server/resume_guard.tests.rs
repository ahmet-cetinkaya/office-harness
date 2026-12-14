// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn an_agent_is_guarded_while_it_holds_a_token() {
    let guard = ResumeGuard::default();
    let agent = AgentId::from_u128(1);
    assert!(!guard.contains(agent));

    let token = guard.add(agent);
    assert!(guard.contains(agent));
    assert!(!guard.contains(AgentId::from_u128(2)));

    drop(token);
    assert!(!guard.contains(agent));
}

#[test]
fn a_second_token_that_drops_first_leaves_the_guard_of_the_first_in_place() {
    let guard = ResumeGuard::default();
    let agent = AgentId::from_u128(1);
    let first = guard.add(agent);
    let second = guard.add(agent);

    drop(second);
    assert!(guard.contains(agent));

    drop(first);
    assert!(!guard.contains(agent));
}

#[test]
fn clones_share_the_tokens() {
    let guard = ResumeGuard::default();
    let agent = AgentId::from_u128(1);
    let token = guard.add(agent);
    assert!(guard.clone().contains(agent));
    drop(token);
}
