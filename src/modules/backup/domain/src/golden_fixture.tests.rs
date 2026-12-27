// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::test_support::{FIXTURE, MEMORY_FIXTURE, NOW_MS, TEAM_WITHOUT_LEAD_FIXTURE, sample};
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

#[test]
fn a_file_with_a_team_without_a_lead_reads_and_is_byte_stable() {
    let document = codec::read(TEAM_WITHOUT_LEAD_FIXTURE.as_bytes()).expect("the file reads");

    structural_checks::check(&document, NOW_MS).expect("a valid file");
    assert_eq!(document.version, 2);
    assert_eq!(document.teams[1].lead, None);
    assert_eq!(
        codec::write(&document).expect("written"),
        TEAM_WITHOUT_LEAD_FIXTURE
    );
}

#[test]
fn only_a_team_without_a_lead_raises_the_format_version() {
    let mut document = sample();
    document.refresh_version();
    assert_eq!(document.version, 1);

    document.teams[0].lead = None;
    document.refresh_version();
    assert_eq!(document.version, 2);
}

#[test]
fn the_old_version_refuses_a_team_without_a_lead() {
    let text = TEAM_WITHOUT_LEAD_FIXTURE.replace("\"version\": 2,", "\"version\": 1,");

    let refusal = codec::read(text.as_bytes()).expect_err("refused");

    assert_eq!(refusal.field(), "lead");
}

#[test]
fn a_file_with_a_memory_reads_and_is_byte_stable() {
    let document = codec::read(MEMORY_FIXTURE.as_bytes()).expect("the file reads");

    structural_checks::check(&document, NOW_MS).expect("a valid file");
    assert_eq!(document.version, 3);
    assert_eq!(document.memory_entries.len(), 5);
    assert_eq!(codec::write(&document).expect("written"), MEMORY_FIXTURE);
}

#[test]
fn an_older_version_refuses_a_memory_and_its_count() {
    for version in [1, 2] {
        let text = MEMORY_FIXTURE.replace("\"version\": 3,", &format!("\"version\": {version},"));
        let refusal = codec::read(text.as_bytes()).expect_err("refused");
        assert_eq!(refusal.field(), "memory_entries");

        let counted = FIXTURE
            .replace("\"version\": 1,", &format!("\"version\": {version},"))
            .replace("\"counts\": {", "\"counts\": {\n    \"memory_entries\": 0,");
        let refusal = codec::read(counted.as_bytes()).expect_err("refused");
        assert_eq!(
            (refusal.record(), refusal.field()),
            ("counts", "memory_entries")
        );
    }
}

#[test]
fn a_memory_entry_names_a_record_of_the_file_and_a_time_of_the_office() {
    let entry = |change: &dyn Fn(&mut crate::MemoryEntry)| {
        let mut document = codec::read(MEMORY_FIXTURE.as_bytes()).expect("the file reads");
        change(&mut document.memory_entries[1]);
        structural_checks::check(&document, NOW_MS).expect_err("refused")
    };
    let gone = entry(&|entry| entry.scope = crate::MemoryScope::Team("p1".to_owned()));
    assert_eq!(
        (gone.record(), gone.field()),
        ("memory_entries[1]", "scope")
    );
    assert_eq!(
        entry(&|entry| entry.pinned_at = Some(1)).field(),
        "pinned_at"
    );
    assert_eq!(
        entry(&|entry| entry.changed_at = i64::MAX).field(),
        "changed_at"
    );
    let named = entry(&|entry| entry.text = "[secret API_KEY]".to_owned());
    assert_eq!(named.field(), "text");
}
