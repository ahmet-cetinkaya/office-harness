// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::civil::{date, time};
use kernel::Timestamp;
use schedule_domain::{
    Actor, ChangeKind, Changer, FIRST_VERSION, LastTemp, OffReason, Rule, Target, TempTemplate,
};

use super::*;
use crate::test_support::{
    COMMAND_REFUSAL, Fixture, HOUR, NOW, REFUSED_COMMAND, agent_requester, archived_agent,
    archived_team_lead, daily_at_eight, fixture, fixture_with_cap, fixture_with_caps, lead_agent,
    member, other_agent, other_team_lead, target, team_lead,
};

fn input(name: &str, repeat: Repeat, switched_on: bool) -> SaveInput {
    SaveInput {
        id: None,
        name: name.to_owned(),
        text: "ship the report".to_owned(),
        target: target(),
        repeat,
        switched_on,
    }
}

fn every(hours: u32) -> Repeat {
    Repeat::EveryHours { hours }
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

#[test]
fn a_new_schedule_that_is_on_gets_its_next_due_and_handles_nothing_before_now() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(
            &Actor::Person,
            None,
            input("Nightly", daily_at_eight(), true),
        )
        .expect("saved");
    // 2026-06-01 12:00 UTC: today's 08:00 is past, so the next is tomorrow's.
    assert_eq!(saved.next_due, Some(at(NOW + 20 * HOUR)));
    assert_eq!(saved.last_handled_due, Some(at(NOW)));
    assert_eq!(saved.anchor, at(NOW));
    assert_eq!(fixture.service.list().expect("list"), [saved]);
}

#[test]
fn a_schedule_that_is_off_has_no_next_due() {
    let saved = fixture()
        .service
        .save(
            &Actor::Person,
            None,
            input("Nightly", daily_at_eight(), false),
        )
        .expect("saved");
    assert_eq!(saved.next_due, None);
}

#[test]
fn every_broken_field_is_named_and_nothing_is_kept() {
    let fixture = fixture();
    let mut bad = input("", every(0), true);
    bad.text = String::new();
    bad.target = Target::Agent(AgentId::from_u128(1));
    let Err(ScheduleApplicationError::Invalid(errors)) =
        fixture.service.save(&Actor::Person, None, bad)
    else {
        panic!("expected invalid");
    };
    let named: Vec<_> = errors
        .iter()
        .map(|error| (error.field, error.rule))
        .collect();
    assert_eq!(
        named,
        [
            ("name", Rule::Blank),
            ("text", Rule::Blank),
            ("repeat", Rule::HoursOutOfRange),
            ("target", Rule::TargetMissing)
        ]
    );
    assert_eq!(fixture.service.list().expect("list"), []);
}

#[test]
fn a_name_is_unique_without_case_and_reported_as_a_name_rule() {
    let fixture = fixture();
    fixture
        .service
        .save(
            &Actor::Person,
            None,
            input("Nightly", daily_at_eight(), false),
        )
        .expect("first");
    let Err(ScheduleApplicationError::Invalid(errors)) = fixture.service.save(
        &Actor::Person,
        None,
        input("NIGHTLY", daily_at_eight(), false),
    ) else {
        panic!("expected invalid");
    };
    assert_eq!((errors[0].field, errors[0].rule), ("name", Rule::NameTaken));
}

#[test]
fn the_cap_refuses_a_new_schedule_and_keeps_nothing() {
    let fixture = fixture_with_cap(1);
    fixture
        .service
        .save(&Actor::Person, None, input("One", daily_at_eight(), false))
        .expect("first");
    assert_eq!(
        fixture
            .service
            .save(&Actor::Person, None, input("Two", daily_at_eight(), false)),
        Err(ScheduleApplicationError::CapReached { cap: 1 })
    );
    assert_eq!(fixture.service.list().expect("list").len(), 1);
}

#[test]
fn an_edit_at_the_cap_is_allowed() {
    let fixture = fixture_with_cap(1);
    let first = fixture
        .service
        .save(&Actor::Person, None, input("One", daily_at_eight(), false))
        .expect("first");
    let mut edit = input("Renamed", daily_at_eight(), false);
    edit.id = Some(first.id);
    assert_eq!(
        fixture
            .service
            .save(&Actor::Person, None, edit)
            .expect("edit")
            .name,
        "Renamed"
    );
}

#[test]
fn an_unknown_id_is_not_found() {
    let mut edit = input("One", daily_at_eight(), false);
    edit.id = Some(ScheduleId::from_u128(9));
    assert!(matches!(
        fixture().service.save(&Actor::Person, None, edit),
        Err(ScheduleApplicationError::NotFound(_))
    ));
}

