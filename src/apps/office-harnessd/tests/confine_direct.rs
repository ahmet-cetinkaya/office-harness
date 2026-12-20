// SPDX-License-Identifier: AGPL-3.0-or-later

//! A person who runs a step of the shim by hand gains no capability (0080
//! D8). The packaged profile lets the installed program make user
//! namespaces on systems that restrict them, so no step may hand a caller's
//! program a capability, whichever step the caller starts.

#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const PROGRAM: &str = env!("CARGO_BIN_EXE_office-harnessd");
/// The capability sets and the no-new-privileges flag of the program.
const REPORT: &str = "grep -E '^(CapInh|CapPrm|CapEff|CapAmb|NoNewPrivs):' /proc/self/status";
const NO_CAPABILITY: &str = "0000000000000000";
/// The byte that lets the first process go on, with no path to check.
const RELEASE: u8 = 1;

/// The value of each line of `REPORT`, by name.
fn report_of(output: &Output) -> Vec<(String, String)> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_owned(), value.trim().to_owned()))
        .collect()
}

fn assert_no_capability(output: &Output) {
    let report = report_of(output);
    let capabilities: Vec<_> = report
        .iter()
        .filter(|(name, _)| name.starts_with("Cap"))
        .collect();
    assert_eq!(capabilities.len(), 4, "{report:?}");
    for (name, value) in capabilities {
        assert_eq!(value, NO_CAPABILITY, "{name} of {report:?}");
    }
}

#[test]
fn the_last_step_run_by_hand_starts_the_program_with_no_capability() {
    let output = Command::new(PROGRAM)
        .args(["confine-exec", "--", "sh", "-c", REPORT])
        .stdin(Stdio::null())
        .output()
        .expect("last step");

    assert!(output.status.success(), "{output:?}");
    assert_no_capability(&output);
}

#[test]
fn the_first_process_run_by_hand_outside_a_namespace_starts_nothing() {
    let folder = tempfile::tempdir().expect("folder");
    let marker = folder.path().join("started");
    let mut first = Command::new(PROGRAM)
        .args([
            "confine-init",
            "--sync-fd",
            "0",
            "--report-fd",
            "2",
            "--user",
            "0",
            "--group",
            "0",
            "--",
            "touch",
        ])
        .arg(&marker)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("first process");
    first
        .stdin
        .take()
        .expect("release pipe")
        .write_all(&[RELEASE])
        .expect("release");

    let status = first.wait().expect("end");

    // Outside its namespaces it cannot mount its process list, so it gives
    // the cause and never starts the program.
    assert!(!status.success(), "{status:?}");
    assert!(!marker.exists());
}

#[test]
fn the_shim_run_by_hand_gives_its_program_no_capability() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let root = tempfile::tempdir().expect("folder");
    let data_folder = make_data_folder(root.path());

    let output = Command::new(PROGRAM)
        .args(["confine", "--data-folder"])
        .arg(&data_folder)
        .args(["--", "sh", "-c", REPORT])
        .stdin(Stdio::null())
        .output()
        .expect("shim");

    assert!(output.status.success(), "{output:?}");
    assert_no_capability(&output);
    let no_new_privileges = report_of(&output)
        .into_iter()
        .find(|(name, _)| name == "NoNewPrivs")
        .map(|(_, value)| value);
    assert_eq!(no_new_privileges.as_deref(), Some("1"));
}

/// A data folder in the new layout, private to the user.
fn make_data_folder(root: &Path) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let data_folder = root.join("office");
    for folder in [data_folder.clone(), data_folder.join("private")] {
        fs::create_dir_all(&folder).expect("folder");
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("mode");
    }
    data_folder
}
