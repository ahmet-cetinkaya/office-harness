// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn decide(
    switched_off: Option<&str>,
    environment: &[(&str, &str)],
    without_terminal_interface: bool,
) -> ProgramStatusPlan {
    let environment: Vec<(String, String)> = environment
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    ProgramStatusPlan::decide(&ProgramStatusInputs {
        switched_off: switched_off.map(str::to_owned),
        environment: &environment,
        without_terminal_interface,
    })
}

#[test]
fn a_start_with_nothing_in_the_way_adds_the_variable() {
    assert_eq!(
        decide(None, &[("TERM", "xterm")], false),
        ProgramStatusPlan::Reporting { add_variable: true }
    );
}

#[test]
fn the_setting_off_gives_its_reason_before_anything_else() {
    assert_eq!(
        decide(
            Some("hook status is off"),
            &[("PI_PROGRAM_STATUS", "0")],
            true
        ),
        ProgramStatusPlan::Estimated("hook status is off".to_owned())
    );
}

#[test]
fn a_persons_value_of_one_is_kept_and_not_added_again() {
    assert_eq!(
        decide(None, &[("PI_PROGRAM_STATUS", "1")], false),
        ProgramStatusPlan::Reporting {
            add_variable: false
        }
    );
}

#[test]
fn any_other_persons_value_turns_the_channel_off() {
    for value in ["0", "", "true", "yes"] {
        assert_eq!(
            decide(None, &[("PI_PROGRAM_STATUS", value)], false),
            ProgramStatusPlan::Estimated(REASON_TURNED_OFF.to_owned()),
            "{value:?}"
        );
    }
}

#[test]
fn a_command_without_the_interface_gives_its_reason() {
    assert_eq!(
        decide(None, &[], true),
        ProgramStatusPlan::Estimated(REASON_NO_INTERFACE.to_owned())
    );
}