#[test]
fn the_anchor_moves_only_for_a_changed_repeat_or_a_switch_on() {
    let fixture = fixture();
    let first = fixture
        .service
        .save(&Actor::Person, None, input("Hourly", every(3), true))
        .expect("first");
    fixture.clock.set(NOW + HOUR);

    let mut rename = input("Hourly renamed", every(3), true);
    rename.id = Some(first.id);
    assert_eq!(
        fixture
            .service
            .save(&Actor::Person, None, rename)
            .expect("rename")
            .anchor,
        at(NOW)
    );

    let mut change = input("Hourly renamed", every(4), true);
    change.id = Some(first.id);
    assert_eq!(
        fixture
            .service
            .save(&Actor::Person, None, change)
            .expect("change")
            .anchor,
        at(NOW + HOUR)
    );

    fixture.clock.set(NOW + 2 * HOUR);
    let mut off = input("Hourly renamed", every(4), false);
    off.id = Some(first.id);
    fixture
        .service
        .save(&Actor::Person, None, off)
        .expect("off");
    fixture.clock.set(NOW + 3 * HOUR);
    let mut on = input("Hourly renamed", every(4), true);
    on.id = Some(first.id);
    assert_eq!(
        fixture
            .service
            .save(&Actor::Person, None, on)
            .expect("on")
            .anchor,
        at(NOW + 3 * HOUR)
    );
}

#[test]
fn a_save_clears_the_off_reason_and_marks_the_time_before_it_handled() {
    let fixture = fixture();
    let first = fixture
        .service
        .save(&Actor::Person, None, input("Hourly", every(1), true))
        .expect("first");
    let mut off = fixture.service.get(first.id).expect("get");
    off.switched_on = false;
    off.off_reason = Some(OffReason::TargetDeleted);
    fixture
        .store
        .save(&off, schedule_domain::ScheduleCap::default())
        .expect("store");

    fixture.clock.set(NOW + 5 * HOUR);
    let mut edit = input("Hourly", every(1), true);
    edit.id = Some(first.id);
    let saved = fixture
        .service
        .save(&Actor::Person, None, edit)
        .expect("edit");
    assert_eq!(saved.off_reason, None);
    assert_eq!(saved.last_handled_due, Some(at(NOW + 5 * HOUR)));
    assert_eq!(saved.next_due, Some(at(NOW + 6 * HOUR)));
}

#[test]
fn a_once_time_in_the_past_is_refused_only_when_on() {
    let fixture = fixture();
    let past = Repeat::Once {
        date: date(2026, 5, 31),
        time: time(8, 0, 0, 0),
    };
    assert!(matches!(
        fixture
            .service
            .save(&Actor::Person, None, input("Once", past.clone(), true)),
        Err(ScheduleApplicationError::Invalid(_))
    ));
    assert!(
        fixture
            .service
            .save(&Actor::Person, None, input("Once", past, false))
            .is_ok()
    );
}

#[test]
fn switch_off_clears_the_next_due() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, input("N", every(1), true))
        .expect("save");
    let off = fixture
        .service
        .switch(&Actor::Person, None, saved.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    assert!(!off.switched_on);
    assert_eq!(off.next_due, None);
}

#[test]
fn switch_on_after_off_makes_no_run_for_the_off_time() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, input("N", every(1), true))
        .expect("save");
    fixture
        .service
        .switch(&Actor::Person, None, saved.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    fixture.clock.set(NOW + 10 * HOUR + 1_000);
    let on = fixture
        .service
        .switch(&Actor::Person, None, saved.id, true)
        .map(|switched| switched.schedule)
        .expect("on");
    assert_eq!(on.anchor, at(NOW + 10 * HOUR + 1_000));
    assert_eq!(on.last_handled_due, Some(at(NOW + 10 * HOUR + 1_000)));
    assert_eq!(on.next_due, Some(at(NOW + 11 * HOUR + 1_000)));
}

#[test]
fn switch_on_is_refused_for_a_once_time_that_has_passed() {
    let fixture = fixture();
    let once = Repeat::Once {
        date: date(2026, 6, 1),
        time: time(13, 0, 0, 0),
    };
    let saved = fixture
        .service
        .save(&Actor::Person, None, input("Once", once, true))
        .expect("save");
    fixture
        .service
        .switch(&Actor::Person, None, saved.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    fixture.clock.set(NOW + 2 * HOUR);
    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, saved.id, true)
            .map(|switched| switched.schedule),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::OnceTimePassed
        ))
    );
    assert!(!fixture.service.get(saved.id).expect("get").switched_on);
}

#[test]
fn switch_on_is_refused_for_an_off_reason_until_an_edit() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, input("N", every(1), true))
        .expect("save");
    let mut off = fixture.service.get(saved.id).expect("get");
    off.switched_on = false;
    off.off_reason = Some(OffReason::TargetDeleted);
    fixture
        .store
        .save(&off, schedule_domain::ScheduleCap::default())
        .expect("store");
    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, saved.id, true)
            .map(|switched| switched.schedule),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::TargetDeleted
        ))
    );
    let mut edit = input("N", every(1), true);
    edit.id = Some(saved.id);
    assert!(
        fixture
            .service
            .save(&Actor::Person, None, edit)
            .expect("edit")
            .switched_on
    );
}

#[test]
fn an_agent_is_refused_the_switch_on_of_a_schedule_of_the_person_that_is_already_on() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(1), made.id, true)
            .map(|_| ()),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::MakerIsPerson
        ))
    );
}

#[test]
fn a_switch_to_the_same_state_changes_nothing() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, input("N", every(1), true))
        .expect("save");
    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, saved.id, true)
            .map(|switched| switched.schedule)
            .expect("on"),
        saved
    );
}

