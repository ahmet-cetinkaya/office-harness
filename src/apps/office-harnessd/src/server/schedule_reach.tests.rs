// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::Role;
use schedule_domain::TempTemplate;

use super::*;

const CEO: u128 = 1;
const LEAD: u128 = 2;
const MEMBER: u128 = 3;
const OTHER_LEAD: u128 = 4;
const OTHER_MEMBER: u128 = 5;

fn id(number: u128) -> AgentId {
    AgentId::from_u128(number)
}

fn row(agent: u128, role: Role, parent: Option<u128>) -> TreeRow {
    TreeRow {
        agent_id: id(agent),
        name: format!("agent {agent}"),
        role: Some(role),
        parent_agent_id: parent.map(id),
        team_id: None,
    }
}

fn tree() -> Vec<TreeRow> {
    vec![
        row(CEO, Role::Ceo, None),
        row(LEAD, Role::Lead, Some(CEO)),
        row(MEMBER, Role::Member, Some(LEAD)),
        row(OTHER_LEAD, Role::Lead, Some(CEO)),
        row(OTHER_MEMBER, Role::Member, Some(OTHER_LEAD)),
    ]
}

fn maker(agent: u128) -> Actor {
    Actor::Agent {
        id: id(agent),
        name: "anything".to_owned(),
    }
}

fn new_temp(parent: u128) -> Target {
    Target::NewTemp(TempTemplate {
        parent: id(parent),
        cli_command: "claude".to_owned(),
        working_folder: "/tmp".to_owned(),
        own_worktree: false,
    })
}

#[test]
fn a_descendant_target_of_the_person_is_in_reach() {
    assert!(subtree_schedule(
        &tree(),
        id(LEAD),
        &Target::Agent(id(MEMBER)),
        &Actor::Person
    ));
}

#[test]
fn the_agent_itself_and_an_outside_target_are_out_of_reach() {
    for target in [LEAD, OTHER_MEMBER, OTHER_LEAD, CEO] {
        assert!(!subtree_schedule(
            &tree(),
            id(LEAD),
            &Target::Agent(id(target)),
            &Actor::Person
        ));
    }
}

#[test]
fn the_ceo_reaches_every_other_agent() {
    assert!(subtree_schedule(
        &tree(),
        id(CEO),
        &Target::Agent(id(OTHER_MEMBER)),
        &Actor::Person
    ));
}

#[test]
fn a_new_temp_parent_is_the_agent_or_below_it() {
    assert!(subtree_schedule(
        &tree(),
        id(LEAD),
        &new_temp(LEAD),
        &Actor::Person
    ));
    assert!(subtree_schedule(
        &tree(),
        id(CEO),
        &new_temp(OTHER_LEAD),
        &Actor::Person
    ));
    assert!(!subtree_schedule(
        &tree(),
        id(LEAD),
        &new_temp(OTHER_LEAD),
        &Actor::Person
    ));
}

#[test]
fn a_maker_above_or_beside_is_out_of_reach_even_for_a_target_inside() {
    let target = Target::Agent(id(MEMBER));
    assert!(!subtree_schedule(&tree(), id(LEAD), &target, &maker(CEO)));
    assert!(!subtree_schedule(
        &tree(),
        id(LEAD),
        &target,
        &maker(OTHER_LEAD)
    ));
}

#[test]
fn the_agent_itself_and_a_descendant_maker_are_in_reach() {
    let target = Target::Agent(id(MEMBER));
    assert!(subtree_schedule(&tree(), id(LEAD), &target, &maker(LEAD)));
    assert!(subtree_schedule(&tree(), id(CEO), &target, &maker(MEMBER)));
}

#[test]
fn a_maker_that_left_the_tree_is_out_of_reach_whatever_its_name() {
    let gone = maker(99);
    assert!(!subtree_schedule(
        &tree(),
        id(LEAD),
        &Target::Agent(id(MEMBER)),
        &gone
    ));
}
