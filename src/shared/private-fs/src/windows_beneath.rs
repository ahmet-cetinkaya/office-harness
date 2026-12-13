// SPDX-License-Identifier: AGPL-3.0-or-later

//! Checked opens on Windows. Opening and sharing go through safe `std`
//! options; the two Win32 calls that `std` has no safe form for,
//! `GetFileInformationByHandle` and `GetFinalPathNameByHandleW`, are the only
//! `unsafe` code, so this file allows it for itself and each block says why it
//! is sound.
#![allow(unsafe_code)]

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::mem;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_NAME_NORMALIZED,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, GetFileInformationByHandle,
    GetFinalPathNameByHandleW, VOLUME_NAME_DOS,
};

use crate::{
    BeneathRefusal, FileIdentity, OpenedFile, io_refusal, is_allowed_component,
    require_allowed_final_name,
};

/// No `FILE_SHARE_DELETE`: a folder on the path cannot be renamed or deleted
/// while its handle is held.
const FOLDER_SHARE: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE;
/// The CLI appends to, renames, and deletes its own record while it is held.
const FILE_SHARE: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
const NO_REPARSE_FOLLOW: u32 = FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT;
const INITIAL_PATH_CAPACITY: usize = 512;

struct HandleInfo {
    identity: FileIdentity,
    attributes: u32,
    links: u32,
    len: u64,
}

impl HandleInfo {
    fn is_folder(&self) -> bool {
        self.attributes & FILE_ATTRIBUTE_DIRECTORY != 0
    }

    fn is_reparse_point(&self) -> bool {
        self.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
}

fn open_with(path: &Path, share: u32, flags: u32) -> Result<File, BeneathRefusal> {
    OpenOptions::new()
        .read(true)
        .share_mode(share)
        .custom_flags(flags)
        .open(path)
        .map_err(|error| io_refusal(&error))
}

fn handle_info(file: &File) -> Result<HandleInfo, BeneathRefusal> {
    // SAFETY: the structure is plain data that the call fills in, so all-zero
    // is a valid start, and the handle is open for as long as `file` lives.
    let info = unsafe {
        let mut info: BY_HANDLE_FILE_INFORMATION = mem::zeroed();
        if GetFileInformationByHandle(file.as_raw_handle(), &raw mut info) == 0 {
            return Err(io_refusal(&io::Error::last_os_error()));
        }
        info
    };
    Ok(HandleInfo {
        identity: FileIdentity {
            device: u64::from(info.dwVolumeSerialNumber),
            index: u64::from(info.nFileIndexHigh) << 32 | u64::from(info.nFileIndexLow),
        },
        attributes: info.dwFileAttributes,
        links: info.nNumberOfLinks,
        len: u64::from(info.nFileSizeHigh) << 32 | u64::from(info.nFileSizeLow),
    })
}

/// The normalized DOS path of the open handle, so case, 8.3 names, `subst`
/// drives, and mapped drives give one form.
fn final_path(file: &File) -> Option<PathBuf> {
    let mut buffer = vec![0_u16; INITIAL_PATH_CAPACITY];
    loop {
        let capacity = u32::try_from(buffer.len()).ok()?;
        // SAFETY: the buffer is writable for `capacity` UTF-16 units, and the
        // handle is open for as long as `file` lives.
        let needed = unsafe {
            GetFinalPathNameByHandleW(
                file.as_raw_handle(),
                buffer.as_mut_ptr(),
                capacity,
                VOLUME_NAME_DOS | FILE_NAME_NORMALIZED,
            )
        } as usize;
        match needed {
            0 => return None,
            size if size < buffer.len() => {
                return Some(PathBuf::from(OsString::from_wide(&buffer[..size])));
            }
            size => buffer.resize(size + 1, 0),
        }
    }
}

/// Opens one component by the final path of its parent handle, never again
/// through the root's own path, and checks it before the caller uses it.
fn open_component(
    parent_path: &Path,
    name: &str,
    is_last: bool,
) -> Result<(File, HandleInfo, PathBuf), BeneathRefusal> {
    let wanted = parent_path.join(name);
    let share = if is_last { FILE_SHARE } else { FOLDER_SHARE };
    let file = open_with(&wanted, share, NO_REPARSE_FOLLOW)?;
    let info = handle_info(&file)?;
    if info.is_reparse_point() {
        return Err(BeneathRefusal::Link);
    }
    match (is_last, info.is_folder()) {
        (true, true) => return Err(BeneathRefusal::NotRegular),
        (false, false) => return Err(BeneathRefusal::WrongKind),
        _ => {}
    }
    let actual = final_path(&file).ok_or(BeneathRefusal::FinalPathUnverified)?;
    if !is_same_path_without_case(&actual, &wanted) {
        return Err(BeneathRefusal::FinalPathUnverified);
    }
    Ok((file, info, actual))
}

/// NTFS finds a name in any case, and the final path gives the case on disk,
/// so each name is compared without ASCII case. An 8.3 name or any other
/// form differs in more than case and is refused.
fn is_same_path_without_case(actual: &Path, wanted: &Path) -> bool {
    let actual: Vec<_> = actual.components().collect();
    let wanted: Vec<_> = wanted.components().collect();
    actual.len() == wanted.len()
        && actual
            .iter()
            .zip(&wanted)
            .all(|(on_disk, asked)| on_disk.as_os_str().eq_ignore_ascii_case(asked.as_os_str()))
}

pub fn open_beneath(
    root: &Path,
    expected_root: Option<FileIdentity>,
    components: &[&str],
    max_bytes: u64,
) -> Result<OpenedFile, BeneathRefusal> {
    let Some((last, middle)) = components.split_last() else {
        return Err(BeneathRefusal::InvalidComponent);
    };
    let (root_file, root_identity, mut folder_path) = open_root(root, expected_root)?;
    let mut held_folders = vec![root_file];
    for name in middle {
        let (folder, _, path) = open_component(&folder_path, name, false)?;
        held_folders.push(folder);
        folder_path = path;
    }
    let (file, info, _) = open_component(&folder_path, last, true)?;
    if info.links != 1 {
        return Err(BeneathRefusal::HardLinked);
    }
    Ok(OpenedFile {
        file,
        identity: info.identity,
        root_identity: Some(root_identity),
        len: info.len,
        max_bytes,
        _held_folders: held_folders,
    })
}

/// Opens the root by its path, following a link there, and checks it against
/// the pin before anything below it.
fn open_root(
    root: &Path,
    expected_root: Option<FileIdentity>,
) -> Result<(File, FileIdentity, PathBuf), BeneathRefusal> {
    let file = open_with(root, FOLDER_SHARE, FILE_FLAG_BACKUP_SEMANTICS)?;
    let info = handle_info(&file)?;
    if !info.is_folder() {
        return Err(BeneathRefusal::WrongKind);
    }
    if expected_root.is_some_and(|pinned| pinned != info.identity) {
        return Err(BeneathRefusal::RootChanged);
    }
    let path = final_path(&file).ok_or(BeneathRefusal::FinalPathUnverified)?;
    Ok((file, info.identity, path))
}

pub fn list_folders_beneath(
    root: &Path,
    expected_root: Option<FileIdentity>,
) -> Result<(Vec<String>, FileIdentity), BeneathRefusal> {
    let (_held_root, identity, root_path) = open_root(root, expected_root)?;
    let entries = fs::read_dir(&root_path).map_err(|error| io_refusal(&error))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| io_refusal(&error))?;
        let kind = entry.file_type().map_err(|error| io_refusal(&error))?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if kind.is_dir() && is_allowed_component(&name) {
            names.push(name);
        }
    }
    Ok((names, identity))
}

