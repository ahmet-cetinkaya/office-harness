// SPDX-License-Identifier: AGPL-3.0-or-later

//! A rename that never replaces what is there. The one of the standard
//! library replaces, so this module calls Win32 and allows `unsafe` code for
//! that one call.
#![allow(unsafe_code)]

use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

/// No flag: no replacing, and no copy to another drive.
const REFUSE_EXISTING_NAME: u32 = 0;

/// Renames `from` to `to`, and fails when `to` is there, an empty folder
/// included.
///
/// # Errors
/// The I/O error of the rename.
pub fn rename_to_new_name(from: &Path, to: &Path) -> io::Result<()> {
    let from = null_ended(from);
    let to = null_ended(to);
    // SAFETY: both texts end with a null and live past the call.
    let renamed = unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), REFUSE_EXISTING_NAME) };
    if renamed == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn null_ended(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}
