// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

const FOLDER_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;
/// The group and other bits; a private file has none of them.
const SHARED_BITS: u32 = 0o077;
const NOT_PRIVATE: &str = "this folder cannot keep the file private";

pub fn create_dir_all_private(folder: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(FOLDER_MODE)
        .create(folder)
}

pub fn apply_creation_mode(options: &mut OpenOptions) {
    options.mode(FILE_MODE);
}

pub fn restrict_folder(folder: &Path) -> io::Result<()> {
    set_mode(folder, FOLDER_MODE)
}

pub fn restrict_file(path: &Path) -> io::Result<()> {
    set_mode(path, FILE_MODE)
}

/// `create_new` is `O_CREAT | O_EXCL`, which also refuses a final symlink.
/// The mode is read back from the handle, because a file system that ignores
/// modes (vfat, exFAT, a network share) creates the file wider than asked.
pub fn create_new_private_file(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(FILE_MODE)
        .open(path)?;
    let refusal = file
        .metadata()
        .and_then(|metadata| refuse_shared_mode(metadata.permissions().mode()));
    if let Err(error) = refusal {
        drop(file);
        // The file is this call's own, so removing it touches nothing else.
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(file)
}

fn refuse_shared_mode(mode: u32) -> io::Result<()> {
    if mode & SHARED_BITS == 0 {
        Ok(())
    } else {
        Err(io::Error::other(NOT_PRIVATE))
    }
}

fn set_mode(path: &Path, mode: u32) -> io::Result<()> {
    let current = fs::metadata(path)?.permissions().mode() & 0o777;
    if current == mode {
        return Ok(());
    }
    fs::set_permissions(path, Permissions::from_mode(mode))
}

#[cfg(test)]
#[path = "unix_mode.tests.rs"]
mod tests;
