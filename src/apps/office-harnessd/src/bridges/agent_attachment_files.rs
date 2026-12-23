// SPDX-License-Identifier: AGPL-3.0-or-later

//! The file steps of the attachment requests of an agent (0090/D13). The
//! agent names a path in its working folder, and the office reads or writes
//! only inside that folder:
//!
//! - `open_agent_file` reads the file that a path names. The path is resolved
//!   once, to find the parts of it under the working folder. Then the working
//!   folder is opened as a handle and every part is opened relative to the
//!   one before it, never following a link, so no path name is looked up
//!   again after the working folder handle is open. It refuses a path that
//!   leaves the working folder, a file that is not a regular file (a named
//!   pipe answers at once, with no open), and a file that was swapped.
//! - `WorkingFolder` makes the copy of an attachment in the folder
//!   `.office-attachments` of the working folder, never over a file that is
//!   there, and never through a link.
//!
//! Neither reaches into the data folder of the office, which may lie under
//! the working folder (`DataFolderGuard`).
//!
//! Every refusal reason is fixed text. It never holds the path, which may
//! hold a secret value that the office must not keep.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use board_presentation::{AgentFile, CopyFile, CopyFolder};
use private_fs::agent_path::followed_inside;

use super::agent_named_path::may_open_agent_path;
use super::office_data_folder::DataFolderGuard;

/// The one folder of the working folder where the office writes.
pub const COPY_FOLDER_NAME: &str = ".office-attachments";

const NOT_IN_WORKING_FOLDER: &str =
    "the path is not a file in the working folder; give a path inside the working folder";
const IN_DATA_FOLDER: &str = "the path is in the data folder of the office";
const NOT_REGULAR_FILE: &str = "the path is not a regular file";
const FILE_CHANGED: &str = "the file changed while it was opened";
const FILE_NOT_OPENED: &str = "the file could not be opened safely";
const WORKING_FOLDER_UNSAFE: &str = "the working folder could not be opened safely";
const COPY_FOLDER_UNSAFE: &str = "the copy folder is not a plain folder";
const COPY_EXISTS: &str = "a file of that name is already in the copy folder";
const COPY_NOT_MADE: &str = "the copy file could not be made";
const COPY_NAME_UNSAFE: &str = "the name of the copy is not one file name";

/// Opens the file that `path` names under `working_folder` and hands it over
/// as an attachment source. `clean_name` turns the last part of the path into
/// the name to keep (the host removes secret values there).
///
/// # Errors
/// The reason that the path was refused, in words that hold no path.
pub fn open_agent_file(
    working_folder: &Path,
    guard: &DataFolderGuard,
    path: &str,
    clean_name: &dyn Fn(&str) -> String,
) -> Result<AgentFile, String> {
    let steps = OpenSteps {
        after_check: &|| {},
        after_stat: &|| {},
    };
    open_agent_file_between(working_folder, guard, path, clean_name, &steps)
}

/// The steps that the tests put into the open: one right after the path was
/// resolved, and one after the last part was checked and before it is opened.
struct OpenSteps<'a> {
    after_check: &'a dyn Fn(),
    after_stat: &'a dyn Fn(),
}

/// `open_agent_file` with steps where the tests swap a part of the path.
fn open_agent_file_between(
    working_folder: &Path,
    guard: &DataFolderGuard,
    path: &str,
    clean_name: &dyn Fn(&str) -> String,
    steps: &OpenSteps,
) -> Result<AgentFile, String> {
    let checked = checked_path(working_folder, guard, path)?;
    (steps.after_check)();
    let (file, size) =
        platform::open_regular_file(&checked.working, &checked.relative, guard, steps)?;
    Ok(AgentFile {
        name: clean_name(&checked.last_part),
        size,
        reader: Box::new(file),
    })
}

/// A path that was resolved once: the canonical working folder, the parts of
/// the file under it (no link and no `..` at the time of the check), and the
/// last part of the path as the agent wrote it.
struct CheckedPath {
    working: PathBuf,
    relative: PathBuf,
    last_part: String,
}