#[test]
fn delete_removes_the_schedule_and_says_so_when_it_is_gone() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, input("N", every(1), true))
        .expect("save");
    fixture
        .service
        .delete(&Actor::Person, None, saved.id)
        .expect("delete");
    assert!(matches!(
        fixture.service.delete(&Actor::Person, None, saved.id),
        Err(ScheduleApplicationError::NotFound(_))
    ));
}

#[test]
fn a_name_with_spaces_at_its_ends_is_the_same_name_and_is_saved_trimmed() {
    let fixture = fixture();
    let first = fixture
        .service
        .save(
            &Actor::Person,
            None,
            input("Nightly", daily_at_eight(), false),
        )
        .expect("first");
    let Err(ScheduleApplicationError::Invalid(errors)) = fixture.service.save(
        &Actor::Person,
        None,
        input("Nightly ", daily_at_eight(), false),
    ) else {
        panic!("expected invalid");
    };
    assert_eq!((errors[0].field, errors[0].rule), ("name", Rule::NameTaken));
    let padded = fixture
        .service
        .save(
            &Actor::Person,
            None,
            input("  Weekly  ", daily_at_eight(), false),
        )
        .expect("padded");
    assert_eq!(first.name, "Nightly");
    assert_eq!(padded.name, "Weekly");
}

fn template() -> TempTemplate {
    TempTemplate {
        parent: team_lead(),
        cli_command: "claude".to_owned(),
        working_folder: std::env::temp_dir().to_string_lossy().into_owned(),
        own_worktree: true,
    }
}

fn temp_input(name: &str, template: TempTemplate) -> SaveInput {
    input(name, daily_at_eight(), true).with_target(Target::NewTemp(template))
}

impl SaveInput {
    fn with_target(mut self, target: Target) -> Self {
        self.target = target;
        self
    }
}

fn named(result: Result<Schedule, ScheduleApplicationError>) -> Vec<(&'static str, Rule)> {
    let Err(ScheduleApplicationError::Invalid(errors)) = result else {
        panic!("expected invalid");
    };
    errors
        .iter()
        .map(|error| (error.field, error.rule))
        .collect()
}

#[test]
fn a_good_new_temp_schedule_is_kept_with_no_last_temp() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, temp_input("Report", template()))
        .expect("saved");
    assert_eq!(saved.target, Target::NewTemp(template()));
    assert_eq!(saved.last_temp, None);
    assert_eq!(saved.next_due, Some(at(NOW + 20 * HOUR)));
    assert_eq!(fixture.service.list().expect("list"), [saved]);
}

/// A case name, the change to a good template, and the field error it gives.
type TemplateCase<'a> = (&'a str, Box<dyn Fn(&mut TempTemplate)>, (&'a str, Rule));

#[test]
fn each_template_field_names_its_rule() {
    let missing_folder = std::env::temp_dir().join("office-harness-no-such-folder-0034");
    let cases: [TemplateCase; 8] = [
        (
            "parent that does not exist",
            Box::new(|t| t.parent = kernel::AgentId::from_u128(1)),
            ("temp_parent", Rule::ParentMissing),
        ),
        (
            "parent that is not a team lead",
            Box::new(|t| t.parent = member()),
            ("temp_parent", Rule::ParentNotTeamLead),
        ),
        (
            "blank command",
            Box::new(|t| t.cli_command = "  ".to_owned()),
            ("temp_cli_command", Rule::Blank),
        ),
        (
            "command that the create rules refuse",
            Box::new(|t| t.cli_command = REFUSED_COMMAND.to_owned()),
            (
                "temp_cli_command",
                Rule::CommandRefused {
                    reason: COMMAND_REFUSAL,
                },
            ),
        ),
        (
            "blank folder",
            Box::new(|t| t.working_folder = String::new()),
            ("temp_working_folder", Rule::Blank),
        ),
        (
            "folder that does not exist",
            Box::new(move |t| t.working_folder = missing_folder.to_string_lossy().into_owned()),
            ("temp_working_folder", Rule::FolderMissing),
        ),
        (
            "folder that is a file",
            Box::new(|t| {
                t.working_folder = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml").to_owned();
            }),
            ("temp_working_folder", Rule::FolderMissing),
        ),
        (
            "relative folder that is missing",
            Box::new(|t| t.working_folder = "no/such/folder".to_owned()),
            ("temp_working_folder", Rule::FolderMissing),
        ),
    ];
    for (what, change, expected) in cases {
        let fixture = fixture();
        let mut broken = template();
        change(&mut broken);
        assert_eq!(
            named(
                fixture
                    .service
                    .save(&Actor::Person, None, temp_input("Report", broken))
            ),
            [expected],
            "{what}"
        );
        assert_eq!(fixture.service.list().expect("list"), [], "{what}");
    }
}

#[test]
fn every_broken_template_field_and_the_name_are_named_together() {
    let mut broken = template();
    broken.parent = member();
    broken.cli_command = REFUSED_COMMAND.to_owned();
    broken.working_folder = "no/such/folder".to_owned();
    let result = fixture()
        .service
        .save(&Actor::Person, None, temp_input("", broken));
    assert_eq!(
        named(result),
        [
            ("name", Rule::Blank),
            ("temp_parent", Rule::ParentNotTeamLead),
            (
                "temp_cli_command",
                Rule::CommandRefused {
                    reason: COMMAND_REFUSAL
                }
            ),
            ("temp_working_folder", Rule::FolderMissing),
        ]
    );
}

#[test]
fn a_failed_edit_leaves_the_new_temp_schedule_as_it_was() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, temp_input("Report", template()))
        .expect("saved");
    let mut bad = template();
    bad.parent = member();
    let mut edit = temp_input("Report", bad);
    edit.id = Some(saved.id);
    assert!(fixture.service.save(&Actor::Person, None, edit).is_err());
    assert_eq!(fixture.service.get(saved.id), Ok(saved));
}

