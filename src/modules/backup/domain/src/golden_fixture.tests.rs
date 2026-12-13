// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::test_support::{FIXTURE, NOW_MS, sample};
use crate::{AgentRole, HoldSetter, Link, Maker, RepeatKind, Target, codec, structural_checks};

#[test]
fn golden_fixture_passes_every_check() {
    structural_checks::check(&sample(), NOW_MS).expect("the fixture is a valid file");
}

#[test]
fn golden_fixture_is_byte_stable_through_the_codec() {
    assert_eq!(codec::write(&sample()).expect("written"), FIXTURE);
}

#[test]
fn every_link_form_reads_back_in_each_link_field() {
    let document = sample();
    let parents: Vec<&Link> = document.agents.iter().map(|agent| &agent.parent).collect();
    assert!(parents.contains(&&Link::None));
    assert!(parents.contains(&&Link::Ref("a1".to_owned())));
    assert!(parents.contains(&&Link::NotCarried("Former lead".to_owned())));

    let targets: Vec<&Target> = document.schedules.iter().map(|s| &s.target).collect();
    assert!(targets.contains(&&Target::Agent(Link::Ref("a2".to_owned()))));
    assert!(targets.contains(&&Target::Agent(Link::NotCarried("Gone agent".to_owned()))));

    let temp_parents: Vec<&Link> = document
        .schedules
        .iter()
        .filter_map(|s| match &s.target {
            Target::NewTemp(temp) => Some(&temp.parent),
            Target::Agent(_) => None,
        })
        .collect();
    assert!(temp_parents.contains(&&Link::Ref("a2".to_owned())));
    assert!(temp_parents.contains(&&Link::NotCarried("Gone lead".to_owned())));

    let makers: Vec<&Maker> = document.schedules.iter().map(|s| &s.maker).collect();
    assert!(makers.contains(&&Maker::Person(true)));
    assert!(makers.contains(&&Maker::Agent(Link::Ref("a2".to_owned()))));
    assert!(makers.contains(&&Maker::Agent(Link::NotCarried("Gone maker".to_owned()))));

    let assignees: Vec<&Link> = document.cards.iter().map(|card| &card.assignee).collect();
    assert!(assignees.contains(&&Link::None));
    assert!(assignees.contains(&&Link::Ref("a3".to_owned())));
    assert!(assignees.contains(&&Link::NotCarried("Former agent".to_owned())));

    let session_agents: Vec<&Link> = document.task_sessions.iter().map(|s| &s.agent).collect();
    assert!(session_agents.contains(&&Link::Ref("a3".to_owned())));
    assert!(session_agents.contains(&&Link::NotCarried("Removed agent".to_owned())));
}

#[test]
fn fixture_holds_every_record_kind() {
    let document = sample();
    let holds: Vec<HoldSetter> = document
        .agents
        .iter()
        .flat_map(|agent| agent.holds.iter().map(|hold| hold.set_by))
        .collect();
    assert!(holds.contains(&HoldSetter::Person) && holds.contains(&HoldSetter::Office));
    assert!(document.agents.iter().any(|agent| agent.archive.is_some()));
    assert!(
        document
            .agents
            .iter()
            .any(|agent| agent.role == Some(AgentRole::Ceo))
    );
    assert!(
        document
            .schedules
            .iter()
            .any(|s| matches!(s.target, Target::NewTemp(_)))
    );
    assert!(
        document
            .schedules
            .iter()
            .any(|s| s.repeat.kind == RepeatKind::EveryHours)
    );
    assert!(!document.task_sessions.is_empty() && !document.teams.is_empty());
    assert!(!document.templates.is_empty() && !document.cards.is_empty());
}

#[test]
fn carried_snapshot_is_sorted_and_in_the_agreed_format() {
    let snapshot = include_str!("../tests/fixtures/carried-v1.txt");
    let lines: Vec<&str> = snapshot.lines().collect();
    let mut sorted = lines.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(lines, sorted);
    assert!(
        lines
            .iter()
            .all(|line| line.starts_with("column ") || line.starts_with("setting "))
    );
}
