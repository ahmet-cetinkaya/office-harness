// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::civil::{Weekday, date, time};

use super::*;
use crate::DEFAULT_OWN_WORKTREE;

fn zone() -> TimeZone {
    TimeZone::get("America/New_York").expect("zone")
}

fn now() -> Timestamp {
    // 2026-06-01 12:00 UTC
    Timestamp::from_unix_millis(1_780_315_200_000)
}

fn daily() -> Repeat {
    Repeat::Daily {
        time: time(8, 0, 0, 0),
    }
}

fn check(name: &str, text: &str, repeat: &Repeat, on: bool) -> Vec<FieldError> {
    validate_fields(name, text, repeat, on, now(), &zone())
}

fn error(field: &'static str, rule: Rule) -> FieldError {
    FieldError { field, rule }
}

#[test]
fn good_fields_pass() {
    assert_eq!(check("Nightly", "ship it, çok iyi 🎉", &daily(), true), []);
}

#[test]
fn name_rules() {
    let cases = [
        ("", Rule::Blank),
        ("   ", Rule::Blank),
        (&"a".repeat(101), Rule::TooLong { max: 100 }),
        ("a\tb", Rule::ControlCharacter),
        ("a\u{1b}b", Rule::ControlCharacter),
        ("a\u{7f}b", Rule::ControlCharacter),
        ("a\u{85}b", Rule::ControlCharacter),
    ];
    for (name, rule) in cases {
        assert_eq!(
            check(name, "go", &daily(), true),
            [error("name", rule)],
            "{name:?}"
        );
    }
    assert_eq!(check(&"a".repeat(100), "go", &daily(), true), []);
}

#[test]
fn a_name_with_an_invisible_or_direction_changing_character_is_refused() {
    let characters = [
        '\u{00AD}',
        '\u{034F}',
        '\u{061C}',
        '\u{0890}',
        '\u{08E2}',
        '\u{115F}',
        '\u{1160}',
        '\u{200B}',
        '\u{200C}',
        '\u{200D}',
        '\u{200E}',
        '\u{200F}',
        '\u{202A}',
        '\u{202E}',
        '\u{2060}',
        '\u{2066}',
        '\u{2069}',
        '\u{2800}',
        '\u{3164}',
        '\u{FEFF}',
        '\u{FFA0}',
        '\u{110BD}',
        '\u{13430}',
        '\u{1BCA0}',
        '\u{1D173}',
        '\u{E0041}',
    ];
    for character in characters {
        let name = format!("Night{character}ly");
        assert_eq!(
            check(&name, "go", &daily(), true),
            [error("name", Rule::FormatCharacter)],
            "{character:?}"
        );
    }
}

#[test]
fn the_text_of_a_schedule_may_keep_a_joiner_and_a_name_keeps_visible_characters() {
    assert_eq!(
        check(
            "Nightly",
            "family \u{1F468}\u{200D}\u{1F469}",
            &daily(),
            true
        ),
        []
    );
    assert_eq!(check("Gece görevi \u{1F319}", "go", &daily(), true), []);
    // A variation selector makes an emoji, so a name may keep it.
    assert_eq!(check("Moon \u{2764}\u{FE0F}", "go", &daily(), true), []);
}

#[test]
fn text_rules() {
    let cases = [
        ("", Rule::Blank),
        (" \n ", Rule::Blank),
        (&"a".repeat(8193), Rule::TooLong { max: 8192 }),
        ("run \u{1b}[2J", Rule::ControlCharacter),
        ("two\nlines", Rule::ControlCharacter),
        ("c1\u{9b}", Rule::ControlCharacter),
    ];
    for (text, rule) in cases {
        assert_eq!(
            check("n", text, &daily(), true),
            [error("text", rule)],
            "{text:?}"
        );
    }
    assert_eq!(check("n", &"ç".repeat(8192), &daily(), true), []);
}

#[test]
fn every_failing_field_is_named() {
    assert_eq!(
        check("", "", &Repeat::EveryHours { hours: 0 }, true),
        [
            error("name", Rule::Blank),
            error("text", Rule::Blank),
            error("repeat", Rule::HoursOutOfRange)
        ]
    );
}

