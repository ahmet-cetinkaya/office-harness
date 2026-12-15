// SPDX-License-Identifier: AGPL-3.0-or-later

//! A script file a test can start at once, however many tests fork around it.

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

const START_TRIES: usize = 100;
const START_PAUSE: Duration = Duration::from_millis(10);

/// Writes `script` to `path`, makes it executable, and returns once the
/// system agrees to start it.
///
/// A test thread that forks while the script is open for writing keeps it
/// open in the child until that child runs its own program, so a first start
/// can fail with "Text file busy". The probe ends the script as soon as it
/// has started, so a script that records its own runs should not use this.
pub fn write_executable(path: &Path, script: &str) {
    fs::write(path, script).expect("script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("executable");
    wait_until_startable(path);
}

fn wait_until_startable(path: &Path) {
    for _ in 0..START_TRIES {
        let started = Command::new(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        match started {
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                thread::sleep(START_PAUSE);
            }
            Err(_) => return,
            Ok(mut child) => {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
        }
    }
    panic!("{} stays busy", path.display());
}
