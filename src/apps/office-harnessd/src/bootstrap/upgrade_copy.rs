// SPDX-License-Identifier: AGPL-3.0-or-later

//! The copies that the server makes of the office before an upgrade
//! (0122/FR-003). A copy is a `.partial` file while it is written, a `.try.db`
//! file until its upgrade finished, and a `.db` file after that. Files of any
//! other name are the person's, and the server leaves them alone.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use kernel::Timestamp;
use private_fs::{create_new_private_file, sync_parent_folder};
use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, ErrorCode, OpenFlags};

use super::migrations::stored_version;
use super::private_folder::prepare_private_folder;
use super::{Ledger, ServerLog};
use crate::config::{Config, Layout};

/// Inside the private folder.
pub const UPGRADE_COPIES_FOLDER: &str = "upgrade-copies";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const BEFORE: &str = "-before-";
const FINISHED_SUFFIX: &str = ".db";
const TRY_SUFFIX: &str = ".try.db";
const PARTIAL_SUFFIX: &str = ".partial";
/// The files that `SQLite` can leave beside a `.partial` when the process ends.
const PARTIAL_SIDE_SUFFIXES: [&str; 3] = [".partial-journal", ".partial-wal", ".partial-shm"];
const TIME_FORMAT: &str = "%Y%m%dT%H%M%SZ";
/// The form of `TIME_FORMAT`, where `0` stands for any digit.
const TIME_SHAPE: &[u8] = b"00000000T000000Z";
/// The copy of the last finished upgrade and the one before it.
const KEPT_FINISHED_COPIES: usize = 2;
/// A damaged database can give a long list; its first lines say enough.
const REPORTED_FAULTS: usize = 3;
/// More tries within one second are refused, because the name is taken.
const MOST_COPIES_OF_ONE_SECOND: u32 = 1_000;
const ALL_PAGES: i32 = -1;
const DAMAGED: &str = "the database is damaged";

/// Where the copies go, and the time that the next one carries.
#[derive(Debug)]
pub struct CopyPlace {
    folder: PathBuf,
    /// False while the private files could not move: agents can read the old
    /// place (0080/FR-004).
    is_private: bool,
    time: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CopyKind {
    Partial,
    Try,
    Finished,
}

/// A file that the server made in the folder of the copies.
#[derive(Debug)]
struct CopyFile {
    path: PathBuf,
    kind: CopyKind,
    /// The time, and the number of the copy within that second.
    made: (String, u32),
}

impl CopyPlace {
    #[must_use]
    pub fn of(config: &Config, now: Timestamp) -> Self {
        let time = jiff::Timestamp::from_millisecond(now.as_unix_millis())
            .unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        Self {
            folder: config.private_folder_path().join(UPGRADE_COPIES_FOLDER),
            is_private: config.layout == Layout::Private,
            time: time.strftime(TIME_FORMAT).to_string(),
        }
    }

    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Saves one complete copy of the database and checks it. Copies of
    /// earlier tries that failed go after that.
    ///
    /// # Errors
    /// The reason why there is no checked copy, as text for the log. No
    /// unfinished copy stays.
    pub(super) fn save(
        &self,
        office: &Connection,
        ledgers: &[Ledger],
        log: &ServerLog,
    ) -> Result<PathBuf, String> {
        if !self.is_private {
            return Err(
                "the private files could not move into the private folder, and a copy beside \
                 server.json could be read by agents"
                    .to_owned(),
            );
        }
        self.prepare_folder().map_err(|error| error.to_string())?;
        let stem = self.free_stem();
        let partial = self.folder.join(format!("{stem}{PARTIAL_SUFFIX}"));
        let copy = self.folder.join(format!("{stem}{TRY_SUFFIX}"));
        let saved = write_copy(office, &partial)
            .and_then(|()| check_copy(office, &partial, ledgers))
            .and_then(|()| {
                put_in_place(&partial, &copy).map_err(|error| describe("the copy", &error))
            });
        if let Err(reason) = saved {
            return Err(match self.remove_partials() {
                Ok(()) => reason,
                Err(error) => format!("{reason}; the unfinished copy is still there: {error}"),
            });
        }
        self.settle_earlier_tries(office, ledgers, &copy, log);
        Ok(copy)
    }