/// A path that does not exist and a path outside the folder get the same
/// refusal, so the answer says nothing about files outside. A path that the
/// office must not open is refused first, because `canonicalize` opens it and
/// what its links lead to.
fn checked_path(
    working_folder: &Path,
    guard: &DataFolderGuard,
    path: &str,
) -> Result<CheckedPath, String> {
    if !may_open_agent_path(path) {
        return Err(NOT_IN_WORKING_FOLDER.to_owned());
    }
    let working = fs::canonicalize(working_folder).map_err(|_| WORKING_FOLDER_UNSAFE.to_owned())?;
    let requested = Path::new(path);
    let followed = followed_inside(&working, working_folder, &working.join(requested))
        .ok_or_else(|| NOT_IN_WORKING_FOLDER.to_owned())?;
    let canonical =
        fs::canonicalize(&followed).map_err(|_| refusal_of_missing(&working, guard, &followed))?;
    let relative = canonical
        .strip_prefix(&working)
        .map_err(|_| NOT_IN_WORKING_FOLDER.to_owned())?
        .to_path_buf();
    let last_part = relative
        .file_name()
        .map(|name| {
            requested
                .file_name()
                .unwrap_or(name)
                .to_string_lossy()
                .into_owned()
        })
        .ok_or_else(|| NOT_REGULAR_FILE.to_owned())?;
    Ok(CheckedPath {
        working,
        relative,
        last_part,
    })
}

/// The refusal of a path that leads to no file. In the data folder it is the
/// refusal of a file that is there, so the answer does not tell them apart.
fn refusal_of_missing(working: &Path, guard: &DataFolderGuard, path: &Path) -> String {
    let is_closed = folder_toward(path)
        .is_some_and(|folder| folder.starts_with(working) && !guard.admits(&folder, working));
    if is_closed {
        IN_DATA_FOLDER.to_owned()
    } else {
        NOT_IN_WORKING_FOLDER.to_owned()
    }
}

/// More links than the systems follow in one path.
const MAX_DANGLING_LINKS: usize = 40;

/// The last folder that the system reaches on the way of `path`, also through
/// a link that leads to nothing.
fn folder_toward(path: &Path) -> Option<PathBuf> {
    let mut path = path.to_path_buf();
    for _ in 0..MAX_DANGLING_LINKS {
        let existing = path.ancestors().find(|above| above.is_dir())?;
        let folder = fs::canonicalize(existing).ok()?;
        let mut rest = path.strip_prefix(existing).ok()?.components();
        let Some(next) = rest.next() else {
            return Some(folder);
        };
        // On Windows the links are replaced already, and following one that
        // was swapped in since could contact another computer.
        let Some(target) = fs::read_link(folder.join(next))
            .ok()
            .filter(|_| !cfg!(windows))
        else {
            return Some(folder);
        };
        path = folder.join(target).join(rest.as_path());
    }
    None
}

/// The working folder of an agent, where copies are made.
pub struct WorkingFolder {
    path: PathBuf,
    guard: DataFolderGuard,
}

impl WorkingFolder {
    #[must_use]
    pub const fn new(path: PathBuf, guard: DataFolderGuard) -> Self {
        Self { path, guard }
    }
}

impl CopyFolder for WorkingFolder {
    fn create_copy(&self, file_name: &str) -> Result<Box<dyn CopyFile>, String> {
        create_copy_between(&self.path, &self.guard, file_name, &|| {})
            .map(|copy| Box::new(copy) as Box<dyn CopyFile>)
    }
}

/// `create_copy` with a step after the working folder is open, which the
/// tests use to swap a part of the path.
fn create_copy_between(
    working_folder: &Path,
    guard: &DataFolderGuard,
    file_name: &str,
    between_open_and_create: &dyn Fn(),
) -> Result<FolderCopy, String> {
    if file_name.contains(['/', '\\', '\0']) {
        return Err(COPY_NAME_UNSAFE.to_owned());
    }
    let working = fs::canonicalize(working_folder).map_err(|_| WORKING_FOLDER_UNSAFE.to_owned())?;
    let made =
        platform::create_in_copy_folder(&working, guard, file_name, between_open_and_create)?;
    Ok(FolderCopy {
        file: made.file,
        path: working.join(COPY_FOLDER_NAME).join(file_name),
        file_name: file_name.to_owned(),
        held: made.held,
    })
}

/// A copy that is being written, and the handles that keep the folders on its
/// way in place until the copy is closed.
struct FolderCopy {
    file: File,
    path: PathBuf,
    file_name: String,
    held: platform::Held,
}