#[test]
fn an_edit_keeps_the_last_temp_of_a_new_temp_schedule_and_drops_it_for_an_agent() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, temp_input("Report", template()))
        .expect("saved");
    let mut with_temp = saved.clone();
    with_temp.last_temp = Some(LastTemp {
        id: member(),
        name: "Report 1".to_owned(),
    });
    fixture
        .store
        .save(&with_temp, schedule_domain::ScheduleCap::default())
        .expect("store");

    let mut edit = temp_input("Report", template());
    edit.id = Some(saved.id);
    let kept = fixture
        .service
        .save(&Actor::Person, None, edit)
        .expect("edit");
    assert_eq!(kept.last_temp, with_temp.last_temp);

    let mut to_agent = input("Report", daily_at_eight(), true);
    to_agent.id = Some(saved.id);
    let changed = fixture
        .service
        .save(&Actor::Person, None, to_agent)
        .expect("edit");
    assert_eq!(changed.target, target());
    assert_eq!(changed.last_temp, None);
}

#[test]
fn a_schedule_switched_off_for_its_parent_is_refused_a_switch_on() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, temp_input("Report", template()))
        .expect("saved");
    let mut off = saved.clone();
    off.switched_on = false;
    off.next_due = None;
    off.off_reason = Some(OffReason::ParentRemoved);
    fixture
        .store
        .save(&off, schedule_domain::ScheduleCap::default())
        .expect("store");
    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, saved.id, true)
            .map(|switched| switched.schedule),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::ParentRemoved
        ))
    );
    let mut fixed = temp_input("Report", template());
    fixed.id = Some(saved.id);
    let resaved = fixture
        .service
        .save(&Actor::Person, None, fixed)
        .expect("save with a parent");
    assert_eq!(resaved.off_reason, None);
}

fn lead() -> Requester {
    agent_requester(lead_agent())
}

fn made_by_person(fixture: &Fixture, name: &str, on: bool) -> Schedule {
    fixture
        .service
        .save(&Actor::Person, None, input(name, every(1), on))
        .expect("made by the person")
}

fn made_by_lead(fixture: &Fixture, name: &str, on: bool) -> Schedule {
    fixture
        .service
        .save(&lead(), None, input(name, every(1), on))
        .expect("made by the lead")
}

/// Stores the schedule with an off reason, as the office does on its own.
fn switched_off_by_the_office(fixture: &Fixture, schedule: &Schedule, reason: OffReason) {
    let off = Schedule {
        switched_on: false,
        off_reason: Some(reason),
        ..schedule.clone()
    };
    fixture
        .store
        .save(&off, schedule_domain::ScheduleCap::default())
        .expect("stored");
}

fn edit_text(schedule: &Schedule, text: &str) -> SaveInput {
    SaveInput {
        id: Some(schedule.id),
        text: text.to_owned(),
        ..input(
            &schedule.name,
            schedule.repeat.clone(),
            schedule.switched_on,
        )
    }
}

#[test]
fn a_make_by_the_person_has_the_person_as_maker_and_changer_at_the_first_version() {
    let made = made_by_person(&fixture(), "One", true);
    assert_eq!(made.maker, Actor::Person);
    assert_eq!(made.last_changer, Changer::Person);
    assert_eq!(made.version, FIRST_VERSION);
}

#[test]
fn a_make_by_an_agent_keeps_its_id_and_name_as_maker_and_changer() {
    let made = made_by_lead(&fixture(), "One", true);
    assert_eq!(made.maker, lead());
    assert_eq!(made.last_changer.clone(), lead().as_changer());
    assert_eq!(made.version, FIRST_VERSION);
}

#[test]
fn each_kept_change_raises_the_version_and_a_run_does_not() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    let edited = fixture
        .service
        .save(&Actor::Person, None, edit_text(&made, "new text"))
        .expect("edit");
    assert_eq!(edited.version, 2);
    let off = fixture
        .service
        .switch(&Actor::Person, None, made.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    assert_eq!(off.version, 3);
    let mut after_run = off.clone();
    after_run.last_missed = Some(at(NOW));
    fixture
        .store
        .save(&after_run, schedule_domain::ScheduleCap::default())
        .expect("run write");
    assert_eq!(fixture.service.get(made.id).expect("get").version, 3);
    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, made.id, false)
            .map(|switched| switched.schedule),
        Ok(fixture.service.get(made.id).expect("get")),
        "a switch to the same state is no change"
    );
}

#[test]
fn a_stale_version_is_a_conflict_for_a_save_a_switch_and_a_delete() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    fixture
        .service
        .save(&Actor::Person, Some(1), edit_text(&made, "new text"))
        .expect("edit at the version it read");
    let changed = Err(ScheduleApplicationError::Conflict(ConflictReason::Changed));
    assert_eq!(
        fixture
            .service
            .save(&Actor::Person, Some(1), edit_text(&made, "late"))
            .map(|_| ()),
        changed
    );
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(1), made.id, false)
            .map(|_| ()),
        changed
    );
    assert_eq!(
        fixture.service.delete(&Actor::Person, Some(1), made.id),
        changed
    );
    assert_eq!(fixture.service.get(made.id).expect("kept").version, 2);
}

