// SPDX-License-Identifier: AGPL-3.0-or-later

//! Files and folders that only the owner can read: mode 0600/0700 on Unix and
//! a protected access list on Windows. It also holds the checked opens that
//! read files beneath a root; those use unsafe code on both systems, in
//! `unix_beneath` and `windows_beneath`, and each block says why it is sound.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

#[cfg(any(windows, test))]
mod windows_access_list;

#[cfg(unix)]
mod unix_beneath;
#[cfg(unix)]
mod unix_mode;
#[cfg(unix)]
use unix_beneath as beneath_platform;
#[cfg(unix)]
use unix_mode as platform;
#[cfg(windows)]
mod windows_beneath;
#[cfg(windows)]
use windows_access_list as platform;
#[cfg(windows)]
use windows_beneath as beneath_platform;

/// Sign-in and account file names of the CLI. A file whose final name starts
/// with one of these is never opened by `open_regular_bounded`, however a link
/// reached it. Compared without regard to ASCII case.
const REFUSED_NAME_PREFIXES: &[&str] = &[".credentials", ".claude.json"];

/// Who a file is, whatever path reached it: device and inode on Unix, volume
/// serial number and file index on Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileIdentity {
    device: u64,
    index: u64,
}

/// Why a checked open did not give a file. `NotFound` means a component does
/// not exist (yet); every other kind means a check failed. No kind carries a
/// path or file content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeneathRefusal {
    /// The root or a component does not exist.
    NotFound,
    /// A component is empty, `.`, `..`, or holds a separator, a colon, or a NUL
    /// byte.
    InvalidComponent,
    /// The root is not the folder that was pinned.
    RootChanged,
    /// A link stands in place of a component.
    Link,
    /// A folder is expected and something else is there, or the reverse.
    WrongKind,
    /// The target is not a regular file (a FIFO, a device, a folder).
    NotRegular,
    /// The file has a second hard link.
    HardLinked,
    /// The file is larger than the caller allows.
    TooLarge,
    /// The identity of the file is in the refused list.
    RefusedIdentity,
    /// The final name is a sign-in or account file name.
    RefusedName,
    /// The final path or name of the opened file cannot be found, or is not
    /// the path that was asked for.
    FinalPathUnverified,
    /// Any other failure of the system call.
    Io(io::ErrorKind),
}

impl fmt::Display for BeneathRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::NotFound => "the location does not exist",
            Self::InvalidComponent => "a path component is not allowed",
            Self::RootChanged => "the root is not the pinned folder",
            Self::Link => "a link stands in place of a component",
            Self::WrongKind => "a component is not of the expected kind",
            Self::NotRegular => "the target is not a regular file",
            Self::HardLinked => "the file has more than one hard link",
            Self::TooLarge => "the file is larger than allowed",
            Self::RefusedIdentity => "the file is one that is never read",
            Self::RefusedName => "the file name is one that is never read",
            Self::FinalPathUnverified => "the final path of the file could not be verified",
            Self::Io(kind) => return write!(formatter, "the open failed: {kind}"),
        };
        formatter.write_str(text)
    }
}

impl std::error::Error for BeneathRefusal {}

/// A file that passed every check, plus what the caller needs to keep: its
/// identity and the identity of the folder it was opened beneath.
#[derive(Debug)]
pub struct OpenedFile {
    pub file: File,
    pub identity: FileIdentity,
    /// The identity of the root folder for `open_beneath`, to pin on the first
    /// success. `None` for `open_regular_bounded`, which has no root.
    pub root_identity: Option<FileIdentity>,
    /// The size of the file when it was checked.
    pub len: u64,
    max_bytes: u64,
    /// Folder handles that Windows keeps open so no folder on the path can be
    /// renamed or swapped until the read ends.
    #[cfg(windows)]
    _held_folders: Vec<File>,
}