impl Write for FolderCopy {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.file.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl CopyFile for FolderCopy {
    fn path(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    fn discard(self: Box<Self>) {
        let Self {
            file,
            path,
            file_name,
            held,
        } = *self;
        drop(file);
        held.remove_copy(&file_name, &path);
    }
}

/// What a platform made: the open copy and the handles to hold.
struct MadeCopy {
    file: File,
    held: platform::Held,
}

/// Unix: the paths are checked, then every open is made against a folder
/// handle with `O_NOFOLLOW`, so a swap of a path part cannot move a write out
/// of the working folder.
#[cfg(unix)]
mod platform {
    use std::fs::{self, File, OpenOptions};
    use std::os::fd::{AsRawFd, RawFd};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::path::Path;

    use nix::errno::Errno;
    use nix::fcntl::{AtFlags, OFlag, openat};
    use nix::sys::stat::{Mode, SFlag, fstat, fstatat, mkdirat};
    use nix::unistd::{UnlinkatFlags, close, unlinkat};

    use super::{
        COPY_EXISTS, COPY_FOLDER_NAME, COPY_FOLDER_UNSAFE, COPY_NOT_MADE, DataFolderGuard,
        FILE_CHANGED, FILE_NOT_OPENED, IN_DATA_FOLDER, MadeCopy, NOT_IN_WORKING_FOLDER,
        NOT_REGULAR_FILE, OpenSteps, WORKING_FOLDER_UNSAFE,
    };

    /// 0700.
    const COPY_FOLDER_MODE: Mode = Mode::S_IRWXU;
    /// 0600.
    const COPY_FILE_MODE: Mode = Mode::S_IRUSR.union(Mode::S_IWUSR);
    /// A handle of an open file reached by its number, which is how a file
    /// that `openat` made becomes a `File` without unsafe code.
    #[cfg(target_os = "linux")]
    const OPEN_FILE_FOLDER: &str = "/proc/self/fd";
    #[cfg(not(target_os = "linux"))]
    const OPEN_FILE_FOLDER: &str = "/dev/fd";

    /// A folder handle from `openat`, closed when it goes.
    struct FolderHandle(RawFd);

    impl Drop for FolderHandle {
        fn drop(&mut self) {
            let _ = close(self.0);
        }
    }

    /// The handles of the working folder and the copy folder.
    pub(super) struct Held {
        _working_folder: File,
        copy_folder: FolderHandle,
    }

    impl Held {
        pub(super) fn remove_copy(&self, file_name: &str, _path: &Path) {
            let _ = unlinkat(
                Some(self.copy_folder.0),
                file_name,
                UnlinkatFlags::NoRemoveDir,
            );
        }
    }

    /// Opens the working folder, then each part of `relative` against the
    /// folder before it with `O_NOFOLLOW`, so a link put in the place of a
    /// part after the check is refused and no step looks a path name up
    /// again. The last part is checked as a regular file by `fstatat`
    /// without following a link, so a named pipe or a device is refused with
    /// no open. The open does not wait, and the open file must be the file
    /// that was checked.
    pub(super) fn open_regular_file(
        working: &Path,
        relative: &Path,
        guard: &DataFolderGuard,
        steps: &OpenSteps,
    ) -> Result<(File, u64), String> {
        let working_folder = open_working_folder(working)?;
        let mut parts: Vec<&std::ffi::OsStr> = relative.iter().collect();
        let last = parts.pop().ok_or_else(|| NOT_REGULAR_FILE.to_owned())?;
        // Each folder handle stays open until the file is open.
        let mut held: Vec<FolderHandle> = Vec::new();
        let mut folder_fd = working_folder.as_raw_fd();
        for part in parts {
            let next = FolderHandle(
                openat(
                    Some(folder_fd),
                    part,
                    OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
                    Mode::empty(),
                )
                .map_err(|_| FILE_NOT_OPENED.to_owned())?,
            );
            folder_fd = next.0;
            held.push(next);
        }
        // Before the last part is looked at, so the answer tells nothing
        // about it.
        if !guard.admits_open(folder_fd, working_folder.as_raw_fd()) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        let checked = fstatat(Some(folder_fd), last, AtFlags::AT_SYMLINK_NOFOLLOW)
            .map_err(|_| NOT_IN_WORKING_FOLDER.to_owned())?;
        if !is_regular(checked.st_mode) {
            return Err(NOT_REGULAR_FILE.to_owned());
        }
        (steps.after_stat)();
        let opened_fd = FolderHandle(
            openat(
                Some(folder_fd),
                last,
                OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| FILE_NOT_OPENED.to_owned())?,
        );
        let opened = fstat(opened_fd.0).map_err(|_| FILE_NOT_OPENED.to_owned())?;
        if !is_regular(opened.st_mode)
            || opened.st_dev != checked.st_dev
            || opened.st_ino != checked.st_ino
        {
            return Err(FILE_CHANGED.to_owned());
        }
        // Again with the file open: its folder may have moved since.
        if !guard.admits_open(folder_fd, working_folder.as_raw_fd()) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        let file =
            reopen_by_number(opened_fd.0, false).ok_or_else(|| FILE_NOT_OPENED.to_owned())?;
        let size = file
            .metadata()
            .map_err(|_| FILE_NOT_OPENED.to_owned())?
            .len();
        Ok((file, size))
    }