#[test]
fn the_person_may_leave_the_version_out() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    let edited = fixture
        .service
        .save(&Actor::Person, None, edit_text(&made, "again"))
        .expect("edit");
    assert_eq!(edited.version, 2);
}

#[test]
fn a_deleted_schedule_is_a_conflict_for_a_requester_with_a_version() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    fixture
        .service
        .delete(&Actor::Person, Some(1), made.id)
        .expect("delete");
    let deleted = Err(ScheduleApplicationError::Conflict(ConflictReason::Deleted));
    assert_eq!(
        fixture
            .service
            .save(&lead(), Some(1), edit_text(&made, "late"))
            .map(|_| ()),
        deleted
    );
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(1), made.id, false)
            .map(|_| ()),
        deleted
    );
    assert_eq!(fixture.service.delete(&lead(), Some(1), made.id), deleted);
}

#[test]
fn every_kept_change_joins_the_list_with_its_changer_kind_and_fields() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    fixture
        .service
        .save(
            &lead(),
            Some(1),
            SaveInput {
                name: "Renamed".to_owned(),
                ..edit_text(&made, &made.text)
            },
        )
        .expect("edit");
    fixture
        .service
        .switch(&Actor::Person, Some(2), made.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    let changes = fixture.service.changes(made.id).expect("changes");
    let seen: Vec<_> = changes
        .iter()
        .map(|change| (change.changer.clone(), change.kind, change.fields.clone()))
        .collect();
    assert_eq!(
        seen,
        [
            (
                Changer::Person,
                ChangeKind::SwitchedOff,
                vec!["switched_on".to_owned()]
            ),
            (
                lead().as_changer(),
                ChangeKind::Edited,
                vec!["name".to_owned()]
            ),
            (Changer::Person, ChangeKind::Made, vec![]),
        ]
    );
    assert!(changes.iter().all(|change| change.at == at(NOW)));
}

#[test]
fn an_agent_outside_the_reach_changes_nothing() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    let stranger = agent_requester(other_agent());
    let refused = Err(ScheduleApplicationError::OutOfReach);
    assert_eq!(
        fixture
            .service
            .save(&stranger, None, input("Two", every(1), true))
            .map(|_| ()),
        refused
    );
    assert_eq!(
        fixture
            .service
            .save(&stranger, Some(1), edit_text(&made, "x"))
            .map(|_| ()),
        refused
    );
    assert_eq!(
        fixture
            .service
            .switch(&stranger, Some(1), made.id, false)
            .map(|_| ()),
        refused
    );
    assert_eq!(fixture.service.delete(&stranger, Some(1), made.id), refused);
    assert_eq!(fixture.service.list().expect("list").len(), 1);
}

#[test]
fn an_agent_make_is_validated_like_the_persons() {
    let fixture = fixture();
    let mut bad = input("", every(0), true);
    bad.text = String::new();
    let Err(ScheduleApplicationError::Invalid(errors)) = fixture.service.save(&lead(), None, bad)
    else {
        panic!("expected invalid");
    };
    assert_eq!(errors.len(), 3);
    assert_eq!(fixture.service.list().expect("list"), []);
}

#[test]
fn the_cap_per_agent_refuses_a_make_and_leaves_the_person_free() {
    let fixture = fixture_with_caps(50, 2);
    made_by_lead(&fixture, "One", false);
    made_by_lead(&fixture, "Two", false);
    assert_eq!(
        fixture
            .service
            .save(&lead(), None, input("Three", every(1), false))
            .map(|_| ()),
        Err(ScheduleApplicationError::PerAgentCapReached { cap: 2 })
    );
    made_by_person(&fixture, "Person", false);
    assert_eq!(fixture.service.list().expect("list").len(), 3);
}

#[test]
fn an_agent_never_switches_on_a_schedule_of_the_person() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", false);
    let refused = Err(ScheduleApplicationError::SwitchRefused(
        SwitchRefusal::MakerIsPerson,
    ));
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(1), made.id, true)
            .map(|_| ()),
        refused
    );
    let on_by_save = SaveInput {
        switched_on: true,
        ..edit_text(&made, "same")
    };
    assert_eq!(
        fixture
            .service
            .save(&lead(), Some(1), on_by_save)
            .map(|_| ()),
        refused
    );
    assert!(!fixture.service.get(made.id).expect("get").switched_on);
}

#[test]
fn an_agent_switches_off_a_schedule_of_the_person() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    let off = fixture
        .service
        .switch(&lead(), Some(1), made.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    assert!(!off.switched_on);
    assert_eq!(off.last_changer, lead().as_changer());
    assert_eq!(off.off_reason, None);
}

#[test]
fn an_agent_switches_on_its_own_schedule_that_it_switched_off() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);
    fixture
        .service
        .switch(&lead(), Some(1), made.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    let on = fixture
        .service
        .switch(&lead(), Some(2), made.id, true)
        .map(|switched| switched.schedule)
        .expect("on");
    assert!(on.switched_on);
    assert_eq!(on.version, 3);
}

