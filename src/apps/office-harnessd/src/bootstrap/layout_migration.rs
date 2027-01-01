// SPDX-License-Identifier: AGPL-3.0-or-later

//! The move of the private files from the old place, beside `server.json`,
//! into the private folder (0080/FR-004). It runs while the server holds the
//! single-server lock and before the log opens, and every file moves or every
//! file stays where it was.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use private_fs::replace_private_file;

use super::{StartupError, UPGRADE_COPIES_FOLDER};
use crate::config::{
    Config, DATABASE_FILE, DOCUMENTS_FOLDER, Layout, OUTPUT_FOLDER, PRIVATE_ENTRIES,
};

/// The note that stays in the old place after the move. It names the new
/// place and holds no value of a private file.
pub const MOVE_NOTE_FILE: &str = "MOVED-private-files.txt";
const MOVE_NOTE: &str = "The private files of this office (the token, the database, the \
store key, the log, and the session output) moved into the folder named private next to \
this file.\n";
const DATABASE_SIDE_SUFFIXES: [&str; 2] = ["-wal", "-shm"];
const UPDATE_SUFFIX: &str = ".new";
/// The copies of the server, and the two folders that the guide for a copy by
/// hand makes (0122). They never move.
const COPY_FOLDERS: [&str; 3] = [UPGRADE_COPIES_FOLDER, "before-update", "after-update"];

/// What the move did at this start.
#[derive(Debug, PartialEq, Eq)]
pub enum MoveOutcome {
    /// No private file was in the old place.
    NothingToMove,
    /// These entries moved into the private folder.
    Moved(Vec<&'static str>),
    /// The same, and the note file in the old place could not be written. The
    /// note only helps the person, so the start goes on.
    MovedWithoutNote {
        names: Vec<&'static str>,
        reason: String,
    },
    /// Every private file is in the old place again, and the office serves
    /// it from there; the text says why.
    NotFinished(String),
}

impl MoveOutcome {
    /// The layout that the server serves after this outcome.
    #[must_use]
    pub const fn layout(&self) -> Layout {
        match self {
            Self::NotFinished(_) => Layout::Legacy,
            Self::NothingToMove | Self::Moved(_) | Self::MovedWithoutNote { .. } => Layout::Private,
        }
    }
}

/// Moves every private file found in the old place into the private folder.
/// The caller holds the single-server lock.
///
/// # Errors
/// `PrivateFiles` when the files are in both places or cannot all go back
/// after a move that did not finish, and `DataFolder` when the private
/// folder is unsafe or a folder cannot be read; the server then refuses to
/// start rather than serve a split office.
pub fn move_private_files(config: &Config) -> Result<MoveOutcome, StartupError> {
    move_with(config, &Faults::default())
}

/// Failures that a test asks for at a given step.
#[derive(Debug, Default)]
struct Faults {
    stop_move_at: Option<usize>,
    stop_undo: bool,
    /// Leaves everything as it is before this step, as a crash does.
    crash_at: Option<usize>,
}

impl Faults {
    fn crash_before(&self, step: usize) -> Result<(), StartupError> {
        if self.crash_at == Some(step) {
            return Err(StartupError::PrivateFiles("a crash of the test".to_owned()));
        }
        Ok(())
    }
}

fn move_with(config: &Config, faults: &Faults) -> Result<MoveOutcome, StartupError> {
    let data_folder = fs::canonicalize(&config.data_folder)?;
    let old = Folder::open(&data_folder)?;
    let in_old: Vec<&'static str> = PRIVATE_ENTRIES
        .into_iter()
        .filter(|name| old.entry_kind(name).is_some())
        .collect();
    if in_old.is_empty() {
        return Ok(MoveOutcome::NothingToMove);
    }
    let private_path = Config::at(data_folder.clone()).private_folder_path();
    if let Err(error) = create_missing_private_folder(&private_path) {
        return Ok(MoveOutcome::NotFinished(format!(
            "the private folder cannot be made: {error}"
        )));
    }
    let new = Folder::open_private(&private_path)?;
    refuse_foreign_entries(&private_path)?;
    refuse_entries_in_both(&old, &new, &in_old)?;
    if let Err(reason) = prepare_sources(&old, &in_old) {
        return roll_back(&old, &new, reason, faults);
    }
    // The note goes in before the first move: a crash after the last one leaves
    // nothing in the old place, so a later start has no reason to write it.
    let note = replace_private_file(&data_folder.join(MOVE_NOTE_FILE), MOVE_NOTE.as_bytes());
    for (step, name) in in_old.iter().enumerate() {
        faults.crash_before(step)?;
        let moved = if faults.stop_move_at == Some(step) {
            Err(io::Error::other("the move was stopped"))
        } else {
            move_entry(&old, &new, name)
        };
        if let Err(error) = moved {
            return roll_back(&old, &new, format!("{name}: {error}"), faults);
        }
    }
    faults.crash_before(in_old.len())?;
    // Every entry is in the private folder now, also when an earlier start
    // moved the first ones and stopped. A note that could not be written does
    // not undo the move.
    Ok(match note {
        Ok(()) => MoveOutcome::Moved(in_old),
        Err(error) => MoveOutcome::MovedWithoutNote {
            names: in_old,
            reason: error.to_string(),
        },
    })
}

/// A data folder that cannot take a new folder is a move that cannot finish,
/// with nothing moved. A folder that exists is checked by `open_private`,
/// which refuses an unsafe one.
fn create_missing_private_folder(private_path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(private_path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            private_fs::create_private_dir_all(private_path)
        }
        _ => Ok(()),
    }
}

