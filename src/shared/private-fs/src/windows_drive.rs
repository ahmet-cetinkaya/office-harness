// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a drive letter or a volume name stands for. The standard library has no call for it,
//! so this module calls Win32 and allows `unsafe` code for that one call.
#![allow(unsafe_code)]

use windows_sys::Win32::Storage::FileSystem::QueryDosDeviceW;

/// Longer than any device text; a longer one fails and is refused.
const LONGEST_DEVICE_TEXT: usize = 1024;

/// The device text of `name` (`C:` or `Volume{id}`), read from the name table of this
/// computer, so no host is asked. `None` when the name is not in use.
pub fn device_of(name: &str) -> Option<String> {
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut device = [0_u16; LONGEST_DEVICE_TEXT];
    let capacity = u32::try_from(device.len()).ok()?;
    // SAFETY: `name` ends with a null and lives past the call, and `device`
    // is writable for the `capacity` units that the call may fill.
    let written = unsafe { QueryDosDeviceW(name.as_ptr(), device.as_mut_ptr(), capacity) };
    if written == 0 {
        return None;
    }
    // The first text is the current meaning; older ones may follow it.
    let end = device.iter().position(|unit| *unit == 0)?;
    String::from_utf16(&device[..end]).ok()
}