pub fn open_regular_bounded(
    path: &Path,
    max_bytes: u64,
    refused: &[FileIdentity],
) -> Result<OpenedFile, BeneathRefusal> {
    let before_open = fs::metadata(path).map_err(|error| io_refusal(&error))?;
    if !before_open.is_file() {
        return Err(BeneathRefusal::NotRegular);
    }
    let file = open_with(path, FILE_SHARE, 0)?;
    let info = handle_info(&file)?;
    if info.is_folder() {
        return Err(BeneathRefusal::NotRegular);
    }
    if info.links != 1 {
        return Err(BeneathRefusal::HardLinked);
    }
    if info.len > max_bytes {
        return Err(BeneathRefusal::TooLarge);
    }
    if refused.contains(&info.identity) {
        return Err(BeneathRefusal::RefusedIdentity);
    }
    require_allowed_final_name(final_path(&file))?;
    Ok(OpenedFile {
        file,
        identity: info.identity,
        root_identity: None,
        len: info.len,
        max_bytes,
        _held_folders: Vec::new(),
    })
}

/// Opened with no read access, so the identity is taken without reading.
pub fn file_identity(path: &Path) -> Result<FileIdentity, BeneathRefusal> {
    let file = OpenOptions::new()
        .access_mode(0)
        .share_mode(FILE_SHARE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .map_err(|error| io_refusal(&error))?;
    handle_info(&file).map(|info| info.identity)
}

#[cfg(test)]
#[path = "windows_beneath.tests.rs"]
mod tests;