/// A name in both places has two versions, and only the person can tell
/// which one is the office's; nothing moves.
fn refuse_entries_in_both(
    old: &Folder,
    new: &Folder,
    in_old: &[&'static str],
) -> Result<(), StartupError> {
    let in_both: Vec<&str> = in_old
        .iter()
        .copied()
        .filter(|name| new.entry_kind(name).is_some())
        .collect();
    if in_both.is_empty() {
        return Ok(());
    }
    Err(StartupError::PrivateFiles(format!(
        "{} are both in {} and in {}; keep one of each and start again",
        in_both.join(", "),
        old.path.display(),
        new.path.display()
    )))
}

/// The private folder may hold only what the office puts there: a folder
/// with other entries was not made by the office.
fn refuse_foreign_entries(private_path: &Path) -> Result<(), StartupError> {
    for entry in fs::read_dir(private_path)? {
        let name = entry?.file_name();
        if !is_office_entry(&name) {
            return Err(StartupError::PrivateFiles(format!(
                "{} holds {}, which the office did not put there",
                private_path.display(),
                name.to_string_lossy()
            )));
        }
    }
    Ok(())
}

fn is_office_entry(name: &OsString) -> bool {
    let Some(name) = name.to_str() else {
        return false;
    };
    let base = name.strip_suffix(UPDATE_SUFFIX).unwrap_or(name);
    COPY_FOLDERS.contains(&name)
        || PRIVATE_ENTRIES.contains(&base)
        || DATABASE_SIDE_SUFFIXES
            .iter()
            .any(|suffix| base.strip_suffix(suffix) == Some(DATABASE_FILE))
}

/// Each source is of its own kind, and the database is one file with its
/// write log folded in.
fn prepare_sources(old: &Folder, in_old: &[&'static str]) -> Result<(), String> {
    for name in in_old {
        let found = old.entry_kind(name);
        if found != Some(expected_kind(name)) {
            return Err(format!(
                "{name} is not a plain {}",
                expected_kind(name).noun()
            ));
        }
    }
    if in_old.contains(&DATABASE_FILE) {
        fold_in_write_log(&old.path.join(DATABASE_FILE))?;
    }
    Ok(())
}

fn fold_in_write_log(database: &Path) -> Result<(), String> {
    let failure = |error: rusqlite::Error| format!("{DATABASE_FILE}: {error}");
    let connection = rusqlite::Connection::open(database).map_err(failure)?;
    connection
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .map_err(failure)?;
    connection.close().map_err(|(_, error)| failure(error))?;
    for suffix in DATABASE_SIDE_SUFFIXES {
        remove_empty_side_file(&side_file(database, suffix))?;
    }
    Ok(())
}

fn side_file(database: &Path, suffix: &str) -> PathBuf {
    let mut name = database.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn remove_empty_side_file(path: &Path) -> Result<(), String> {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if metadata.len() > 0 {
        return Err(format!(
            "{name} still holds data after the write log was folded in"
        ));
    }
    fs::remove_file(path).map_err(|error| format!("{name}: {error}"))
}

/// Moves one entry without replacing anything, writes both folder entries to
/// disk, and checks the kind of what arrived.
fn move_entry(old: &Folder, new: &Folder, name: &str) -> io::Result<()> {
    rename_no_replace(old, new, name)?;
    old.sync()?;
    new.sync()?;
    let expected = expected_kind(name);
    if new.entry_kind(name) == Some(expected) {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "it was not a plain {} after the move",
            expected.noun()
        )))
    }
}

/// Puts every private entry that is only in the private folder back in the
/// old place, so the office serves one whole layout: the old one.
fn roll_back(
    old: &Folder,
    new: &Folder,
    reason: String,
    faults: &Faults,
) -> Result<MoveOutcome, StartupError> {
    let mut stuck = Vec::new();
    for name in PRIVATE_ENTRIES.into_iter().rev() {
        let only_in_new = new.entry_kind(name).is_some() && old.entry_kind(name).is_none();
        if !only_in_new {
            continue;
        }
        if faults.stop_undo || move_back(old, new, name).is_err() {
            stuck.push(name);
        }
    }
    if stuck.is_empty() {
        // The files are in the old place, so the note would be wrong. One that
        // stays only misleads until the next start tries the move again.
        let _ = fs::remove_file(old.path.join(MOVE_NOTE_FILE));
        return Ok(MoveOutcome::NotFinished(reason));
    }
    Err(StartupError::PrivateFiles(format!(
        "the move did not finish ({reason}), and {} could not go back to {}; they are in {}",
        stuck.join(", "),
        old.path.display(),
        new.path.display()
    )))
}

