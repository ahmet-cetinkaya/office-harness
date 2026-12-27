// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::civil::time;
use kernel::AgentId;

use super::*;
use crate::{ChangeKind, TempTemplate};

fn schedule(repeat: Repeat) -> Schedule {
    Schedule {
        id: ScheduleId::from_u128(1),
        name: "Nightly".to_owned(),
        text: "go".to_owned(),
        target: Target::Agent(AgentId::from_u128(2)),
        repeat,
        switched_on: true,
        anchor: Timestamp::from_unix_millis(0),
        next_due: None,
        last_handled_due: None,
        last_missed: None,
        off_reason: None,
        notified_since_success: false,
        last_temp: None,
        reviewed_scope: None,
        maker: Actor::Person,
        last_changer: Changer::Person,
        version: FIRST_VERSION,
    }
}

fn utc(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

const HOUR: i64 = 3_600_000;

#[test]
fn next_due_is_after_now() {
    let schedule = schedule(Repeat::EveryHours { hours: 2 });
    assert_eq!(
        schedule.next_due(utc(HOUR), &TimeZone::UTC),
        Some(utc(2 * HOUR))
    );
    assert_eq!(
        schedule.next_due(utc(2 * HOUR), &TimeZone::UTC),
        Some(utc(4 * HOUR))
    );
}

#[test]
fn a_clock_set_back_does_not_repeat_a_handled_due() {
    let mut schedule = schedule(Repeat::EveryHours { hours: 1 });
    schedule.last_handled_due = Some(utc(10 * HOUR));
    // The clock now reads 5 hours; the due times at 6 to 10 hours stay handled.
    assert_eq!(
        schedule.next_due(utc(5 * HOUR), &TimeZone::UTC),
        Some(utc(11 * HOUR))
    );
}

#[test]
fn a_zone_change_gives_a_new_next_due() {
    let schedule = schedule(Repeat::Daily {
        time: time(9, 0, 0, 0),
    });
    let new_york = TimeZone::get("America/New_York").expect("zone");
    let berlin = TimeZone::get("Europe/Berlin").expect("zone");
    let now = utc(1_780_315_200_000); // 2026-06-01 12:00 UTC
    let in_new_york = schedule.next_due(now, &new_york);
    let in_berlin = schedule.next_due(now, &berlin);
    assert_ne!(in_new_york, in_berlin);
    assert_eq!(in_new_york, Some(utc(1_780_318_800_000))); // 06-01 13:00 UTC
    assert_eq!(in_berlin, Some(utc(1_780_383_600_000))); // 06-02 07:00 UTC
}

#[test]
fn recompute_sets_next_due_only_while_on() {
    let mut schedule = schedule(Repeat::EveryHours { hours: 1 });
    schedule.recompute_next_due(utc(0), &TimeZone::UTC);
    assert_eq!(schedule.next_due, Some(utc(HOUR)));
    schedule.switched_on = false;
    schedule.recompute_next_due(utc(0), &TimeZone::UTC);
    assert_eq!(schedule.next_due, None);
}

#[test]
fn mark_handled_through_never_moves_back() {
    let mut schedule = schedule(Repeat::EveryHours { hours: 1 });
    schedule.mark_handled_through(utc(5 * HOUR));
    schedule.mark_handled_through(utc(3 * HOUR));
    assert_eq!(schedule.last_handled_due, Some(utc(5 * HOUR)));
}

#[test]
fn an_off_reason_round_trips_through_its_text() {
    for reason in ALL_OFF_REASONS {
        assert_eq!(OffReason::parse(reason.as_str()), Some(reason));
    }
    assert_eq!(OffReason::ParentRemoved.as_str(), "parent_removed");
    assert_eq!(OffReason::ChangedByAgent.as_str(), "changed_by_agent");
    assert_eq!(
        OffReason::SwitchedOffByPerson.as_str(),
        "switched_off_by_person"
    );
    assert_eq!(OffReason::parse("nothing"), None);
}

#[test]
fn the_policy_reasons_are_office_off_and_the_broken_field_reasons_are_not() {
    let office_off: Vec<_> = ALL_OFF_REASONS
        .into_iter()
        .filter(|reason| reason.is_office_off())
        .collect();
    assert_eq!(
        office_off,
        [
            OffReason::AgentSwitchOff,
            OffReason::MakerGone,
            OffReason::MakerRole,
            OffReason::OutOfSubtree,
            OffReason::ChangedByAgent,
            OffReason::SwitchedOffByPerson,
            OffReason::TemplateRefused,
            OffReason::AgentArchived,
            OffReason::Imported,
            OffReason::ScopeArchived,
        ]
    );
}

#[test]
fn a_change_kind_round_trips_through_its_text() {
    for kind in [
        ChangeKind::Made,
        ChangeKind::Edited,
        ChangeKind::SwitchedOn,
        ChangeKind::SwitchedOff,
    ] {
        assert_eq!(ChangeKind::parse(kind.as_str()), Some(kind));
    }
    assert_eq!(ChangeKind::parse("deleted"), None);
}

#[test]
fn an_actor_is_the_changer_of_its_own_change() {
    let agent = Actor::Agent {
        id: AgentId::from_u128(9),
        name: "Lead".to_owned(),
    };
    assert_eq!(Actor::Person.as_changer(), Changer::Person);
    assert_eq!(Actor::Person.agent_id(), None);
    assert_eq!(agent.agent_id(), Some(AgentId::from_u128(9)));
    assert_eq!(
        agent.as_changer(),
        Changer::Agent {
            id: AgentId::from_u128(9),
            name: "Lead".to_owned()
        }
    );
}

fn new_temp(parent: u128) -> Target {
    Target::NewTemp(TempTemplate {
        parent: AgentId::from_u128(parent),
        cli_command: "claude".to_owned(),
        working_folder: "/work".to_owned(),
        own_worktree: true,
    })
}

#[test]
fn the_changed_fields_are_named_in_one_order() {
    let old = schedule(Repeat::EveryHours { hours: 1 });
    let mut edited = old.clone();
    assert_eq!(old.changed_fields(&edited), Vec::<&str>::new());
    edited.name = "Other".to_owned();
    edited.text = "stop".to_owned();
    edited.target = Target::Agent(AgentId::from_u128(3));
    edited.repeat = Repeat::EveryHours { hours: 2 };
    edited.switched_on = false;
    assert_eq!(
        old.changed_fields(&edited),
        ["name", "text", "target", "repeat", "switched_on"]
    );
}

#[test]
fn a_new_temp_names_its_template_field_that_changed() {
    let mut old = schedule(Repeat::EveryHours { hours: 1 });
    old.target = new_temp(5);
    let mut edited = old.clone();
    edited.target = Target::NewTemp(TempTemplate {
        parent: AgentId::from_u128(6),
        cli_command: "other".to_owned(),
        working_folder: "/elsewhere".to_owned(),
        own_worktree: false,
    });
    assert_eq!(
        old.changed_fields(&edited),
        [
            "temp_parent",
            "temp_cli_command",
            "temp_working_folder",
            "temp_own_worktree"
        ]
    );
}

#[test]
fn the_directive_changes_with_the_text_or_any_part_of_the_target_only() {
    let old = schedule(Repeat::EveryHours { hours: 1 });
    let mut edited = old.clone();
    edited.name = "Other".to_owned();
    edited.repeat = Repeat::EveryHours { hours: 5 };
    edited.switched_on = false;
    assert!(!old.directive_changed(&edited));
    edited.text = "stop".to_owned();
    assert!(old.directive_changed(&edited));

    let mut edited = old.clone();
    edited.target = Target::Agent(AgentId::from_u128(3));
    assert!(old.directive_changed(&edited));

    let mut temp = old.clone();
    temp.target = new_temp(5);
    assert!(!temp.directive_changed(&temp.clone()));
    let template_edits: [fn(&mut TempTemplate); 3] = [
        |template| template.cli_command = "other".to_owned(),
        |template| template.working_folder = "/elsewhere".to_owned(),
        |template| template.own_worktree = !template.own_worktree,
    ];
    for edit in template_edits {
        let mut moved = temp.clone();
        if let Target::NewTemp(template) = &mut moved.target {
            edit(template);
        }
        assert!(temp.directive_changed(&moved));
    }
    let mut moved = temp.clone();
    moved.target = new_temp(6);
    assert!(temp.directive_changed(&moved));
    assert!(temp.directive_changed(&old));
}
