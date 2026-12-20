// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one skip rule of the tests that need real namespaces (0080 D10). A
//! machine that cannot make them skips the test with a line on stdout that
//! starts with `SKIPPED_MARKER` and names the test and the reason, unless
//! `OFFICE_REQUIRE_CONFINE_TESTS=1`: then the same condition fails the test,
//! so a runner that must run them never passes without running them.

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::thread;

pub const SKIPPED_MARKER: &str = "SKIPPED (no user namespaces):";
const REQUIRE_VARIABLE: &str = "OFFICE_REQUIRE_CONFINE_TESTS";
const PRIVATE_MODE: u32 = 0o700;

/// Whether the calling test may run. The test harness names the thread of a
/// test after the test, so the line names it without an argument.
pub fn can_confine() -> bool {
    let Some(reason) = probe_failure() else {
        return true;
    };
    let current = thread::current();
    let test = current.name().unwrap_or("a test");
    assert!(
        env::var(REQUIRE_VARIABLE).as_deref() != Ok("1"),
        "{test}: {reason}, and {REQUIRE_VARIABLE}=1 asks for these tests"
    );
    // The stable harness has no skipped state, so the test reports ok; the
    // marker line shows with `--nocapture` and in the output of a failed run.
    println!("{SKIPPED_MARKER} {test}: {reason}");
    false
}

/// Whether a session started on this machine is hidden, so a test knows
/// whether the office records a start that is not (0080/FR-009).
pub fn sessions_start_hidden() -> bool {
    probe_failure().is_none()
}

/// The reason the probe of the shim fails on this machine, or `None`.
fn probe_failure() -> Option<String> {
    let root = tempfile::tempdir().expect("scratch folder");
    let data_folder = root.path().join("office");
    let private = data_folder.join("private");
    fs::create_dir_all(&private).expect("private folder");
    for folder in [&data_folder, &private] {
        fs::set_permissions(folder, fs::Permissions::from_mode(PRIVATE_MODE)).expect("mode");
    }
    let probe = Command::new(env!("CARGO_BIN_EXE_office-harnessd"))
        .args(["confine", "--probe", "--data-folder"])
        .arg(&data_folder)
        .output()
        .expect("probe");
    (!probe.status.success()).then(|| {
        format!(
            "the probe of this machine failed with {:?}",
            probe.status.code()
        )
    })
}
