// SPDX-License-Identifier: AGPL-3.0-or-later

//! The folder in which a `claude` session finds the call helper by a plain
//! name (0113/FR-002). It stands first on the `PATH` of the session, because
//! the person can allow the name for good: a program of the same name in an
//! earlier folder would then run without a question. It holds that one name
//! only, so it hides no other program.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::{env, fs, io, iter};

use crate::bootstrap::ServerLog;
#[cfg(windows)]
use crate::confine::installed_program::same_contents;

/// The name by which a session runs the call helper.
pub const HELPER_NAME: &str = "office-harnessd";

const PATH_VARIABLE: &str = "PATH";

/// The call folder of this server.
pub struct CallFolder {
    folder: PathBuf,
    /// The program of the running server, to which the name leads.
    program: PathBuf,
    log: ServerLog,
    /// Whether the folder was right when it was last made or checked. While
    /// it is not, the briefings name the variable (0113/FR-001).
    is_ready: Mutex<bool>,
}

impl CallFolder {
    /// The folder at `folder`, made right at once.
    #[must_use]
    pub fn open(folder: PathBuf, program: PathBuf, log: ServerLog) -> Self {
        let call_folder = Self {
            folder,
            program,
            log,
            is_ready: Mutex::new(false),
        };
        call_folder.make_right();
        call_folder
    }

    #[must_use]
    pub fn is_ready(&self) -> bool {
        *self.is_ready.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Puts the folder in front of the `PATH` of a session. A session that is
    /// not hidden can change the folder, so it is made right again first. A
    /// folder that cannot be made changes no `PATH`.
    pub fn put_on_path(&self, environment: &mut [(String, String)]) {
        if self.make_right() {
            put_first_on_path(environment, &self.folder);
        }
    }

    fn make_right(&self) -> bool {
        let mut is_ready = self.is_ready.lock().unwrap_or_else(PoisonError::into_inner);
        let made = make_folder(&self.folder, &self.program);
        if let Err(error) = &made {
            self.log
                .error(&format!("the call folder cannot be made: {error}"));
        }
        *is_ready = made.is_ok();
        *is_ready
    }
}

/// Leaves a folder that is right as it is, so a session that calls the office
/// now finds the name at every moment.
fn make_folder(folder: &Path, program: &Path) -> io::Result<()> {
    if !program.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("{} is gone", program.display()),
        ));
    }
    if !can_stand_in_path(folder) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} cannot stand in a PATH", folder.display()),
        ));
    }
    if leads_only_to(folder, program) {
        return Ok(());
    }
    if is_own_folder(folder) && is_entry_for(program, &entry_of(folder)) {
        return remove_other_entries(folder);
    }
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    private_fs::create_private_dir_all(folder)?;
    make_entry(program, &entry_of(folder))
}

/// Leaves the right entry in place: Windows does not remove the file of a
/// running program.
fn remove_other_entries(folder: &Path) -> io::Result<()> {
    let right_entry = entry_of(folder);
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.path() == right_entry {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn is_own_folder(folder: &Path) -> bool {
    fs::symlink_metadata(folder).is_ok_and(|metadata| metadata.is_dir())
}

/// Whether `folder` is a folder of its own that holds the one entry for
/// `program` and nothing else.
fn leads_only_to(folder: &Path, program: &Path) -> bool {
    let holds_one_entry = fs::read_dir(folder).is_ok_and(|entries| entries.count() == 1);
    is_own_folder(folder) && holds_one_entry && is_entry_for(program, &entry_of(folder))
}

fn entry_of(folder: &Path) -> PathBuf {
    folder.join(format!("{HELPER_NAME}{}", env::consts::EXE_SUFFIX))
}

#[cfg(unix)]
fn make_entry(program: &Path, entry: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(program, entry)
}

/// Windows lets only some users make a symbolic link, and a hard link stays
/// on one volume.
#[cfg(windows)]
fn make_entry(program: &Path, entry: &Path) -> io::Result<()> {
    fs::hard_link(program, entry).or_else(|_| fs::copy(program, entry).map(|_| ()))
}

#[cfg(unix)]
fn is_entry_for(program: &Path, entry: &Path) -> bool {
    fs::read_link(entry).is_ok_and(|target| target == program)
}

#[cfg(windows)]
fn is_entry_for(program: &Path, entry: &Path) -> bool {
    same_contents(program, entry)
}

/// Whether a `PATH` can hold `folder`: its name has no separator of the `PATH`,
/// for example a `:` on Linux, and is valid text.
fn can_stand_in_path(folder: &Path) -> bool {
    folder.to_str().is_some() && env::join_paths([folder]).is_ok()
}

fn put_first_on_path(environment: &mut [(String, String)], folder: &Path) {
    let is_path = |name: &str| {
        name == PATH_VARIABLE || cfg!(windows) && name.eq_ignore_ascii_case(PATH_VARIABLE)
    };
    let Some((_, path)) = environment.iter_mut().find(|(name, _)| is_path(name)) else {
        return;
    };
    let folders = iter::once(folder.to_owned()).chain(env::split_paths(path));
    if let Some(joined) = env::join_paths(folders)
        .ok()
        .and_then(|joined| joined.into_string().ok())
    {
        *path = joined;
    }
}

#[cfg(test)]
#[path = "call_folder.tests.rs"]
mod tests;
