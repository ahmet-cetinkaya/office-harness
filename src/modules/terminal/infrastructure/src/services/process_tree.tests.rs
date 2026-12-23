// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Write;
use std::process::Command;

use super::unix::{MAX_DESCENDANTS, descendants, descendants_in};

#[test]
fn walks_children_and_grandchildren_only() {
    let table = "  1     0\n 10     1\n 11    10\n 12    11\n 20     1\n 13    10\n";
    let mut found = descendants_in(10, table);
    found.sort_unstable();
    assert_eq!(found, [11, 12, 13]);
}

#[test]
fn ignores_lines_that_are_not_pairs_of_numbers() {
    assert_eq!(descendants_in(10, "garbage\n 5\n a b\n"), Vec::new());
}

#[test]
fn stops_walking_at_the_cap() {
    let mut wide = String::new();
    for offset in 0..MAX_DESCENDANTS + 50 {
        writeln!(wide, "{} 1", offset + 10).expect("a string takes text");
    }
    assert_eq!(descendants_in(1, &wide).len(), MAX_DESCENDANTS);
}

#[test]
fn a_child_of_a_running_process_is_found() {
    let mut child = Command::new("sleep").arg("30").spawn().expect("child");

    let found = descendants(std::process::id());

    let _ = child.kill();
    let _ = child.wait();
    assert!(found.contains(&child.id()), "{found:?}");
}

/// The walk runs in the server, so a program that someone put on its `PATH`
/// never runs for it. The test runs itself again with such a program there.
#[cfg(target_os = "linux")]
#[test]
fn the_walk_runs_no_program_from_the_path() {
    use std::env;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    const AGAIN: &str = "OFFICE_TEST_WALK_AGAIN";
    if env::var_os(AGAIN).is_some() {
        descendants(std::process::id());
        return;
    }
    let folder = tempfile::tempdir().expect("folder");
    let marker = folder.path().join("ran");
    let stand_in = folder.path().join("ps");
    fs::write(
        &stand_in,
        format!("#!/bin/sh\n: > '{}'\n", marker.display()),
    )
    .expect("script");
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o700)).expect("mode");

    let status = Command::new(env::current_exe().expect("test program"))
        .arg("the_walk_runs_no_program_from_the_path")
        .env("PATH", folder.path())
        .env(AGAIN, "1")
        .status()
        .expect("second run");

    assert!(status.success());
    assert!(!marker.exists(), "a program from the path ran");
}
