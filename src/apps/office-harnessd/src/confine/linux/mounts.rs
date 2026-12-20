// SPDX-License-Identifier: AGPL-3.0-or-later

//! The mounts of the shim in its own mount namespace (0080 D3): every path
//! to the data folder becomes read-only, an empty read-only file system
//! covers every path to the private folder, and the worktrees stay
//! writable. Nothing here reaches the mounts outside the namespace.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use nix::mount::{MsFlags, mount};
use nix::sys::statvfs::{FsFlags, statvfs};

use crate::confine::cause::Cause;
use crate::confine::mount_aliases::{aliases, mounts_inside, parse_mountinfo};

const MOUNTINFO_FILE: &str = "/proc/self/mountinfo";
const PRIVATE_FOLDER: &str = "private";
/// Folders that a session reads but must not change.
const READ_ONLY_FOLDERS: [&str; 2] = ["hooks", "bin"];
const WORKTREES_FOLDER: &str = "worktrees";
const COVER_FILE_SYSTEM: &str = "tmpfs";
const COVER_OPTIONS: &str = "size=4k,nr_inodes=1,mode=0500";

/// The paths that the mounts change, found before any of them is made.
#[derive(Debug)]
pub struct MountPlan {
    /// Every path to the data folder, the resolved one first.
    pub data_folders: Vec<PathBuf>,
    /// Every path that shows the private folder or a part of it.
    pub private_covers: Vec<PathBuf>,
}

/// Finds every path to the data folder (a resolved path) and to its
/// private folder, each confirmed by its device and inode.
///
/// # Errors
/// `FolderNotFound` when a folder is missing, `Unexpected` when the mount
/// table cannot be read.
pub fn plan(data_folder: &Path) -> Result<MountPlan, Cause> {
    let private_folder = data_folder.join(PRIVATE_FOLDER);
    let data_identity = identity(data_folder).ok_or(Cause::FolderNotFound)?;
    let private_identity = identity(&private_folder).ok_or(Cause::FolderNotFound)?;
    let table = fs::read_to_string(MOUNTINFO_FILE).map_err(|_| Cause::Unexpected)?;
    let entries = parse_mountinfo(&table);
    let data_folders: Vec<PathBuf> = aliases(&entries, data_folder)
        .into_iter()
        .filter(|path| identity(path) == Some(data_identity))
        .collect();
    let mut private_covers: Vec<PathBuf> = Vec::new();
    let confirmed = data_folders
        .iter()
        .map(|folder| folder.join(PRIVATE_FOLDER))
        .chain(aliases(&entries, &private_folder))
        .filter(|path| identity(path) == Some(private_identity));
    for path in confirmed.chain(mounts_inside(&entries, &private_folder)) {
        if !private_covers.contains(&path) {
            private_covers.push(path);
        }
    }
    Ok(MountPlan {
        data_folders,
        private_covers,
    })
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
    for (index, cover) in plan.private_covers.iter().enumerate() {
        cover_with_empty_folder(cover).map_err(|_| failure_at(index))?;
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

/// The folder read-only with everything below it, `hooks/` and `bin/`
/// read-only when they are mounts of their own, and the worktrees writable.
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
    let mut flags = MsFlags::MS_BIND | MsFlags::MS_REMOUNT | kept_flags(folder)?;
    if access == Access::ReadOnly {
        flags |= MsFlags::MS_RDONLY;
    }
    mount(None::<&str>, folder, None::<&str>, flags, None::<&str>)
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

fn cover_with_empty_folder(path: &Path) -> nix::Result<()> {
    mount(
        Some(COVER_FILE_SYSTEM),
        path,
        Some(COVER_FILE_SYSTEM),
        MsFlags::MS_RDONLY | MsFlags::MS_NOSUID | MsFlags::MS_NODEV | MsFlags::MS_NOEXEC,
        Some(COVER_OPTIONS),
    )
}

/// The device and inode of what the path names.
fn identity(path: &Path) -> Option<(u64, u64)> {
    fs::metadata(path)
        .ok()
        .map(|metadata| (metadata.dev(), metadata.ino()))
}
