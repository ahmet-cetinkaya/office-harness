// SPDX-License-Identifier: AGPL-3.0-or-later

//! The mounts of the shim in its own mount namespace (0080 D3): every path
//! to the data folder becomes read-only, an empty read-only file system
//! covers every path to the private folder, another one that shows only the
//! file of this session covers every path to the instructions files, and the
//! worktrees stay writable. Nothing here reaches the mounts outside the namespace.

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use nix::errno::Errno;
use nix::mount::{MsFlags, mount};
use nix::sys::statvfs::{FsFlags, statvfs};

use crate::config::INSTRUCTIONS_FOLDER;
use crate::confine::cause::Cause;
use crate::confine::cover::Cover;
use crate::confine::mount_aliases::{MountEntry, aliases, mounts_inside, parse_mountinfo};

const MOUNTINFO_FILE: &str = "/proc/self/mountinfo";
const PRIVATE_FOLDER: &str = "private";
/// Folders that a session reads but must not change.
const READ_ONLY_FOLDERS: [&str; 3] = ["hooks", "bin", "call"];
const WORKTREES_FOLDER: &str = "worktrees";
const COVER_FILE_SYSTEM: &str = "tmpfs";
const COVER_OPTIONS: &str = "size=4k,nr_inodes=1,mode=0500";
/// One more entry than the folder itself: the place of the session's file.
const COVER_WITH_FILE_OPTIONS: &str = "size=4k,nr_inodes=2,mode=0500";
/// Names an open file, so a mount takes that very file.
const OWN_DESCRIPTORS: &str = "/proc/self/fd";

const COVER_FLAGS: MsFlags = MsFlags::MS_NOSUID
    .union(MsFlags::MS_NODEV)
    .union(MsFlags::MS_NOEXEC);

/// The paths that the mounts change, found before any of them is made.
#[derive(Debug)]
pub struct MountPlan {
    /// Every path to the data folder, the resolved one first.
    pub data_folders: Vec<PathBuf>,
    /// Every path that shows the private folder, the instructions files, or a
    /// part of them, that of the private folder first.
    pub covers: Vec<Cover>,
}

/// Finds every path to the data folder (a resolved path), to its private
/// folder, and to the folder of the instructions files, each confirmed by its
/// device and inode. `instructions_file` is the one that the session reads; its
/// name counts, so no file outside the folder shows. A server that keeps no
/// such folder has no file to cover.
///
/// # Errors
/// `FolderNotFound` when a folder is missing, `Unexpected` when the mount
/// table or the folder of the instructions files cannot be read.
pub fn plan(data_folder: &Path, instructions_file: Option<&Path>) -> Result<MountPlan, Cause> {
    let data_identity = identity(data_folder).ok_or(Cause::FolderNotFound)?;
    let table = fs::read_to_string(MOUNTINFO_FILE).map_err(|_| Cause::Unexpected)?;
    let entries = parse_mountinfo(&table);
    let data_folders: Vec<PathBuf> = aliases(&entries, data_folder)
        .into_iter()
        .filter(|path| identity(path) == Some(data_identity))
        .collect();
    let covers_of = |name: &str, own_file: Option<&OsStr>| {
        covers_of(&entries, &data_folders, &data_folder.join(name), own_file)
    };
    let mut covers = covers_of(PRIVATE_FOLDER, None)?;
    if instructions_file.is_some() || is_there(&data_folder.join(INSTRUCTIONS_FOLDER))? {
        let own_file = instructions_file.and_then(Path::file_name);
        covers.extend(covers_of(INSTRUCTIONS_FOLDER, own_file)?);
    }
    Ok(MountPlan {
        data_folders,
        covers,
    })
}

/// Only a path that is surely missing needs no cover.
fn is_there(path: &Path) -> Result<bool, Cause> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(Cause::Unexpected),
    }
}

/// Every path that shows `folder` or a part of it. Only a path of the whole
/// folder shows `own_file`.
fn covers_of(
    entries: &[MountEntry],
    data_folders: &[PathBuf],
    folder: &Path,
    own_file: Option<&OsStr>,
) -> Result<Vec<Cover>, Cause> {
    let folder_identity = identity(folder).ok_or(Cause::FolderNotFound)?;
    let name = folder.file_name().ok_or(Cause::FolderNotFound)?;
    let whole = data_folders
        .iter()
        .map(|data_folder| data_folder.join(name))
        .chain(aliases(entries, folder))
        .filter(|path| identity(path) == Some(folder_identity))
        .map(|path| Cover {
            path,
            own_file: own_file.map(OsStr::to_owned),
        });
    let parts = mounts_inside(entries, folder)
        .into_iter()
        .map(|path| Cover {
            path,
            own_file: None,
        });
    let mut covers: Vec<Cover> = Vec::new();
    for cover in whole.chain(parts) {
        if covers.iter().all(|known| known.path != cover.path) {
            covers.push(cover);
        }
    }
    Ok(covers)
}

