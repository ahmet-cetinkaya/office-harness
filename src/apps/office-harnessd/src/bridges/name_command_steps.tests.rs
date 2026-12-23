// SPDX-License-Identifier: AGPL-3.0-or-later

use std::thread;

use super::*;

const SOON: Duration = Duration::from_millis(20);
const LATE: Duration = Duration::from_secs(30);

#[test]
fn a_command_that_does_not_begin_in_time_waits() {
    let steps = NameCommandSteps::default();
    let state = steps.wait_within(EntryId::generate(), SOON, LATE);
    assert_eq!(state, NameInCli::Waiting);
}

#[test]
fn a_command_that_began_is_waited_for_until_it_ended() {
    let steps = NameCommandSteps::default();
    let entry_id = EntryId::generate();
    steps.typing_began(entry_id);
    let ending = steps.clone();
    let typing = thread::spawn(move || {
        thread::sleep(SOON * 3);
        ending.ended(EntryId::generate(), NameInCli::Waiting);
        ending.ended(entry_id, NameInCli::Shown);
    });
    assert_eq!(steps.wait_within(entry_id, SOON, LATE), NameInCli::Shown);
    typing.join().expect("the typing ends");
}

#[test]
fn a_command_that_began_and_does_not_end_in_time_waits() {
    let steps = NameCommandSteps::default();
    let entry_id = EntryId::generate();
    steps.typing_began(entry_id);
    let state = steps.wait_within(entry_id, Duration::ZERO, SOON);
    assert_eq!(state, NameInCli::Waiting);
}

#[test]
fn the_steps_remember_a_bounded_number_of_commands() {
    let steps = NameCommandSteps::default();
    let first = EntryId::generate();
    steps.ended(first, NameInCli::Shown);
    for _ in 0..REMEMBERED {
        steps.ended(EntryId::generate(), NameInCli::Shown);
    }
    let remembered = steps.shared.steps.lock().expect("lock");
    assert_eq!(remembered.len(), REMEMBERED);
    assert!(remembered.iter().all(|(known, _)| *known != first));
}
