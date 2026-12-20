// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::fs;

use super::*;

#[test]
fn the_installed_program_runs_the_shim_when_it_is_the_same_program() {
    let folder = tempfile::tempdir().expect("folder");
    let running = folder.path().join("login-copy");
    let installed = folder.path().join("installed");
    fs::write(&running, b"the program").expect("running");
    fs::write(&installed, b"the program").expect("installed");

    assert_eq!(shim_program(&running, &installed), installed);
}

#[test]
fn another_version_or_no_installed_program_keeps_the_running_one() {
    let folder = tempfile::tempdir().expect("folder");
    let running = folder.path().join("login-copy");
    let other = folder.path().join("other");
    let longer = folder.path().join("longer");
    fs::write(&running, b"the program").expect("running");
    fs::write(&other, b"the progran").expect("other");
    fs::write(&longer, b"the program 2").expect("longer");

    assert_eq!(shim_program(&running, &other), running);
    assert_eq!(shim_program(&running, &longer), running);
    assert_eq!(
        shim_program(&running, &folder.path().join("missing")),
        running
    );
}