/// Makes the mounts of the plan. A failure on the resolved data folder is
/// `MountRefused`; one on another path is `AliasNotCoverable`.
///
/// # Errors
/// The cause of the first mount that failed.
pub fn apply(plan: &MountPlan) -> Result<(), Cause> {
    // Mounts made from here on stay in this namespace.
    mount(
        None::<&str>,
        "/",
        None::<&str>,
        MsFlags::MS_REC | MsFlags::MS_SLAVE,
        None::<&str>,
    )
    .map_err(|_| Cause::MountRefused)?;
    for (index, folder) in plan.data_folders.iter().enumerate() {
        protect_data_folder(folder).map_err(|_| failure_at(index))?;
    }
    for (index, cover) in plan.covers.iter().enumerate() {
        make_cover(cover).map_err(|_| failure_at(index))?;
    }
    Ok(())
}

/// The first path of a list is the resolved one: the system refused the
/// mount. A later one is another path that stays uncovered.
const fn failure_at(index: usize) -> Cause {
    if index == 0 {
        Cause::MountRefused
    } else {
        Cause::AliasNotCoverable
    }
}

/// The folder read-only with everything below it, `hooks/`, `bin/`, and
/// `call/` read-only when they are mounts of their own, and the worktrees
/// writable.
fn protect_data_folder(folder: &Path) -> nix::Result<()> {
    bind(folder, Access::ReadOnly)?;
    for name in READ_ONLY_FOLDERS {
        let inner = folder.join(name);
        if inner.is_dir() {
            bind(&inner, Access::ReadOnly)?;
        }
    }
    let worktrees = folder.join(WORKTREES_FOLDER);
    if worktrees.is_dir() {
        bind(&worktrees, Access::Writable)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Access {
    ReadOnly,
    Writable,
}

/// Binds the folder onto itself with what is mounted below it, then sets its
/// access. The remount keeps the no-setuid, no-device, and no-execute flags
/// it had, and passes no time flags, which a copied mount locks.
fn bind(folder: &Path, access: Access) -> nix::Result<()> {
    mount(
        Some(folder),
        folder,
        None::<&str>,
        MsFlags::MS_BIND | MsFlags::MS_REC,
        None::<&str>,
    )?;
    set_access(folder, access)
}

/// Sets the access of the mount at `path` and keeps its other flags.
fn set_access(path: &Path, access: Access) -> nix::Result<()> {
    let mut flags = MsFlags::MS_BIND | MsFlags::MS_REMOUNT | kept_flags(path)?;
    if access == Access::ReadOnly {
        flags |= MsFlags::MS_RDONLY;
    }
    mount(None::<&str>, path, None::<&str>, flags, None::<&str>)
}

fn kept_flags(folder: &Path) -> nix::Result<MsFlags> {
    let current = statvfs(folder)?.flags();
    let mut flags = MsFlags::empty();
    for (present, kept) in [
        (FsFlags::ST_NOSUID, MsFlags::MS_NOSUID),
        (FsFlags::ST_NODEV, MsFlags::MS_NODEV),
        (FsFlags::ST_NOEXEC, MsFlags::MS_NOEXEC),
    ] {
        if current.contains(present) {
            flags |= kept;
        }
    }
    Ok(flags)
}

fn make_cover(cover: &Cover) -> nix::Result<()> {
    match &cover.own_file {
        None => cover_with_empty_folder(&cover.path),
        Some(name) => cover_with_own_file(&cover.path, name),
    }
}

/// Covers the folder and shows the one file in it, read-only. The file is
/// opened before the cover hides it, not through a link, and without a wait
/// for the other end of a named pipe.
fn cover_with_own_file(folder: &Path, name: &OsStr) -> nix::Result<()> {
    let place = folder.join(name);
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK)
        .open(&place)
        .map_err(|error| errno_of(&error))?;
    if !file.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return Err(Errno::EINVAL);
    }
    mount(
        Some(COVER_FILE_SYSTEM),
        folder,
        Some(COVER_FILE_SYSTEM),
        COVER_FLAGS,
        Some(COVER_WITH_FILE_OPTIONS),
    )?;
    File::create_new(&place).map_err(|error| errno_of(&error))?;
    let opened = Path::new(OWN_DESCRIPTORS).join(file.as_raw_fd().to_string());
    mount(
        Some(&opened),
        &place,
        None::<&str>,
        MsFlags::MS_BIND,
        None::<&str>,
    )?;
    set_access(&place, Access::ReadOnly)?;
    set_access(folder, Access::ReadOnly)
}

fn errno_of(error: &std::io::Error) -> Errno {
    error.raw_os_error().map_or(Errno::EIO, Errno::from_raw)
}

fn cover_with_empty_folder(path: &Path) -> nix::Result<()> {
    mount(
        Some(COVER_FILE_SYSTEM),
        path,
        Some(COVER_FILE_SYSTEM),
        COVER_FLAGS | MsFlags::MS_RDONLY,
        Some(COVER_OPTIONS),
    )
}

/// The device and inode of what the path names.
fn identity(path: &Path) -> Option<(u64, u64)> {
    fs::metadata(path)
        .ok()
        .map(|metadata| (metadata.dev(), metadata.ino()))
}
