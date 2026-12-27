// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io::Write;
use std::thread;
use std::time::{Duration, Instant};

use super::{StatusListener, connect, send};

const WAIT: Duration = Duration::from_millis(400);
/// A process number that is not this test's.
const ANOTHER_PROCESS: u32 = 1;
const SHORTEST_SOCKET_PATH_LIMIT: usize = 104;

/// Sends from another thread of this process, as the sender stays
/// connected until the listener reads.
fn send_later(listener: &StatusListener, status: &'static str) -> thread::JoinHandle<()> {
    let address = listener.address().to_owned();
    thread::spawn(move || send(&address, status))
}

fn listener() -> StatusListener {
    StatusListener::bind().expect("bind")
}

#[test]
fn the_status_of_the_expected_sender_is_taken() {
    let listener = listener();
    let sender = send_later(&listener, "started");
    assert_eq!(listener.receive(std::process::id(), WAIT), "started");
    sender.join().expect("sender");
}

#[test]
fn a_status_from_another_process_is_not_taken() {
    let listener = listener();
    // This process is not the sender that the server waits for, as a
    // process outside the session is not its first process.
    let sender = send_later(&listener, "started");
    let begun = Instant::now();
    assert_eq!(listener.receive(ANOTHER_PROCESS, WAIT), "");
    assert!(begun.elapsed() >= WAIT);
    sender.join().expect("sender");
}

#[test]
fn the_wait_ends_with_an_empty_status_when_nothing_is_sent() {
    let listener = listener();
    assert_eq!(listener.receive(std::process::id(), WAIT), "");
}

#[test]
fn two_starts_get_two_addresses() {
    let first = listener();
    let second = listener();
    assert_ne!(first.address(), second.address());
}

/// A socket path must fit in 104 bytes with its end byte on macOS, the
/// shortest limit, whatever the data folder is (L4).
#[test]
fn an_address_fits_the_shortest_socket_path_limit() {
    let listener = listener();
    assert!(
        listener.address().len() < SHORTEST_SOCKET_PATH_LIMIT,
        "{}",
        listener.address()
    );
}

#[test]
fn a_sender_that_connected_in_time_is_heard_after_the_wait_for_a_connection() {
    let listener = listener();
    let address = listener.address().to_owned();
    let sender = thread::spawn(move || {
        let mut stream = connect(&address).expect("connection");
        thread::sleep(2 * WAIT);
        writeln!(stream, "started").expect("status");
    });

    assert_eq!(listener.receive(std::process::id(), WAIT), "started");

    sender.join().expect("sender");
}