fn move_back(old: &Folder, new: &Folder, name: &str) -> io::Result<()> {
    rename_no_replace(new, old, name)?;
    new.sync()?;
    old.sync()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    File,
    Folder,
    Other,
}

impl EntryKind {
    const fn noun(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Folder => "folder",
            Self::Other => "entry",
        }
    }
}

fn expected_kind(name: &str) -> EntryKind {
    if [OUTPUT_FOLDER, DOCUMENTS_FOLDER].contains(&name) {
        EntryKind::Folder
    } else {
        EntryKind::File
    }
}

/// A folder opened as a handle on Unix, so that every rename and check
/// names its entries relative to the folder that was checked.
#[derive(Debug)]
struct Folder {
    path: PathBuf,
    #[cfg(unix)]
    handle: fs::File,
}

#[cfg(unix)]
impl Folder {
    fn open(path: &Path) -> io::Result<Self> {
        use std::os::unix::fs::OpenOptionsExt;

        let handle = fs::OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_DIRECTORY)
            .open(path)?;
        Ok(Self {
            path: path.to_path_buf(),
            handle,
        })
    }

    fn open_private(path: &Path) -> io::Result<Self> {
        Ok(Self {
            path: path.to_path_buf(),
            handle: super::private_folder::open_private_folder(path)?,
        })
    }

    /// The kind of the entry itself, never of what a link names.
    fn entry_kind(&self, name: &str) -> Option<EntryKind> {
        use std::os::fd::AsRawFd;

        use nix::sys::stat::{SFlag, fstatat};

        let status = match fstatat(
            Some(self.handle.as_raw_fd()),
            name,
            nix::fcntl::AtFlags::AT_SYMLINK_NOFOLLOW,
        ) {
            Ok(status) => status,
            Err(nix::errno::Errno::ENOENT) => return None,
            Err(_) => return Some(EntryKind::Other),
        };
        let kind = SFlag::from_bits_truncate(status.st_mode & SFlag::S_IFMT.bits());
        Some(if kind == SFlag::S_IFREG {
            EntryKind::File
        } else if kind == SFlag::S_IFDIR {
            EntryKind::Folder
        } else {
            EntryKind::Other
        })
    }

    fn sync(&self) -> io::Result<()> {
        self.handle.sync_all()
    }
}

#[cfg(target_os = "linux")]
fn rename_no_replace(from: &Folder, to: &Folder, name: &str) -> io::Result<()> {
    use std::os::fd::AsRawFd;

    use nix::fcntl::{RenameFlags, renameat2};

    renameat2(
        Some(from.handle.as_raw_fd()),
        name,
        Some(to.handle.as_raw_fd()),
        name,
        RenameFlags::RENAME_NOREPLACE,
    )
    .map_err(io::Error::from)
}

/// The nearest to a rename that does not replace: a check, then the rename
/// between the two handles.
#[cfg(all(unix, not(target_os = "linux")))]
fn rename_no_replace(from: &Folder, to: &Folder, name: &str) -> io::Result<()> {
    use std::os::fd::AsRawFd;

    if to.entry_kind(name).is_some() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    nix::fcntl::renameat(
        Some(from.handle.as_raw_fd()),
        name,
        Some(to.handle.as_raw_fd()),
        name,
    )
    .map_err(io::Error::from)
}

#[cfg(not(unix))]
impl Folder {
    #[allow(
        clippy::unnecessary_wraps,
        reason = "the Unix version opens a handle, which can fail"
    )]
    fn open(path: &Path) -> io::Result<Self> {
        Ok(Self {
            path: path.to_path_buf(),
        })
    }

    fn open_private(path: &Path) -> io::Result<Self> {
        private_fs::create_private_dir_all(path)?;
        Self::open(path)
    }

    fn entry_kind(&self, name: &str) -> Option<EntryKind> {
        let file_type = fs::symlink_metadata(self.path.join(name)).ok()?.file_type();
        Some(if file_type.is_symlink() {
            EntryKind::Other
        } else if file_type.is_dir() {
            EntryKind::Folder
        } else if file_type.is_file() {
            EntryKind::File
        } else {
            EntryKind::Other
        })
    }

    #[allow(
        clippy::unnecessary_wraps,
        clippy::unused_self,
        reason = "Windows has no folder sync; the Unix version writes the folder to disk"
    )]
    fn sync(&self) -> io::Result<()> {
        Ok(())
    }
}

/// The nearest to a rename that does not replace: a check, then the rename.
#[cfg(not(unix))]
fn rename_no_replace(from: &Folder, to: &Folder, name: &str) -> io::Result<()> {
    if to.entry_kind(name).is_some() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(from.path.join(name), to.path.join(name))
}

#[cfg(test)]
#[path = "layout_migration.tests.rs"]
mod tests;