    fn is_regular(mode: nix::libc::mode_t) -> bool {
        SFlag::from_bits_truncate(mode & SFlag::S_IFMT.bits()) == SFlag::S_IFREG
    }

    /// A `File` for an open descriptor, made without unsafe code by opening
    /// the descriptor's own entry in the process folder; it is the same file.
    fn reopen_by_number(descriptor: RawFd, is_write: bool) -> Option<File> {
        OpenOptions::new()
            .read(!is_write)
            .write(is_write)
            .open(format!("{OPEN_FILE_FOLDER}/{descriptor}"))
            .ok()
    }

    pub(super) fn create_in_copy_folder(
        working: &Path,
        guard: &DataFolderGuard,
        file_name: &str,
        between_open_and_create: &dyn Fn(),
    ) -> Result<MadeCopy, String> {
        let working_folder = open_working_folder(working)?;
        between_open_and_create();
        let working_fd = working_folder.as_raw_fd();
        // Before the copy folder is made, so nothing is written in the data
        // folder.
        if !guard.admits_open(working_fd, working_fd) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        match mkdirat(Some(working_fd), COPY_FOLDER_NAME, COPY_FOLDER_MODE) {
            Ok(()) | Err(Errno::EEXIST) => {}
            Err(_) => return Err(COPY_FOLDER_UNSAFE.to_owned()),
        }
        let copy_folder = FolderHandle(
            openat(
                Some(working_fd),
                COPY_FOLDER_NAME,
                OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| COPY_FOLDER_UNSAFE.to_owned())?,
        );
        if !guard.admits_open(copy_folder.0, working_fd) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        let file = create_file(&copy_folder, file_name)?;
        Ok(MadeCopy {
            file,
            held: Held {
                _working_folder: working_folder,
                copy_folder,
            },
        })
    }

    /// The working folder as a handle that is not a link, and is the folder
    /// that the path named a moment ago.
    fn open_working_folder(working: &Path) -> Result<File, String> {
        let checked = fs::metadata(working).map_err(|_| WORKING_FOLDER_UNSAFE.to_owned())?;
        let handle = OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_DIRECTORY | nix::libc::O_NOFOLLOW)
            .open(working)
            .map_err(|_| WORKING_FOLDER_UNSAFE.to_owned())?;
        let opened = handle
            .metadata()
            .map_err(|_| WORKING_FOLDER_UNSAFE.to_owned())?;
        if !opened.is_dir() || opened.dev() != checked.dev() || opened.ino() != checked.ino() {
            return Err(WORKING_FOLDER_UNSAFE.to_owned());
        }
        Ok(handle)
    }

    /// Makes the file with `O_EXCL` against the copy folder handle, so a file
    /// or a link of that name is refused, and writes through a second open of
    /// the same file by its handle number.
    fn create_file(copy_folder: &FolderHandle, file_name: &str) -> Result<File, String> {
        let made = FolderHandle(
            openat(
                Some(copy_folder.0),
                file_name,
                OFlag::O_WRONLY
                    | OFlag::O_CREAT
                    | OFlag::O_EXCL
                    | OFlag::O_NOFOLLOW
                    | OFlag::O_CLOEXEC,
                COPY_FILE_MODE,
            )
            .map_err(|error| match error {
                Errno::EEXIST => COPY_EXISTS.to_owned(),
                _ => COPY_NOT_MADE.to_owned(),
            })?,
        );
        let file = reopen_by_number(made.0, true).ok_or_else(|| COPY_NOT_MADE.to_owned());
        if file.is_err() {
            let _ = unlinkat(Some(copy_folder.0), file_name, UnlinkatFlags::NoRemoveDir);
        }
        file
    }
}

/// Windows: std has no device and inode compare and no `openat`, so every
/// open refuses a reparse point (a link or a junction opens as itself, and its
/// attributes say so), and the folders on the way of a copy are held open with
/// a share mode that lets no one rename, remove, or replace them.
#[cfg(windows)]
mod platform {
    use std::fs::{self, File, OpenOptions};
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::path::Path;

    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE,
    };