    /// Marks the copy of a finished upgrade, and removes the finished copies
    /// that are too old. A failure goes to the log only: the office is
    /// upgraded, and the next upgrade tries again. Returns where the copy is.
    pub(super) fn finish(&self, copy: &Path, log: &ServerLog) -> PathBuf {
        let kept = match mark_finished(copy) {
            Ok(finished) => finished,
            Err(error) => {
                log.error(&format!(
                    "the copy {} could not get its final name: {error}",
                    copy.display()
                ));
                copy.to_path_buf()
            }
        };
        if let Err(error) = self.remove_old_copies(&kept) {
            log.error(&format!("an old copy could not be removed: {error}"));
        }
        kept
    }

    /// A copy that an ended process left unfinished goes first: the new one
    /// may need its room.
    fn prepare_folder(&self) -> io::Result<()> {
        prepare_private_folder(&self.folder)?;
        self.remove_partials()
    }

    fn remove_partials(&self) -> io::Result<()> {
        for file in self.files_of(CopyKind::Partial)? {
            fs::remove_file(file.path)?;
        }
        Ok(())
    }

    fn free_stem(&self) -> String {
        let is_free = |stem: &String| {
            [TRY_SUFFIX, FINISHED_SUFFIX, PARTIAL_SUFFIX]
                .iter()
                .all(|suffix| {
                    self.folder
                        .join(format!("{stem}{suffix}"))
                        .symlink_metadata()
                        .is_err()
                })
        };
        let first = format!("{}{BEFORE}{VERSION}", self.time);
        if is_free(&first) {
            return first;
        }
        (2..=MOST_COPIES_OF_ONE_SECOND)
            .map(|number| format!("{}-{number}{BEFORE}{VERSION}", self.time))
            .find(is_free)
            .unwrap_or(first)
    }

    /// The process can end between the last change and the final name of the
    /// copy, so the content decides: a copy that has the versions of the
    /// office belongs to an upgrade that changed nothing.
    fn settle_earlier_tries(
        &self,
        office: &Connection,
        ledgers: &[Ledger],
        newest: &Path,
        log: &ServerLog,
    ) {
        let settled = self.files_of(CopyKind::Try).and_then(|files| {
            for file in files.iter().filter(|file| file.path != newest) {
                if has_versions_of(office, &file.path, ledgers) {
                    fs::remove_file(&file.path)?;
                } else {
                    mark_finished(&file.path)?;
                }
            }
            Ok(())
        });
        if let Err(error) = settled {
            log.error(&format!(
                "the copy of an earlier upgrade could not be settled: {error}"
            ));
        }
    }

    fn remove_old_copies(&self, kept: &Path) -> io::Result<()> {
        let mut others = self.files_of(CopyKind::Finished)?;
        others.retain(|file| file.path != kept);
        others.sort_by(|a, b| b.made.cmp(&a.made));
        for file in others.iter().skip(KEPT_FINISHED_COPIES - 1) {
            fs::remove_file(&file.path)?;
        }
        Ok(())
    }

    fn files_of(&self, kind: CopyKind) -> io::Result<Vec<CopyFile>> {
        let mut files = Vec::new();
        for entry in fs::read_dir(&self.folder)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            if let Some(file) = CopyFile::read(&entry.path())
                && file.kind == kind
            {
                files.push(file);
            }
        }
        Ok(files)
    }
}

impl CopyFile {
    /// None for a name that the server does not give.
    fn read(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        let (stem, kind) = PARTIAL_SIDE_SUFFIXES
            .iter()
            .chain(&[PARTIAL_SUFFIX])
            .find_map(|suffix| Some((name.strip_suffix(suffix)?, CopyKind::Partial)))
            .or_else(|| Some((name.strip_suffix(TRY_SUFFIX)?, CopyKind::Try)))
            .or_else(|| Some((name.strip_suffix(FINISHED_SUFFIX)?, CopyKind::Finished)))?;
        let (made, version) = stem.split_once(BEFORE)?;
        if !is_version(version) {
            return None;
        }
        let (time, number) = match made.split_once('-') {
            Some((time, number)) => (time, number.parse().ok()?),
            None => (made, 1),
        };
        is_time(time).then(|| Self {
            path: path.to_path_buf(),
            kind,
            made: (time.to_owned(), number),
        })
    }
}

