// SPDX-License-Identifier: AGPL-3.0-or-later

//! Checks of a path that an agent can choose, made before the office opens
//! it. On Windows an open of a share sends a sign-in proof of the user to
//! another host, so a link is read and judged, not followed. On other
//! systems no path form reaches another host and every path passes as it is.

#[cfg(not(windows))]
pub use other::{followed_inside, is_on_local_disks};
#[cfg(windows)]
pub use windows::{followed_inside, is_on_local_disks};

#[cfg(not(windows))]
mod other {
    use std::path::{Path, PathBuf};

    /// Every path passes unchanged.
    #[must_use]
    #[allow(
        clippy::unnecessary_wraps,
        reason = "a path is refused on Windows only"
    )]
    pub fn followed_inside(_root: &Path, _named_root: &Path, path: &Path) -> Option<PathBuf> {
        Some(path.to_owned())
    }

    /// No path form of this system names another host.
    #[must_use]
    pub fn is_on_local_disks(_path: &Path) -> bool {
        true
    }
}

#[cfg(windows)]
mod windows {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::{self, Path, PathBuf};

    use crate::windows_drive::device_of;
    use crate::windows_path::{AbsolutePath, Look, follow_inside, stays_on_local_disks};

    /// The path that `path` leads to inside `root`, with its links replaced
    /// and no link followed on the way; `None` when it leaves the root.
    /// `root` is canonical, and `named_root` is the name that the office uses
    /// for it. The root may be on a share: the person chose it.
    #[must_use]
    pub fn followed_inside(root: &Path, named_root: &Path, path: &Path) -> Option<PathBuf> {
        let root = AbsolutePath::parse(root.to_str()?)?;
        let named_root = named_root.to_str().and_then(AbsolutePath::parse);
        let path = root.join(path.to_str()?)?;
        follow_inside(&root, named_root.as_slice(), path, &look)
            .map(|followed| PathBuf::from(followed.to_text()))
    }

    /// Whether `path` and every link on it stay on the disks of this
    /// computer.
    #[must_use]
    pub fn is_on_local_disks(path: &Path) -> bool {
        // Only text work: it adds the current folder to a relative path and
        // turns a device name such as `C:\NUL` into its device path.
        let absolute = path::absolute(path).ok();
        absolute
            .as_deref()
            .and_then(Path::to_str)
            .and_then(AbsolutePath::parse)
            .is_some_and(|path| stays_on_local_disks(path, &device_of, &look))
    }

    /// Looks at the last part of `text`; the parts before it are no links.
    fn look(text: &str) -> Look {
        match fs::symlink_metadata(text) {
            Ok(metadata) if metadata.file_type().is_symlink() => fs::read_link(text)
                .ok()
                .and_then(|target| target.to_str().map(str::to_owned))
                .map_or(Look::Unknown, Look::Link),
            Ok(_) => Look::Plain,
            Err(error) if error.kind() == ErrorKind::NotFound => Look::Missing,
            Err(_) => Look::Unknown,
        }
    }
}
