// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use super::{StatusListener, send};

const WAIT: Duration = Duration::from_millis(400);
/// A process number that is not this test's.
const ANOTHER_PROCESS: u32 = 1;

fn listener() -> (tempfile::TempDir, StatusListener) {
    let folder = tempfile::tempdir().expect("folder");
    let listener = StatusListener::bind(folder.path(), "session").expect("bind");
    (folder, listener)
}

#[test]
fn the_status_of_the_expected_sender_is_taken() {
    let (_folder, listener) = listener();
    send(listener.address(), "started");
    assert_eq!(listener.receive(std::process::id(), WAIT), "started");
}

#[test]
fn a_status_from_another_process_is_not_taken() {
    let (_folder, listener) = listener();
    // This process is not the sender that the server waits for, as a
    // process outside the session is not its first process.
    send(listener.address(), "started");
    let begun = Instant::now();
    assert_eq!(listener.receive(ANOTHER_PROCESS, WAIT), "");
    assert!(begun.elapsed() >= WAIT);
}

#[test]
fn the_wait_ends_with_an_empty_status_when_nothing_is_sent() {
    let (_folder, listener) = listener();
    assert_eq!(listener.receive(std::process::id(), WAIT), "");
}

#[test]
fn two_starts_get_two_addresses() {
    let (_first_folder, first) = listener();
    let (_second_folder, second) = listener();
    assert_ne!(first.address(), second.address());
}
