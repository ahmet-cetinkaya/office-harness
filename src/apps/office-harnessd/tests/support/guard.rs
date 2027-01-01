// SPDX-License-Identifier: AGPL-3.0-or-later

//! The scratch guard (0061 SC-008): a test that makes an office folder first
//! proves that the folder is not the owner's own data folder, not a folder
//! around it, and not one that already holds a file. The check runs before
//! any read of the folder and before any write.

use std::io;
use std::path::{Component, Path, PathBuf};

/// The file system as the guard sees it, so a test can count the calls that a
/// refused folder makes.
pub trait GuardFileSystem {
    fn current_folder(&self) -> PathBuf;
    /// The real path of `path` when something exists there, with every link
    /// followed; `None` when nothing exists.
    fn real_path_if_present(&self, path: &Path) -> Option<PathBuf>;
    fn holds_file(&self, folder: &Path) -> bool;
    fn create_folder(&self, folder: &Path) -> io::Result<()>;
}

/// The one reason a folder or an account is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    IsDefaultFolder,
    InsideDefaultFolder,
    HoldsDefaultFolder,
    AlreadyHoldsFile,
    KeyringAccountOfAnotherOffice,
}

pub struct RealFileSystem;

impl GuardFileSystem for RealFileSystem {
    fn current_folder(&self) -> PathBuf {
        std::env::current_dir().expect("a current folder")
    }

    fn real_path_if_present(&self, path: &Path) -> Option<PathBuf> {
        std::fs::symlink_metadata(path).ok()?;
        std::fs::canonicalize(path).ok()
    }

    fn holds_file(&self, folder: &Path) -> bool {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return false;
        };
        entries.flatten().any(|entry| {
            let path = entry.path();
            !path.is_dir() || self.holds_file(&path)
        })
    }

    fn create_folder(&self, folder: &Path) -> io::Result<()> {
        std::fs::create_dir_all(folder)
    }
}

/// The folder as one comparable path: absolute, with `.` and `..` applied
/// after each link before it is followed, and, on Windows, in lower case.
pub fn resolve(files: &dyn GuardFileSystem, folder: &Path) -> PathBuf {
    let absolute = if folder.is_absolute() {
        folder.to_path_buf()
    } else {
        files.current_folder().join(folder)
    };
    let mut resolved = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::Prefix(_) | Component::RootDir => resolved.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            Component::Normal(name) => {
                resolved.push(name);
                if let Some(real) = files.real_path_if_present(&resolved) {
                    resolved = real;
                }
            }
        }
    }
    if cfg!(windows) {
        PathBuf::from(resolved.to_string_lossy().to_lowercase())
    } else {
        resolved
    }
}

/// The folder in its resolved form, or the reason it is refused: it is one of
/// the default data folders, lies inside one, holds one (it is any folder
/// above it), or already holds a file.
pub fn check(
    files: &dyn GuardFileSystem,
    default_folders: &[PathBuf],
    folder: &Path,
) -> Result<PathBuf, Refusal> {
    let candidate = resolve(files, folder);
    for default_folder in default_folders {
        let default = resolve(files, default_folder);
        if candidate == default {
            return Err(Refusal::IsDefaultFolder);
        }
        if candidate.starts_with(&default) {
            return Err(Refusal::InsideDefaultFolder);
        }
        if default.starts_with(&candidate) {
            return Err(Refusal::HoldsDefaultFolder);
        }
    }
    if files.holds_file(&candidate) {
        return Err(Refusal::AlreadyHoldsFile);
    }
    Ok(candidate)
}

/// Checks the folder, then makes it. Nothing is made for a refused folder.
pub fn prepare_folder(
    files: &dyn GuardFileSystem,
    default_folders: &[PathBuf],
    folder: &Path,
) -> Result<PathBuf, Refusal> {
    let checked = check(files, default_folders, folder)?;
    files
        .create_folder(&checked)
        .expect("the scratch folder can be made");
    Ok(checked)
}

/// Refuses a keyring account that is not the one built from the scratch
/// office's own id, so no test reads, writes, or removes the entry of another
/// office.
pub fn check_keyring_account(account: &str, own_office_id: &str) -> Result<(), Refusal> {
    if account == secret_infrastructure::account_for(own_office_id) {
        Ok(())
    } else {
        Err(Refusal::KeyringAccountOfAnotherOffice)
    }
}