#[test]
fn an_agent_never_clears_an_office_off_reason_and_the_person_does() {
    for reason in [
        OffReason::AgentSwitchOff,
        OffReason::MakerGone,
        OffReason::MakerRole,
        OffReason::OutOfSubtree,
        OffReason::Imported,
    ] {
        let fixture = fixture();
        let made = made_by_lead(&fixture, "One", true);
        switched_off_by_the_office(&fixture, &made, reason);
        let refused = Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::OfficeOff,
        ));
        assert_eq!(
            fixture
                .service
                .switch(&lead(), Some(1), made.id, true)
                .map(|_| ()),
            refused
        );
        let on_by_save = SaveInput {
            switched_on: true,
            ..edit_text(&made, "same")
        };
        assert_eq!(
            fixture
                .service
                .save(&lead(), Some(1), on_by_save)
                .map(|_| ()),
            refused
        );
        let still_off = SaveInput {
            switched_on: false,
            ..edit_text(&made, "renamed text")
        };
        let kept = fixture
            .service
            .save(&lead(), Some(1), still_off)
            .expect("an edit that stays off");
        assert_eq!(kept.off_reason, Some(reason));

        let on = fixture
            .service
            .switch(&Actor::Person, Some(2), made.id, true)
            .map(|switched| switched.schedule)
            .expect("the person switches on");
        assert!(on.switched_on);
        assert_eq!(on.off_reason, None);
    }
}

#[test]
fn an_agent_edit_of_the_text_of_a_schedule_of_the_person_that_is_on_switches_it_off() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    let edited = fixture
        .service
        .save(&lead(), Some(1), edit_text(&made, "another directive"))
        .expect("edit");
    assert!(!edited.switched_on);
    assert_eq!(edited.next_due, None);
    assert_eq!(edited.off_reason, Some(OffReason::ChangedByAgent));
    assert_eq!(edited.last_changer, lead().as_changer());
    assert_eq!(edited.maker, Actor::Person);
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(2), made.id, true)
            .map(|_| ()),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::MakerIsPerson
        ))
    );
    let on = fixture
        .service
        .switch(&Actor::Person, Some(2), made.id, true)
        .map(|switched| switched.schedule)
        .expect("the person confirms");
    assert!(on.switched_on);
    assert_eq!(on.off_reason, None);
}

#[test]
fn an_agent_edit_of_the_name_or_the_repeat_of_a_schedule_of_the_person_keeps_the_switch() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    let renamed = SaveInput {
        name: "Renamed".to_owned(),
        repeat: every(4),
        ..edit_text(&made, &made.text)
    };
    let edited = fixture
        .service
        .save(&lead(), Some(1), renamed)
        .expect("edit");
    assert!(edited.switched_on);
    assert_eq!(edited.off_reason, None);
    assert_eq!(edited.last_changer, lead().as_changer());
}

#[test]
fn an_agent_edit_of_the_text_of_its_own_schedule_keeps_the_switch() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);
    let edited = fixture
        .service
        .save(&lead(), Some(1), edit_text(&made, "another directive"))
        .expect("edit");
    assert!(edited.switched_on);
    assert_eq!(edited.off_reason, None);
}

type TemplateEdit = fn(&mut TempTemplate);

#[test]
fn an_agent_edit_of_any_part_of_the_new_temp_target_of_a_schedule_of_the_person_switches_it_off() {
    let edits: [(&str, TemplateEdit); 4] = [
        ("command", |template| {
            template.cli_command = "other".to_owned();
        }),
        ("folder", |template| {
            template.working_folder = std::env::current_dir()
                .expect("a current directory")
                .to_string_lossy()
                .into_owned();
        }),
        ("worktree", |template| {
            template.own_worktree = !template.own_worktree;
        }),
        ("parent", |template| template.parent = other_team_lead()),
    ];
    for (part, edit) in edits {
        let fixture = fixture();
        let made = fixture
            .service
            .save(&Actor::Person, None, temp_input("Report", template()))
            .expect("made");
        let mut changed = template();
        edit(&mut changed);
        let resaved = fixture
            .service
            .save(
                &lead(),
                Some(1),
                SaveInput {
                    id: Some(made.id),
                    ..temp_input("Report", changed)
                },
            )
            .unwrap_or_else(|error| panic!("a {part} change: {error:?}"));
        assert!(!resaved.switched_on, "a {part} change");
        assert_eq!(
            resaved.off_reason,
            Some(OffReason::ChangedByAgent),
            "a {part} change"
        );
    }
}

#[test]
fn an_agent_edit_of_the_text_of_a_schedule_of_the_person_that_is_off_sets_the_reason() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", false);
    let edited = fixture
        .service
        .save(&lead(), Some(1), edit_text(&made, "another directive"))
        .expect("edit");
    assert_eq!(edited.off_reason, Some(OffReason::ChangedByAgent));
    assert_eq!(edited.last_changer, lead().as_changer());
}

#[test]
fn an_agent_edit_of_the_text_keeps_an_office_off_reason_of_the_schedule_of_the_person() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    switched_off_by_the_office(&fixture, &made, OffReason::AgentSwitchOff);
    let edited = fixture
        .service
        .save(
            &lead(),
            Some(1),
            SaveInput {
                switched_on: false,
                ..edit_text(&made, "another directive")
            },
        )
        .expect("edit");
    assert_eq!(edited.off_reason, Some(OffReason::AgentSwitchOff));
}

