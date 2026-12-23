// SPDX-License-Identifier: AGPL-3.0-or-later

//! The data folder of the office as the attachment steps see it: nothing in
//! it is read or written, but in the worktree there that holds the agent's
//! folder (0080/FR-001, 0090/FR-012). The server is not confined, so it has
//! to keep this itself. The opened folders are judged, not the names that
//! lead to them.

use std::path::Path;

use crate::config::WORKTREES_FOLDER;

/// The data folder that agents must not reach through the server.
#[derive(Debug, Clone)]
pub struct DataFolderGuard {
    data_folder: platform::DataFolder,
}

impl DataFolderGuard {
    /// Takes hold of the data folder once, at the start of the server: a
    /// session can rename a folder above it later (0080/A7 (8)). A folder
    /// that cannot be opened closes every step.
    #[must_use]
    pub fn open(data_folder: &Path) -> Self {
        Self {
            data_folder: platform::hold(data_folder),
        }
    }
}

/// A worktree lies two folders below the worktrees folder, as
/// `<repository>/<agent>` (0010 D2).
const WORKTREE_DEPTH: usize = 2;

/// The worktree that holds the first folder of `chain`, which lists a folder
/// and then every folder above it.
fn worktree_in<'chain, T: PartialEq>(chain: &'chain [T], worktrees: &T) -> Option<&'chain T> {
    let worktrees_at = chain.iter().position(|seen| seen == worktrees)?;
    chain.get(worktrees_at.checked_sub(WORKTREE_DEPTH)?)
}

/// Whether the folder of `chain` is open to an agent whose folder is the one
/// of `working_chain`: outside the data folder, or in the same worktree.
fn is_open_to_the_agent<T: PartialEq>(
    chain: &[T],
    working_chain: &[T],
    data: &T,
    worktrees: Option<&T>,
) -> bool {
    if !chain.contains(data) {
        return true;
    }
    worktrees.is_some_and(|worktrees| {
        let own = worktree_in(working_chain, worktrees);
        own.is_some() && own == worktree_in(chain, worktrees)
    })
}

/// Unix: folders are told apart by device and inode, so a link, another
/// spelling of a name, or a second mount of the data folder changes nothing.
#[cfg(unix)]
mod platform {
    use std::fs::{File, OpenOptions};
    use std::io;
    use std::os::fd::{AsRawFd, RawFd};
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::Path;
    use std::sync::Arc;

    use nix::fcntl::AtFlags;
    use nix::sys::stat::{fstat, fstatat};

    use super::{DataFolderGuard, WORKTREES_FOLDER, is_open_to_the_agent};

    /// No path of a system has more folders above one another.
    const MAX_FOLDER_DEPTH: usize = 1024;

    type Identity = (nix::libc::dev_t, nix::libc::ino_t);

    /// The open data folder, `None` when it could not be opened.
    pub(super) type DataFolder = Option<Arc<File>>;

    pub(super) fn hold(data_folder: &Path) -> DataFolder {
        open_folder(data_folder).ok().map(Arc::new)
    }

    impl DataFolderGuard {
        /// Whether a file may be read or made in the open folder `folder` for
        /// an agent with the open folder `working`. Anything that cannot be
        /// read answers no.
        pub(crate) fn admits_open(&self, folder: RawFd, working: RawFd) -> bool {
            let (Some(chain), Some(working_chain), Some(data_folder)) = (
                folders_from(folder),
                folders_from(working),
                self.data_folder.as_deref(),
            ) else {
                return false;
            };
            let Ok(data) = fstat(data_folder.as_raw_fd()) else {
                return false;
            };
            // Looked up below the held folder and as itself, so a link in its
            // place opens nothing.
            let worktrees = fstatat(
                Some(data_folder.as_raw_fd()),
                WORKTREES_FOLDER,
                AtFlags::AT_SYMLINK_NOFOLLOW,
            )
            .ok()
            .map(|found| (found.st_dev, found.st_ino));
            is_open_to_the_agent(
                &chain,
                &working_chain,
                &(data.st_dev, data.st_ino),
                worktrees.as_ref(),
            )
        }

        /// `admits_open` for folders that are not open yet.
        pub(crate) fn admits(&self, folder: &Path, working: &Path) -> bool {
            let (Ok(folder), Ok(working)) = (open_folder(folder), open_folder(working)) else {
                return false;
            };
            self.admits_open(folder.as_raw_fd(), working.as_raw_fd())
        }
    }

    /// Fails at once for anything but a folder, a swapped-in named pipe too.
    fn open_folder(path: &Path) -> io::Result<File> {
        OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_DIRECTORY)
            .open(path)
    }

    /// The open folder and every folder above it, up to the root, as they are
    /// now: each is reached from the handle, not by a path name.
    fn folders_from(folder: RawFd) -> Option<Vec<Identity>> {
        let mut chain = Vec::new();
        let mut up = String::from(".");
        for _ in 0..MAX_FOLDER_DEPTH {
            let found = fstatat(Some(folder), up.as_str(), AtFlags::empty()).ok()?;
            let seen = (found.st_dev, found.st_ino);
            if chain.last() == Some(&seen) {
                return Some(chain);
            }
            chain.push(seen);
            up.push_str("/..");
        }
        None
    }
}

/// Windows: folders are told apart by volume and file index, so a junction, a
/// short name, or another letter case changes nothing. The caller holds the
/// folders open, so their paths cannot change meanwhile.
#[cfg(windows)]
mod platform {
    use std::fs;
    use std::path::{Path, PathBuf};

    use same_file::Handle;

    use super::{DataFolderGuard, WORKTREES_FOLDER, is_open_to_the_agent};

    /// The path: a session is not confined on Windows (0080/A3).
    pub(super) type DataFolder = PathBuf;

    pub(super) fn hold(data_folder: &Path) -> DataFolder {
        data_folder.to_path_buf()
    }

    impl DataFolderGuard {
        /// Whether a file may be read or made in the folder `folder` for an
        /// agent with the folder `working`. Anything that cannot be read
        /// answers no.
        pub(crate) fn admits(&self, folder: &Path, working: &Path) -> bool {
            let (Some(chain), Some(working_chain), Ok(data)) = (
                folders_from(folder),
                folders_from(working),
                Handle::from_path(&self.data_folder),
            ) else {
                return false;
            };
            let worktrees_folder = self.data_folder.join(WORKTREES_FOLDER);
            let worktrees = worktrees_folder
                .symlink_metadata()
                .is_ok_and(|entry| entry.is_dir())
                .then(|| Handle::from_path(&worktrees_folder).ok())
                .flatten()
                .map(Ok);
            is_open_to_the_agent(&chain, &working_chain, &Ok(data), worktrees.as_ref())
        }
    }

    /// The folder and every folder above it. A folder above that cannot be
    /// opened stands there by its path; it is not the data folder, which the
    /// caller opens.
    fn folders_from(folder: &Path) -> Option<Vec<Result<Handle, PathBuf>>> {
        let folder = fs::canonicalize(folder).ok()?;
        Some(
            folder
                .ancestors()
                .map(|above| Handle::from_path(above).map_err(|_| above.to_path_buf()))
                .collect(),
        )
    }
}
