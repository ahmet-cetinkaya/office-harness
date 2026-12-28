// SPDX-License-Identifier: AGPL-3.0-or-later

//! The program that runs the shim (0080 D8). The `.deb` package allows user
//! namespaces through an `AppArmor` profile for its installed path only, and
//! a server started at login runs its login copy; so the shim runs the
//! installed program when that is the same program, byte for byte.
//!
//! The two are compared once, at the server start. After an upgrade of the
//! package, the server that still runs starts the new program as its shim
//! until it restarts. That keeps the hiding on, as the profile names the
//! path. The server calls a session hidden only when the shim told so after
//! its own check of the private folder. A new program that does not know an
//! argument of the old server ends, and the session does not start.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

/// Where the `.deb` package installs the program.
pub const INSTALLED_PROGRAM: &str = "/usr/bin/office-harnessd";

const CHUNK_BYTES: usize = 64 * 1024;

/// `installed` when it holds the same bytes as `running`, else `running`:
/// a program that already differs at the server start could read the shim's
/// arguments another way.
#[must_use]
pub fn shim_program(running: &Path, installed: &Path) -> PathBuf {
    if same_contents(running, installed) {
        installed.to_path_buf()
    } else {
        running.to_path_buf()
    }
}

/// Whether both files can be read and hold the same bytes.
#[must_use]
pub fn same_contents(first: &Path, second: &Path) -> bool {
    let (Ok(first_file), Ok(second_file)) = (File::open(first), File::open(second)) else {
        return false;
    };
    let lengths = (first_file.metadata(), second_file.metadata());
    let (Ok(first_meta), Ok(second_meta)) = lengths else {
        return false;
    };
    if first_meta.len() != second_meta.len() {
        return false;
    }
    let mut first_reader = BufReader::new(first_file);
    let mut second_reader = BufReader::new(second_file);
    let mut first_chunk = vec![0_u8; CHUNK_BYTES];
    let mut second_chunk = vec![0_u8; CHUNK_BYTES];
    loop {
        let Ok(read) = first_reader.read(&mut first_chunk) else {
            return false;
        };
        if read == 0 {
            return true;
        }
        if second_reader.read_exact(&mut second_chunk[..read]).is_err()
            || first_chunk[..read] != second_chunk[..read]
        {
            return false;
        }
    }
}

#[cfg(test)]
#[path = "installed_program.tests.rs"]
mod tests;
