// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one-byte messages between the shim, its stage, and the first
//! process: a release, and the verdict of the check.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::Path;

use nix::fcntl::{FcntlArg, FdFlag, fcntl};
use nix::unistd::close;

use crate::confine::cause::Cause;

/// The byte of a check that passed.
pub const CHECK_PASSED: u8 = 0;
/// The byte that lets the first process go on.
pub const RELEASE: u8 = 1;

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