#[test]
fn the_person_switching_off_a_schedule_of_an_agent_gives_an_office_off_reason() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);
    let off = fixture
        .service
        .switch(&Actor::Person, Some(1), made.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    assert_eq!(off.off_reason, Some(OffReason::SwitchedOffByPerson));
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(2), made.id, true)
            .map(|_| ()),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::OfficeOff
        ))
    );
    let on = fixture
        .service
        .switch(&Actor::Person, Some(2), made.id, true)
        .map(|switched| switched.schedule)
        .expect("the person switches on");
    assert!(on.switched_on);
    assert_eq!(on.off_reason, None);
}

#[test]
fn the_person_switching_off_a_schedule_of_the_person_gives_no_reason() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);
    let off = fixture
        .service
        .switch(&Actor::Person, Some(1), made.id, false)
        .map(|switched| switched.schedule)
        .expect("off");
    assert_eq!(off.off_reason, None);
}

#[test]
fn a_switch_to_the_state_the_schedule_has_keeps_nothing() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);
    let same = fixture
        .service
        .switch(&lead(), Some(1), made.id, true)
        .expect("same");
    assert!(!same.kept);
    assert_eq!(same.schedule.version, 1);
    let changed = fixture
        .service
        .switch(&lead(), Some(1), made.id, false)
        .expect("off");
    assert!(changed.kept);
    assert_eq!(changed.schedule.version, 2);
}

#[test]
fn an_agent_delete_of_a_schedule_in_reach_removes_it_with_its_changes() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);
    fixture
        .service
        .delete(&lead(), Some(1), made.id)
        .expect("delete");
    assert_eq!(fixture.service.list().expect("list"), []);
    assert_eq!(fixture.store.changes(made.id), Ok(vec![]));
}

fn person_rename_while_off(schedule: &Schedule, name: &str) -> SaveInput {
    SaveInput {
        id: Some(schedule.id),
        ..input(name, schedule.repeat.clone(), false)
    }
}

fn office_off_refusal() -> Result<(), ScheduleApplicationError> {
    Err(ScheduleApplicationError::SwitchRefused(
        SwitchRefusal::OfficeOff,
    ))
}

#[test]
fn a_person_edit_that_leaves_an_office_off_schedule_off_keeps_the_reason() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);
    switched_off_by_the_office(&fixture, &made, OffReason::AgentSwitchOff);

    let renamed = fixture
        .service
        .save(
            &Actor::Person,
            Some(1),
            person_rename_while_off(&made, "Renamed"),
        )
        .expect("the person renames it");

    assert_eq!(renamed.off_reason, Some(OffReason::AgentSwitchOff));
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(renamed.version), made.id, true)
            .map(|_| ()),
        office_off_refusal()
    );
}

#[test]
fn a_person_edit_that_switches_a_running_agent_schedule_off_gives_the_person_off_reason() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);

    let off = fixture
        .service
        .save(
            &Actor::Person,
            Some(1),
            person_rename_while_off(&made, "One"),
        )
        .expect("the person switches it off by the form");

    assert_eq!(off.off_reason, Some(OffReason::SwitchedOffByPerson));
    assert_eq!(
        fixture
            .service
            .switch(&lead(), Some(off.version), made.id, true)
            .map(|_| ()),
        office_off_refusal()
    );
}

#[test]
fn a_person_edit_that_leaves_a_schedule_of_the_person_off_gives_no_reason() {
    let fixture = fixture();
    let made = made_by_person(&fixture, "One", true);

    let off = fixture
        .service
        .save(
            &Actor::Person,
            Some(1),
            person_rename_while_off(&made, "One"),
        )
        .expect("off by the form");

    assert_eq!(off.off_reason, None);
}

#[test]
fn an_agent_delete_of_an_office_off_schedule_is_refused_and_names_the_reason() {
    for reason in [
        OffReason::AgentSwitchOff,
        OffReason::MakerGone,
        OffReason::MakerRole,
        OffReason::OutOfSubtree,
        OffReason::ChangedByAgent,
        OffReason::SwitchedOffByPerson,
        OffReason::Imported,
    ] {
        let fixture = fixture();
        let made = made_by_lead(&fixture, "One", true);
        switched_off_by_the_office(&fixture, &made, reason);

        let refused = fixture.service.delete(&lead(), Some(1), made.id);

        assert_eq!(
            refused,
            Err(ScheduleApplicationError::DeleteRefused { reason })
        );
        let message = refused.expect_err("refused").to_string();
        assert!(message.contains(reason.as_str()), "{message}");
        assert!(message.contains("ask the person"), "{message}");
        assert_eq!(fixture.service.list().expect("list").len(), 1);
        fixture
            .service
            .delete(&Actor::Person, Some(1), made.id)
            .expect("the person deletes it");
    }
}

#[test]
fn an_agent_deletes_a_schedule_that_is_off_for_a_broken_field() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);
    switched_off_by_the_office(&fixture, &made, OffReason::TimeMissed);

    fixture
        .service
        .delete(&lead(), Some(1), made.id)
        .expect("delete");
}

