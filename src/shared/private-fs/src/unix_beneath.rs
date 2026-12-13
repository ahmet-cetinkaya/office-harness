// SPDX-License-Identifier: AGPL-3.0-or-later

//! Checked opens on Unix. `nix` 0.28 `openat` returns a raw descriptor, so
//! this file allows `unsafe` code for itself, for `OwnedFd::from_raw_fd` on a
//! descriptor that `openat` has just returned and nobody else owns. Every
//! other step uses safe `std` and `nix` calls.
#![allow(unsafe_code)]

use std::fs::{self, File, Metadata, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use nix::NixPath;
use nix::dir::{Dir, Type};
use nix::errno::Errno;
use nix::fcntl::{self, OFlag};
use nix::sys::stat::{self, Mode, SFlag};

use crate::{
    BeneathRefusal, FileIdentity, OpenedFile, io_refusal, is_allowed_component,
    require_allowed_final_name,
};

/// Flags that keep an open from ever blocking on a FIFO or a device, from
/// taking a controlling terminal, and from leaking into a child process.
fn safe_flags() -> OFlag {
    OFlag::O_NONBLOCK | OFlag::O_NOCTTY | OFlag::O_CLOEXEC
}

fn folder_flags() -> OFlag {
    OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | safe_flags()
}

fn file_flags() -> OFlag {
    OFlag::O_RDONLY | OFlag::O_NOFOLLOW | safe_flags()
}

/// The one place a raw descriptor becomes an owned one.
fn open_at<P: ?Sized + NixPath>(
    folder: Option<&File>,
    name: &P,
    flags: OFlag,
) -> Result<File, BeneathRefusal> {
    let raw = fcntl::openat(folder.map(AsRawFd::as_raw_fd), name, flags, Mode::empty())
        .map_err(refusal_of)?;
    // SAFETY: `openat` has just returned `raw` as a new open descriptor that
    // no other owner holds, so `OwnedFd` may take over closing it once.
    Ok(File::from(unsafe { OwnedFd::from_raw_fd(raw) }))
}

fn refusal_of(errno: Errno) -> BeneathRefusal {
    match errno {
        Errno::ENOENT => BeneathRefusal::NotFound,
        Errno::ELOOP => BeneathRefusal::Link,
        Errno::ENOTDIR | Errno::EISDIR => BeneathRefusal::WrongKind,
        other => BeneathRefusal::Io(io::Error::from(other).kind()),
    }
}

fn identity_of(metadata: &Metadata) -> FileIdentity {
    FileIdentity {
        device: metadata.dev(),
        index: metadata.ino(),
    }
}

/// Opens the root and checks it against the pin before anything below it.
fn open_root(
    root: &Path,
    expected_root: Option<FileIdentity>,
) -> Result<(File, FileIdentity), BeneathRefusal> {
    let flags = OFlag::O_RDONLY | OFlag::O_DIRECTORY | safe_flags();
    let folder = open_at(None, root, flags)?;
    let metadata = folder.metadata().map_err(|error| io_refusal(&error))?;
    let identity = identity_of(&metadata);
    if expected_root.is_some_and(|pinned| pinned != identity) {
        return Err(BeneathRefusal::RootChanged);
    }
    Ok((folder, identity))
}

pub fn open_beneath(
    root: &Path,
    expected_root: Option<FileIdentity>,
    components: &[&str],
    max_bytes: u64,
) -> Result<OpenedFile, BeneathRefusal> {
    let (mut folder, root_identity) = open_root(root, expected_root)?;
    let Some((last, middle)) = components.split_last() else {
        return Err(BeneathRefusal::InvalidComponent);
    };
    for name in middle {
        folder = open_at(Some(&folder), *name, folder_flags())?;
    }
    let file = open_at(Some(&folder), *last, file_flags())?;
    let metadata = file.metadata().map_err(|error| io_refusal(&error))?;
    require_one_regular_file(&metadata)?;
    Ok(OpenedFile {
        identity: identity_of(&metadata),
        root_identity: Some(root_identity),
        len: metadata.len(),
        max_bytes,
        file,
    })
}

fn require_one_regular_file(metadata: &Metadata) -> Result<(), BeneathRefusal> {
    if !metadata.file_type().is_file() {
        return Err(BeneathRefusal::NotRegular);
    }
    if metadata.nlink() != 1 {
        return Err(BeneathRefusal::HardLinked);
    }
    Ok(())
}

pub fn list_folders_beneath(
    root: &Path,
    expected_root: Option<FileIdentity>,
) -> Result<(Vec<String>, FileIdentity), BeneathRefusal> {
    let (root_folder, root_identity) = open_root(root, expected_root)?;
    let raw_root = root_folder.as_raw_fd();
    let mut listing =
        Dir::openat(Some(raw_root), ".", folder_flags(), Mode::empty()).map_err(refusal_of)?;
    let mut names = Vec::new();
    for entry in listing.iter() {
        let entry = entry.map_err(refusal_of)?;
        let Ok(name) = entry.file_name().to_str() else {
            continue;
        };
        if !is_allowed_component(name) {
            continue;
        }
        if is_plain_folder(raw_root, name, entry.file_type()) {
            names.push(name.to_owned());
        }
    }
    Ok((names, root_identity))
}

/// A folder and not a link to one. Some file systems give no entry type, so
/// those entries are asked with `fstatat`, which does not follow a link.
fn is_plain_folder(raw_root: RawFd, name: &str, entry_type: Option<Type>) -> bool {
    match entry_type {
        Some(kind) => kind == Type::Directory,
        None => stat::fstatat(Some(raw_root), name, fcntl::AtFlags::AT_SYMLINK_NOFOLLOW).is_ok_and(
            |found| SFlag::from_bits_truncate(found.st_mode) & SFlag::S_IFMT == SFlag::S_IFDIR,
        ),
    }
}

pub fn open_regular_bounded(
    path: &Path,
    max_bytes: u64,
    refused: &[FileIdentity],
) -> Result<OpenedFile, BeneathRefusal> {
    let before_open = fs::metadata(path).map_err(|error| io_refusal(&error))?;
    if !before_open.file_type().is_file() {
        return Err(BeneathRefusal::NotRegular);
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags((OFlag::O_NONBLOCK | OFlag::O_NOCTTY).bits())
        .open(path)
        .map_err(|error| io_refusal(&error))?;
    let metadata = file.metadata().map_err(|error| io_refusal(&error))?;
    require_one_regular_file(&metadata)?;
    if metadata.len() > max_bytes {
        return Err(BeneathRefusal::TooLarge);
    }
    let identity = identity_of(&metadata);
    if refused.contains(&identity) {
        return Err(BeneathRefusal::RefusedIdentity);
    }
    require_allowed_final_name(final_path_of(&file))?;
    Ok(OpenedFile {
        identity,
        root_identity: None,
        len: metadata.len(),
        max_bytes,
        file,
    })
}

#[cfg(target_os = "linux")]
fn final_path_of(file: &File) -> Option<PathBuf> {
    fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()
}

#[cfg(target_os = "macos")]
fn final_path_of(file: &File) -> Option<PathBuf> {
    let mut path = PathBuf::new();
    // nix 0.28 unwraps a path that is not UTF-8 and can panic; a panic is
    // the same refusal as an unknown path.
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fcntl::fcntl(file.as_raw_fd(), fcntl::FcntlArg::F_GETPATH(&mut path))
    }));
    outcome.ok()?.ok()?;
    Some(path)
}

/// No way to name an open file is known here, so the name check refuses.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn final_path_of(_file: &File) -> Option<PathBuf> {
    None
}

pub fn file_identity(path: &Path) -> Result<FileIdentity, BeneathRefusal> {
    fs::metadata(path)
        .map(|metadata| identity_of(&metadata))
        .map_err(|error| io_refusal(&error))
}