#[test]
fn weekly_needs_a_day() {
    let none = Repeat::Weekly {
        days: vec![],
        time: time(8, 0, 0, 0),
    };
    assert_eq!(check("n", "t", &none, true), [error("repeat", Rule::NoDay)]);
    let one = Repeat::Weekly {
        days: vec![Weekday::Monday],
        time: time(8, 0, 0, 0),
    };
    assert_eq!(check("n", "t", &one, true), []);
}

#[test]
fn hours_are_one_to_one_hundred_sixty_eight() {
    for hours in [0, 169, u32::MAX] {
        assert_eq!(
            check("n", "t", &Repeat::EveryHours { hours }, true),
            [error("repeat", Rule::HoursOutOfRange)]
        );
    }
    for hours in [1, 24, 168] {
        assert_eq!(check("n", "t", &Repeat::EveryHours { hours }, true), []);
    }
}

#[test]
fn a_once_time_must_be_future_only_while_on() {
    let past = Repeat::Once {
        date: date(2026, 5, 31),
        time: time(8, 0, 0, 0),
    };
    let future = Repeat::Once {
        date: date(2026, 6, 2),
        time: time(8, 0, 0, 0),
    };
    assert_eq!(
        check("n", "t", &past, true),
        [error("repeat", Rule::NotInFuture)]
    );
    assert_eq!(check("n", "t", &past, false), []);
    assert_eq!(check("n", "t", &future, true), []);
}

#[test]
fn a_once_time_equal_to_now_is_not_future() {
    // 2026-06-01 08:00 New York (EDT) is 12:00 UTC.
    let at_now = Repeat::Once {
        date: date(2026, 6, 1),
        time: time(8, 0, 0, 0),
    };
    assert_eq!(
        check("n", "t", &at_now, true),
        [error("repeat", Rule::NotInFuture)]
    );
}

#[test]
fn a_name_is_trimmed_and_kept_in_normalization_form_c() {
    assert_eq!(normalize_name("  Nightly "), "Nightly");
    // "e" with a combining acute accent becomes the one letter "\u{e9}".
    assert_eq!(normalize_name("Cafe\u{301}"), "Caf\u{e9}");
    assert_eq!(normalize_name("   "), "");
}

fn template() -> TempTemplate {
    TempTemplate {
        parent: kernel::AgentId::from_u128(7),
        cli_command: "claude".to_owned(),
        working_folder: "/work".to_owned(),
        own_worktree: DEFAULT_OWN_WORKTREE,
    }
}

#[test]
fn a_good_template_passes_and_an_own_worktree_is_on_by_default() {
    let template = template();
    assert_eq!(validate_template(&template), []);
    assert_eq!(template.own_worktree, DEFAULT_OWN_WORKTREE);
}

#[test]
fn a_blank_command_or_folder_is_named_with_its_field() {
    for blank in ["", "   ", "\t"] {
        let mut broken = template();
        broken.cli_command = blank.to_owned();
        assert_eq!(
            validate_template(&broken),
            [error("temp_cli_command", Rule::Blank)],
            "{blank:?}"
        );
        let mut broken = template();
        broken.working_folder = blank.to_owned();
        assert_eq!(
            validate_template(&broken),
            [error("temp_working_folder", Rule::Blank)],
            "{blank:?}"
        );
    }
}

#[test]
fn every_blank_template_field_is_named_in_field_order() {
    let mut broken = template();
    broken.cli_command.clear();
    broken.working_folder.clear();
    assert_eq!(
        validate_template(&broken),
        [
            error("temp_cli_command", Rule::Blank),
            error("temp_working_folder", Rule::Blank)
        ]
    );
}

#[test]
fn the_new_rules_read_as_the_person_sees_them() {
    assert_eq!(
        Rule::ParentMissing.to_string(),
        "must name an agent that exists"
    );
    assert_eq!(Rule::ParentNotTeamLead.to_string(), "must name a team lead");
    assert_eq!(
        Rule::FolderMissing.to_string(),
        "must be an existing folder"
    );
    assert_eq!(
        Rule::CommandRefused {
            reason: "has a space"
        }
        .to_string(),
        "has a space"
    );
}
