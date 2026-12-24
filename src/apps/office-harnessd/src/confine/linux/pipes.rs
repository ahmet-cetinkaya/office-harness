// SPDX-License-Identifier: AGPL-3.0-or-later

//! The messages between the shim, its stage, and the first process: a
//! release with the paths to check, and the verdict of the check.

use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use nix::errno::Errno;
use nix::fcntl::{FcntlArg, FdFlag, fcntl};
use nix::unistd::{close, read};

use crate::confine::cause::Cause;
use crate::confine::cover::Cover;

/// The byte of a check that passed.
pub const CHECK_PASSED: u8 = 0;
/// The byte that lets the first process go on.
const RELEASE: u8 = 1;
/// Ends each field of a release; no path holds it.
const FIELD_END: u8 = 0;

const OWN_DESCRIPTORS: &str = "/proc/self/fd";

/// Lets a child keep this end of a pipe across its start.
///
/// # Errors
/// `Unexpected` when the flag cannot be changed.
pub fn inherit(end: &OwnedFd) -> Result<(), Cause> {
    fcntl(end.as_raw_fd(), FcntlArg::F_SETFD(FdFlag::empty()))
        .map(|_| ())
        .map_err(|_| Cause::Unexpected)
}

/// Takes over an end that the process got by its number: the end opens
/// again through the process list as a descriptor that no child gets, and
/// the number is closed. Call it before a child mounts a new process list.
pub fn take_end(descriptor: i32) -> Option<File> {
    let reopened = OpenOptions::new()
        .write(true)
        .open(Path::new(OWN_DESCRIPTORS).join(descriptor.to_string()))
        .ok();
    let _ = close(descriptor);
    reopened
}

/// Writes one byte to an end that the process got by its number.
fn send_byte(descriptor: i32, byte: u8) {
    if let Some(pipe) = take_end(descriptor) {
        write_byte(pipe, byte);
    }
}

/// Sends the verdict of a check to an end that the process got by its
/// number.
pub fn send_verdict(descriptor: i32, verdict: Result<(), Cause>) {
    send_byte(descriptor, verdict_byte(verdict));
}

/// Sends the verdict of a check to an end that the process took over.
pub fn send_verdict_on(pipe: File, verdict: Result<(), Cause>) {
    write_byte(pipe, verdict_byte(verdict));
}

fn write_byte(mut pipe: File, byte: u8) {
    let _ = pipe.write_all(&[byte]);
}

fn verdict_byte(verdict: Result<(), Cause>) -> u8 {
    verdict.map_or_else(Cause::exit_code, |()| CHECK_PASSED)
}

/// The verdict byte: the check passed, or the code of the cause. No byte
/// means the sender ended before it could tell.
///
/// # Errors
/// The cause that the byte names, or `Unexpected`.
pub fn read_verdict(end: OwnedFd) -> Result<(), Cause> {
    let mut byte = [0_u8; 1];
    match File::from(end).read(&mut byte) {
        Ok(1) if byte[0] == CHECK_PASSED => Ok(()),
        Ok(1) => Err(Cause::from_exit_code(i32::from(byte[0])).unwrap_or(Cause::Unexpected)),
        _ => Err(Cause::Unexpected),
    }
}

/// Lets the first process go on and tells it the covers to check: the path
/// of each and the name of the file it shows (empty for none), each ended by
/// a zero byte, then the release byte. They travel here, not on
/// its command line, which is readable inside the session.
///
/// # Errors
/// `Unexpected` when the first process cannot be told.
pub fn send_release(mut pipe: File, covers: &[Cover]) -> Result<(), Cause> {
    let mut message = Vec::new();
    for cover in covers {
        let own_file = cover.own_file.as_deref().unwrap_or_default();
        for field in [cover.path.as_os_str(), own_file] {
            message.extend_from_slice(field.as_bytes());
            message.push(FIELD_END);
        }
    }
    message.push(RELEASE);
    pipe.write_all(&message).map_err(|_| Cause::Unexpected)
}

/// The covers of the release on an end that the process got by its number,
/// or `None` when the stage ended before it sent the release. The end is
/// closed after.
#[must_use]
pub fn read_release(descriptor: i32) -> Option<Vec<Cover>> {
    let message = read_to_end(descriptor);
    let _ = close(descriptor);
    let message = message?;
    let mut fields = message
        .strip_suffix(&[RELEASE])?
        .split_inclusive(|byte| *byte == FIELD_END)
        .map(|field| OsStr::from_bytes(field.strip_suffix(&[FIELD_END]).unwrap_or(field)));
    let mut covers = Vec::new();
    while let Some(path) = fields.next() {
        let own_file = fields.next()?;
        covers.push(Cover {
            path: path.into(),
            own_file: (!own_file.is_empty()).then(|| own_file.to_owned()),
        });
    }
    Some(covers)
}

fn read_to_end(descriptor: i32) -> Option<Vec<u8>> {
    let mut message = Vec::new();
    let mut buffer = [0_u8; 4096];
    loop {
        match read(descriptor, &mut buffer) {
            Ok(0) => return Some(message),
            Ok(count) => message.extend_from_slice(&buffer[..count]),
            Err(Errno::EINTR) => {}
            Err(_) => return None,
        }
    }
}

#[cfg(test)]
#[path = "pipes.tests.rs"]
mod tests;
