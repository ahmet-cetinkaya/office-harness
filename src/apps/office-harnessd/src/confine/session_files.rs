// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pid file and the status file of a session, which the server reads
//! (0080 D3). They are opened before the mounts make `hooks/` read-only. A
//! write that fails leaves the file short, which the server reads as a
//! start that is not hidden.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use super::arguments::ShimArguments;

const FILE_MODE: u32 = 0o600;

pub struct SessionFiles {
    pid: Option<File>,
    status: Option<File>,
}

impl SessionFiles {
    #[must_use]
    pub fn open(arguments: &ShimArguments) -> Self {
        Self {
            pid: arguments.pid_file.as_deref().and_then(open_owner_only),
            status: arguments.status_file.as_deref().and_then(open_owner_only),
        }
    }

    pub fn write_pid(&mut self, pid: u32) {
        write_line(self.pid.as_mut(), &pid.to_string());
    }

    pub fn write_status(&mut self, text: &str) {
        write_line(self.status.as_mut(), text);
    }
}

fn open_owner_only(path: &Path) -> Option<File> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(FILE_MODE)
        .open(path)
        .ok()
}

fn write_line(file: Option<&mut File>, text: &str) {
    if let Some(file) = file {
        let _ = writeln!(file, "{text}").and_then(|()| file.flush());
    }
}
