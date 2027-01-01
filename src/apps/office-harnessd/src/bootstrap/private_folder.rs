// SPDX-License-Identifier: AGPL-3.0-or-later

//! The folders that the data folder keeps for the server: the private folder
//! that agents must not read (0080/FR-001), and those that sessions read.

#[cfg(unix)]
use std::fs;
use std::io;
use std::path::Path;

use private_fs::create_private_dir_all;

use super::StartupError;
use crate::config::{Config, Layout};

/// Creates the data folder, the private folder (for the private layout),
/// `hooks/`, `instructions/`, and `bin/`.
///
/// # Errors
/// `DataFolder` when a folder cannot be created, or when `private` exists but
/// is a link, belongs to another user, or has a mode other than 0700.
pub fn prepare_folders(config: &Config) -> Result<(), StartupError> {
    create_private_dir_all(&config.data_folder)?;
    if config.layout == Layout::Private {
        prepare_private_folder(&config.private_folder_path())?;
    }
    for folder in [
        config.hooks_folder_path(),
        config.instructions_folder_path(),
        config.bin_folder_path(),
    ] {
        create_private_dir_all(&folder)?;
    }
    Ok(())
}

#[cfg(unix)]
pub(super) fn prepare_private_folder(folder: &Path) -> io::Result<()> {
    open_private_folder(folder)?;
    Ok(())
}

/// Creates the private folder when it is missing and opens it. The checks run
/// on the open handle, which does not follow a final link, so a swap after
/// the check changes nothing they vouched for.
///
/// # Errors
/// The folder cannot be created or opened, or it is a link, belongs to
/// another user, or has a mode other than 0700.
#[cfg(unix)]
pub fn open_private_folder(folder: &Path) -> io::Result<fs::File> {
    match fs::symlink_metadata(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => create_private_dir_all(folder)?,
        Err(error) => return Err(error),
        Ok(_) => {}
    }
    refuse_unsafe_folder(folder)
}

#[cfg(unix)]
fn refuse_unsafe_folder(folder: &Path) -> io::Result<fs::File> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

    const PRIVATE_MODE: u32 = 0o700;
    const MODE_BITS: u32 = 0o7777;

    let handle = fs::OpenOptions::new()
        .read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_DIRECTORY)
        .open(folder)
        .map_err(|error| refusal(folder, &format!("it is not a plain folder ({error})")))?;
    let metadata = handle.metadata()?;
    if metadata.uid() != nix::unistd::geteuid().as_raw() {
        return Err(refusal(folder, "it belongs to another user"));
    }
    if metadata.mode() & MODE_BITS != PRIVATE_MODE {
        return Err(refusal(folder, "its mode is not 0700"));
    }
    Ok(handle)
}

#[cfg(unix)]
fn refusal(folder: &Path, reason: &str) -> io::Error {
    io::Error::other(format!(
        "the private folder {} cannot be used: {reason}",
        folder.display()
    ))
}

#[cfg(not(unix))]
pub(super) fn prepare_private_folder(folder: &Path) -> io::Result<()> {
    if folder.is_symlink() {
        return Err(io::Error::other(format!(
            "the private folder {} cannot be used: it is a link",
            folder.display()
        )));
    }
    create_private_dir_all(folder)
}

#[cfg(all(test, unix))]
#[path = "private_folder.tests.rs"]
mod tests;