#[test]
fn an_agent_edit_that_changes_no_field_keeps_nothing() {
    let fixture = fixture();
    let made = made_by_lead(&fixture, "One", true);

    let same = fixture
        .service
        .save(&lead(), Some(1), edit_text(&made, &made.text))
        .expect("no change");

    assert_eq!(same, made);
    assert_eq!(fixture.service.changes(made.id).expect("changes").len(), 1);
}

#[test]
fn a_save_that_names_an_archived_target_is_refused_with_the_archived_rule() {
    let fixture = fixture();
    let mut archived = input("Report", every(1), true);
    archived.target = Target::Agent(archived_agent());

    assert_eq!(
        named(fixture.service.save(&Actor::Person, None, archived)),
        [("target", Rule::TargetArchived)]
    );
    assert_eq!(fixture.service.list().expect("list"), []);
}

#[test]
fn a_save_that_names_an_archived_parent_is_refused_with_the_archived_rule() {
    let fixture = fixture();
    let template = TempTemplate {
        parent: archived_team_lead(),
        ..template()
    };

    assert_eq!(
        named(
            fixture
                .service
                .save(&Actor::Person, None, temp_input("Report", template))
        ),
        [("temp_parent", Rule::ParentArchived)]
    );
}

#[test]
fn a_switch_on_is_refused_while_the_target_is_archived() {
    let fixture = fixture();
    let saved = made_by_person(&fixture, "Report", true);
    let archived_target = Schedule {
        target: Target::Agent(archived_agent()),
        switched_on: false,
        off_reason: Some(OffReason::AgentArchived),
        ..saved
    };
    fixture
        .store
        .save(&archived_target, schedule_domain::ScheduleCap::default())
        .expect("stored");

    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, archived_target.id, true)
            .map(|switched| switched.schedule),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::AgentArchived
        ))
    );
}

#[test]
fn a_switch_on_is_refused_while_the_parent_of_a_new_temp_is_archived() {
    let fixture = fixture();
    let saved = fixture
        .service
        .save(&Actor::Person, None, temp_input("Report", template()))
        .expect("saved");
    let archived_parent = Schedule {
        target: Target::NewTemp(TempTemplate {
            parent: archived_team_lead(),
            ..template()
        }),
        switched_on: false,
        off_reason: Some(OffReason::AgentArchived),
        ..saved
    };
    fixture
        .store
        .save(&archived_parent, schedule_domain::ScheduleCap::default())
        .expect("stored");

    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, archived_parent.id, true)
            .map(|switched| switched.schedule),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::AgentArchived
        ))
    );
}

#[test]
fn the_person_switches_on_an_imported_schedule_without_an_edit_and_the_reason_clears() {
    let fixture = fixture();
    let saved = made_by_person(&fixture, "One", true);
    switched_off_by_the_office(&fixture, &saved, OffReason::Imported);

    let on = fixture
        .service
        .switch(&Actor::Person, None, saved.id, true)
        .map(|switched| switched.schedule)
        .expect("switched on");

    assert!(on.switched_on);
    assert_eq!(on.off_reason, None);
}

/// An imported schedule keeps its reason when its target is deleted, so the
/// person's switch on checks the target and names the loss (0061).
#[test]
fn the_person_switch_on_of_an_imported_schedule_whose_target_is_gone_is_refused() {
    let fixture = fixture();
    let saved = made_by_person(&fixture, "One", true);
    let lost = Schedule {
        target: Target::Agent(AgentId::generate()),
        ..saved
    };
    switched_off_by_the_office(&fixture, &lost, OffReason::Imported);

    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, lost.id, true)
            .map(|_| ()),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::TargetDeleted
        ))
    );
}

#[test]
fn an_imported_once_schedule_whose_time_passed_is_refused_the_switch_on() {
    let fixture = fixture();
    let once = Repeat::Once {
        date: date(2026, 6, 1),
        time: time(13, 0, 0, 0),
    };
    let saved = fixture
        .service
        .save(&Actor::Person, None, input("Once", once, true))
        .expect("save");
    switched_off_by_the_office(&fixture, &saved, OffReason::Imported);
    fixture.clock.set(NOW + 2 * HOUR);

    assert_eq!(
        fixture
            .service
            .switch(&Actor::Person, None, saved.id, true)
            .map(|_| ()),
        Err(ScheduleApplicationError::SwitchRefused(
            SwitchRefusal::OnceTimePassed
        ))
    );
    let kept = fixture.service.get(saved.id).expect("get");
    assert!(!kept.switched_on);
    assert_eq!(kept.off_reason, Some(OffReason::Imported));
}

#[test]
fn the_person_needs_an_edit_for_a_target_deleted_or_parent_removed_schedule() {
    for (reason, refusal) in [
        (OffReason::TargetDeleted, SwitchRefusal::TargetDeleted),
        (OffReason::ParentRemoved, SwitchRefusal::ParentRemoved),
    ] {
        let fixture = fixture();
        let saved = made_by_person(&fixture, "One", true);
        switched_off_by_the_office(&fixture, &saved, reason);

        assert_eq!(
            fixture
                .service
                .switch(&Actor::Person, None, saved.id, true)
                .map(|_| ()),
            Err(ScheduleApplicationError::SwitchRefused(refusal))
        );
    }
}