impl OpenedFile {
    /// Reads from `position` up to the end of the file or `max_bytes`,
    /// whichever comes first, so a file that grows after the check cannot
    /// give more than the caller allowed.
    ///
    /// # Errors
    /// Returns the I/O error of the seek or the read.
    pub fn read_bounded(&mut self, position: u64) -> io::Result<Vec<u8>> {
        self.file.seek(SeekFrom::Start(position))?;
        let mut bytes = Vec::new();
        (&mut self.file)
            .take(self.max_bytes)
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

/// Opens `<root>/<components...>` for reading, refusing any link, FIFO,
/// device, folder, or hard-linked file in the way, and every check holds
/// before a byte is read. `max_bytes` is the most one `read_bounded` returns;
/// it does not refuse a larger file. With `expected_root` set, a root of
/// another identity is refused before anything below it is opened.
///
/// # Errors
/// `BeneathRefusal::NotFound` when the root or a component is missing; any
/// other refusal means a check failed.
pub fn open_beneath(
    root: &Path,
    expected_root: Option<FileIdentity>,
    components: &[&str],
    max_bytes: u64,
) -> Result<OpenedFile, BeneathRefusal> {
    validate_components(components)?;
    beneath_platform::open_beneath(root, expected_root, components, max_bytes)
}

/// Lists the plain folders directly below the root, with the identity of the
/// root. `.`, `..`, links, files, FIFOs, and names that are not text are
/// left out, and so are names that `open_beneath` would refuse as components.
///
/// # Errors
/// As `open_beneath`.
pub fn list_folders_beneath(
    root: &Path,
    expected_root: Option<FileIdentity>,
) -> Result<(Vec<String>, FileIdentity), BeneathRefusal> {
    beneath_platform::list_folders_beneath(root, expected_root)
}

/// Opens a user or managed file that may be reached by a link: a link is
/// followed, and a target that is not a regular file is skipped without being
/// opened. On the opened file it checks regular, one hard link, at most
/// `max_bytes`, an identity not in `refused`, and a final name that does not
/// start with a sign-in or account file name. A final name that cannot be
/// found is a refusal. `max_bytes` is also the most `read_bounded` returns.
///
/// # Errors
/// `BeneathRefusal::NotFound` when the file is missing; any other refusal
/// means a check failed.
pub fn open_regular_bounded(
    path: &Path,
    max_bytes: u64,
    refused: &[FileIdentity],
) -> Result<OpenedFile, BeneathRefusal> {
    beneath_platform::open_regular_bounded(path, max_bytes, refused)
}

/// The identity of the file at `path`, taken without reading it, so the
/// caller can list sign-in files for `open_regular_bounded` to refuse.
///
/// # Errors
/// `BeneathRefusal::NotFound` when the file is missing.
pub fn file_identity(path: &Path) -> Result<FileIdentity, BeneathRefusal> {
    beneath_platform::file_identity(path)
}

/// One plain name: no separator, no NUL, and no `:`, which would name a
/// drive-relative path or an alternate data stream on Windows.
fn is_allowed_component(component: &str) -> bool {
    !component.is_empty()
        && component != "."
        && component != ".."
        && !component.contains(['/', '\\', '\0', ':'])
}

fn validate_components(components: &[&str]) -> Result<(), BeneathRefusal> {
    if !components.is_empty() && components.iter().all(|part| is_allowed_component(part)) {
        Ok(())
    } else {
        Err(BeneathRefusal::InvalidComponent)
    }
}

/// `NotFound` stays its own refusal so a caller can retry later; every other
/// kind of failure is a refusal.
fn io_refusal(error: &io::Error) -> BeneathRefusal {
    match error.kind() {
        io::ErrorKind::NotFound => BeneathRefusal::NotFound,
        kind => BeneathRefusal::Io(kind),
    }
}

/// The one final-name check of both systems. A final path that is unknown
/// or has no name is a refusal.
fn require_allowed_final_name(final_path: Option<PathBuf>) -> Result<(), BeneathRefusal> {
    let final_path = final_path.ok_or(BeneathRefusal::FinalPathUnverified)?;
    let name = final_path
        .file_name()
        .ok_or(BeneathRefusal::FinalPathUnverified)?;
    if is_refused_final_name(name) {
        return Err(BeneathRefusal::RefusedName);
    }
    Ok(())
}

fn is_refused_final_name(name: &std::ffi::OsStr) -> bool {
    let name = name.to_string_lossy();
    REFUSED_NAME_PREFIXES.iter().any(|prefix| {
        name.get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    })
}

/// Creates the folder and its missing parents, and makes the folder itself
/// owner-only even when it already existed with wider access.
///
/// # Errors
/// Returns the I/O error of the folder creation or of the access change.
pub fn create_private_dir_all(folder: &Path) -> io::Result<()> {
    platform::create_dir_all_private(folder)?;
    platform::restrict_folder(folder)
}

/// Opens the file with the given options, creating it when missing, and makes
/// it owner-only even when it already existed with wider access.
///
/// # Errors
/// Returns the I/O error of the open or of the access change.
pub fn open_private_file(path: &Path, options: &mut OpenOptions) -> io::Result<File> {
    options.create(true);
    platform::apply_creation_mode(options);
    let file = options.open(path)?;
    platform::restrict_file(path)?;
    Ok(file)
}

/// Replaces the file with `contents` in one step: the bytes go to an
/// owner-only sibling file that then takes the place of `path`, so a reader
/// sees the old file or the new one, never a partial one.
///
/// # Errors
/// Returns the I/O error of the write, of the rename, or of the folder sync.
pub fn replace_private_file(path: &Path, contents: &[u8]) -> io::Result<()> {
    let sibling = sibling_path(path);
    let mut file = open_private_file(&sibling, OpenOptions::new().write(true).truncate(true))?;
    file.write_all(contents)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&sibling, path)?;
    sync_parent_folder(path)
}

/// Writes the folder entry of the rename to disk, so that after a crash the
/// new file cannot roll back to the old one.
#[cfg(unix)]
fn sync_parent_folder(path: &Path) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    File::open(parent)?.sync_all()
}

/// Windows has no folder sync; `MoveFileExW` with write-through is not used
/// because `fs::rename` does not offer it.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)]
fn sync_parent_folder(_path: &Path) -> io::Result<()> {
    Ok(())
}

fn sibling_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".new");
    PathBuf::from(name)
}

#[cfg(test)]
#[path = "lib.tests.rs"]
mod tests;

#[cfg(test)]
#[path = "beneath.tests.rs"]
mod beneath_tests;

#[cfg(test)]
#[cfg(unix)]
#[path = "beneath_unix.tests.rs"]
mod beneath_unix_tests;