fn is_time(text: &str) -> bool {
    text.len() == TIME_SHAPE.len()
        && text.bytes().zip(TIME_SHAPE).all(|(found, wanted)| {
            if *wanted == b'0' {
                found.is_ascii_digit()
            } else {
                found == *wanted
            }
        })
}

fn is_version(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_digit())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
}

/// Copies every page of the office, with what stands only in its write log,
/// into a new file that needs no other file.
fn write_copy(office: &Connection, target: &Path) -> Result<(), String> {
    create_new_private_file(target).map_err(|error| describe("the copy", &error))?;
    let failure = |error: rusqlite::Error| describe_database("writing the copy", &error);
    let mut copy = Connection::open(target).map_err(failure)?;
    let step = Backup::new(office, &mut copy)
        .and_then(|backup| backup.step(ALL_PAGES))
        .map_err(failure)?;
    if step != StepResult::Done {
        return Err("writing the copy: the database is in use by another program".to_owned());
    }
    let mode: String = copy
        .query_row("PRAGMA journal_mode = DELETE", [], |row| row.get(0))
        .map_err(failure)?;
    if mode != "delete" {
        return Err(format!("writing the copy: it stayed in the mode {mode}"));
    }
    copy.close().map_err(|(_, error)| failure(error))
}

/// Opens the copy on its own and compares it with the office. A damaged
/// database is refused too: an upgrade that reads a damaged index can lose
/// rows without a word.
fn check_copy(office: &Connection, copy: &Path, ledgers: &[Ledger]) -> Result<(), String> {
    let failure = |error: rusqlite::Error| describe_database("checking the copy", &error);
    let faults: Vec<String> = open_to_read(copy)
        .and_then(|connection| {
            connection
                .prepare("PRAGMA integrity_check")?
                .query_map([], |row| row.get(0))?
                .take(REPORTED_FAULTS)
                .collect()
        })
        .map_err(failure)?;
    if faults != ["ok"] {
        return Err(format!("{DAMAGED}: {}", faults.join("; ")));
    }
    if !has_versions_of(office, copy, ledgers) {
        return Err("checking the copy: it is not the same as the office".to_owned());
    }
    Ok(())
}

/// False also when the copy cannot be read.
fn has_versions_of(office: &Connection, copy: &Path, ledgers: &[Ledger]) -> bool {
    open_to_read(copy).is_ok_and(|copy| {
        ledgers.iter().all(|ledger| {
            match (
                stored_version(office, ledger.table),
                stored_version(&copy, ledger.table),
            ) {
                (Ok(office), Ok(copy)) => office == copy,
                _ => false,
            }
        })
    })
}

fn open_to_read(copy: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(
        copy,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}

fn put_in_place(partial: &Path, copy: &Path) -> io::Result<()> {
    fs::OpenOptions::new()
        .write(true)
        .open(partial)?
        .sync_all()?;
    fs::rename(partial, copy)?;
    sync_parent_folder(copy)
}

fn mark_finished(copy: &Path) -> io::Result<PathBuf> {
    let name = copy.file_name().unwrap_or_default().to_string_lossy();
    let stem = name.strip_suffix(TRY_SUFFIX).unwrap_or(&name);
    let finished = copy.with_file_name(format!("{stem}{FINISHED_SUFFIX}"));
    fs::rename(copy, &finished)?;
    sync_parent_folder(&finished)?;
    Ok(finished)
}

/// Heavy damage ends the check with an error, and not with a list of faults.
fn describe_database(what: &str, error: &rusqlite::Error) -> String {
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => describe(DAMAGED, error),
        _ => describe(what, error),
    }
}

fn describe(what: &str, error: &impl std::fmt::Display) -> String {
    format!("{what}: {error}")
}