    use super::{
        COPY_EXISTS, COPY_FOLDER_NAME, COPY_FOLDER_UNSAFE, COPY_NAME_UNSAFE, COPY_NOT_MADE,
        DataFolderGuard, FILE_CHANGED, FILE_NOT_OPENED, IN_DATA_FOLDER, MadeCopy, NOT_REGULAR_FILE,
        OpenSteps, WORKING_FOLDER_UNSAFE,
    };

    /// The open working folder and copy folder.
    pub(super) struct Held {
        _working_folder: File,
        _copy_folder: File,
    }

    impl Held {
        pub(super) fn remove_copy(&self, _file_name: &str, path: &Path) {
            let _ = fs::remove_file(path);
        }
    }

    /// The working folder and each part of `relative` are opened in turn with
    /// `open_folder` (no reparse point, a share mode without delete), and
    /// every handle stays open until the file is open, so no part can be
    /// renamed, removed, or replaced by a link on the way. The last part must
    /// be a regular file that is no reparse point, opened with a share mode
    /// that lets others read and nothing else. Windows has no `openat`, so a
    /// part is still opened by its path name; the held handles are what keep
    /// the names from changing.
    pub(super) fn open_regular_file(
        working: &Path,
        relative: &Path,
        guard: &DataFolderGuard,
        steps: &OpenSteps,
    ) -> Result<(File, u64), String> {
        let mut held = vec![open_folder(working, WORKING_FOLDER_UNSAFE)?];
        let mut path = working.to_path_buf();
        let mut parts: Vec<&std::ffi::OsStr> = relative.iter().collect();
        let last = parts.pop().ok_or_else(|| NOT_REGULAR_FILE.to_owned())?;
        for part in parts {
            path.push(part);
            held.push(open_folder(&path, FILE_NOT_OPENED)?);
        }
        // The held folders keep every name in place.
        if !guard.admits(&path, working) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        path.push(last);
        (steps.after_stat)();
        let file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path)
            .map_err(|_| FILE_NOT_OPENED.to_owned())?;
        let opened = file.metadata().map_err(|_| FILE_NOT_OPENED.to_owned())?;
        let attributes = opened.file_attributes();
        if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(FILE_CHANGED.to_owned());
        }
        if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 || !opened.is_file() {
            return Err(NOT_REGULAR_FILE.to_owned());
        }
        drop(held);
        Ok((file, opened.len()))
    }

    pub(super) fn create_in_copy_folder(
        working: &Path,
        guard: &DataFolderGuard,
        file_name: &str,
        between_open_and_create: &dyn Fn(),
    ) -> Result<MadeCopy, String> {
        // A colon would name a stream of a file, not a file.
        if file_name.contains(':') {
            return Err(COPY_NAME_UNSAFE.to_owned());
        }
        let working_folder = open_folder(working, WORKING_FOLDER_UNSAFE)?;
        between_open_and_create();
        if !guard.admits(working, working) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        let copy_path = working.join(COPY_FOLDER_NAME);
        match fs::create_dir(&copy_path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return Err(COPY_FOLDER_UNSAFE.to_owned()),
        }
        let copy_folder = open_folder(&copy_path, COPY_FOLDER_UNSAFE)?;
        if !guard.admits(&copy_path, working) {
            return Err(IN_DATA_FOLDER.to_owned());
        }
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(copy_path.join(file_name))
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    COPY_EXISTS.to_owned()
                } else {
                    COPY_NOT_MADE.to_owned()
                }
            })?;
        Ok(MadeCopy {
            file,
            held: Held {
                _working_folder: working_folder,
                _copy_folder: copy_folder,
            },
        })
    }

    /// A folder handle that is no reparse point, held with a share mode
    /// without delete, so it cannot be renamed or removed while it is open.
    fn open_folder(path: &Path, refusal: &str) -> Result<File, String> {
        let handle = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(|_| refusal.to_owned())?;
        let attributes = handle
            .metadata()
            .map_err(|_| refusal.to_owned())?
            .file_attributes();
        if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || attributes & FILE_ATTRIBUTE_DIRECTORY == 0
        {
            return Err(refusal.to_owned());
        }
        Ok(handle)
    }
}

#[cfg(test)]
#[path = "agent_attachment_files.tests.rs"]
mod tests;
