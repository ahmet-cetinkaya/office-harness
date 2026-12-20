// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const SHIM: u32 = 10;
const STAGE: u32 = 11;
const FIRST: u32 = 12;
const WRAPPER_SHELL: u32 = 13;
const AGENT: u32 = 14;

fn shim_steps(pid: u32) -> bool {
    matches!(pid, SHIM | STAGE | FIRST)
}

#[test]
fn a_session_without_the_shim_is_its_own_program() {
    assert_eq!(program_process(AGENT, &[], shim_steps), Some(AGENT));
}

#[test]
fn the_program_is_the_first_descendant_after_the_steps_of_the_shim() {
    let descendants = [STAGE, FIRST, WRAPPER_SHELL, AGENT];

    assert_eq!(
        program_process(SHIM, &descendants, shim_steps),
        Some(WRAPPER_SHELL)
    );
}

#[test]
fn no_program_yet_while_only_the_steps_run() {
    assert_eq!(program_process(SHIM, &[STAGE, FIRST], shim_steps), None);
}

#[test]
fn a_step_is_this_program_with_a_step_name_and_nothing_else_is() {
    let own = OsString::from("/opt/office/office-harnessd");
    let command = |parts: &[&str]| parts.iter().map(OsString::from).collect::<Vec<_>>();

    assert!(is_shim_command(
        &command(&["/opt/office/office-harnessd", "confine-init"]),
        &own
    ));
    assert!(!is_shim_command(
        &command(&["/opt/office/office-harnessd", "agent-call"]),
        &own
    ));
    assert!(!is_shim_command(
        &command(&["/usr/bin/claude", "confine"]),
        &own
    ));
    assert!(!is_shim_command(
        &command(&["/opt/office/office-harnessd"]),
        &own
    ));
}

#[test]
fn a_shim_started_from_the_running_program_is_a_step_too() {
    // After the program's file is removed, the server starts the shim from
    // its process entry, and each step keeps that name (B3).
    let own = OsString::from("/home/person/office/bin/office-harnessd");
    let command = |parts: &[&str]| parts.iter().map(OsString::from).collect::<Vec<_>>();

    assert!(is_shim_command(
        &command(&["/proc/self/exe", "confine"]),
        &own
    ));
    assert!(!is_shim_command(
        &command(&["/proc/self/exe", "agent-call"]),
        &own
    ));
}
