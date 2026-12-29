// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Looks for real processes: one that this test started, and one that left
//! it.

use std::ffi::OsString;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use terminal_infrastructure::services::runs_outside_this_program;

const FIXTURE: &str = env!("CARGO_BIN_EXE_terminal-fixture");
const WAIT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(20);

fn has_argument(marker: &str) -> impl Fn(&[OsString]) -> bool + '_ {
    move |command| {
        command.first().is_some_and(|program| program == FIXTURE)
            && command.iter().any(|argument| argument == marker)
    }
}

fn wait_until(is_running: bool, marker: &str) {
    let deadline = Instant::now() + WAIT;
    while runs_outside_this_program(has_argument(marker)) != is_running {
        assert!(Instant::now() < deadline, "running is not {is_running}");
        thread::sleep(POLL_INTERVAL);
    }
}

#[test]
fn a_program_that_left_this_one_is_found_until_it_ends() {
    let marker = format!("left-{}", std::process::id());
    // The shell ends at once, so its child belongs to no process of the test.
    let started = Command::new("sh")
        .args(["-c", r#""$0" sleep "$1" >/dev/null 2>&1 & echo $!"#])
        .args([FIXTURE, &marker])
        .stdin(Stdio::null())
        .output()
        .expect("the shell runs");
    let pid = String::from_utf8(started.stdout).expect("a process id");

    wait_until(true, &marker);
    let ended = Command::new("kill")
        .arg(pid.trim())
        .status()
        .expect("kill runs");
    assert!(ended.success());
    wait_until(false, &marker);
}

#[test]
fn a_program_that_this_one_started_is_not_found() {
    let marker = format!("child-{}", std::process::id());
    let mut child = Command::new(FIXTURE)
        .args(["sleep", &marker])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .expect("the fixture starts");
    // Longer than a program needs to show its own command line.
    thread::sleep(Duration::from_millis(500));

    let is_found = runs_outside_this_program(has_argument(&marker));

    child.kill().expect("the fixture ends");
    child.wait().expect("the fixture is gone");
    assert!(!is_found);
}
