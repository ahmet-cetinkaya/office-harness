// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tells whether `pi` still stores a session (0053 D6, FR-003, PB-2). It
//! looks where `pi` looks, in `pi`'s order, and only lists the session
//! folder, reads the settings key `sessionDir`, and reads the first line of
//! a stored session. It opens every file read-only and never creates,
//! changes, locks, or deletes anything.

use std::fs;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::{InstructionsStart, Presence, PresenceQuery};
use serde_json::Value;

use super::session_presence::{MAX_FIRST_LINE_BYTES, REASON_NO_HOME, REASON_TIMED_OUT};

const AGENT_DIR_OPTION: &str = "--agent-dir";
const SESSION_DIR_OPTION: &str = "--session-dir";
const END_OF_OPTIONS: &str = "--";
const AGENT_DIR_VARIABLE: &str = "PI_CODING_AGENT_DIR";
const SESSION_DIR_VARIABLE: &str = "PI_CODING_AGENT_SESSION_DIR";
const DEFAULT_AGENT_FOLDER: [&str; 2] = [".pi", "agent"];
const PROJECT_FOLDER: &str = ".pi";
const SETTINGS_FILE: &str = "settings.json";
const OWN_INSTRUCTIONS_FILE: &str = "APPEND_SYSTEM.md";
const SESSION_DIR_KEY: &str = "sessionDir";
const SESSIONS_FOLDER: &str = "sessions";
const SESSION_EXTENSION: &str = ".jsonl";
const HEADER_TYPE: &str = "session";
const FOLDER_NAME_EDGE: &str = "--";
const HOME_MARK: &str = "~";
const FILE_URL_PREFIX: &str = "file://";
const WINDOWS_SHELL_DRIVE_PREFIXES: [&str; 3] = ["/mnt/", "/cygdrive/", "/"];
const HOME_VARIABLES: [&str; 2] = ["HOME", "USERPROFILE"];
const WINDOWS_HOME_VARIABLES: [&str; 2] = ["USERPROFILE", "HOME"];
const REASON_UNSUPPORTED_FORM: &str = "the folder value has a form that the office does not read";
/// How long a start waits to learn whether the person has a file of added
/// instructions.
const OWN_INSTRUCTIONS_LIMIT: Duration = Duration::from_secs(2);
const MAX_SETTINGS_BYTES: u64 = 1024 * 1024;
const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

const REASON_NO_FOLDER: &str = "pi stores no session for this folder";
const REASON_WORKING_FOLDER_UNKNOWN: &str = "the working folder cannot be resolved";
const REASON_FIRST_LINE_UNREADABLE: &str = "the first line of a stored session cannot be read";

/// The time source of one check; a test hands in its own.
pub(super) type Now<'a> = &'a dyn Fn() -> Instant;

/// `Err` carries the reason that the check could not tell.
type Outcome<T> = Result<T, String>;

/// The query with its own copy of every value, so a thread can keep it.
pub(super) struct OwnedQuery {
    program: String,
    fixed_arguments: Vec<String>,
    flags: Vec<String>,
    cli_session_id: String,
    working_folder: PathBuf,
    environment: Vec<(String, String)>,
}

impl OwnedQuery {
    pub(super) fn of(query: &PresenceQuery<'_>) -> Self {
        Self {
            program: query.program.to_owned(),
            fixed_arguments: query.fixed_arguments.to_vec(),
            flags: query.flags.to_vec(),
            cli_session_id: query.cli_session_id.to_owned(),
            working_folder: query.working_folder.to_path_buf(),
            environment: query.environment.to_vec(),
        }
    }

    pub(super) fn as_query(&self) -> PresenceQuery<'_> {
        PresenceQuery {
            program: &self.program,
            fixed_arguments: &self.fixed_arguments,
            flags: &self.flags,
            cli_session_id: &self.cli_session_id,
            working_folder: &self.working_folder,
            environment: &self.environment,
        }
    }
}

/// The check, held to `deadline` even when one file operation blocks (a
/// named pipe behind a link in a cloned project, or a stale network mount):
/// the read-only work runs on its own thread, which is left to end by itself
/// when the time is up.
pub(super) fn check_within(query: &PresenceQuery<'_>, deadline: Instant) -> Presence {
    let owned = OwnedQuery::of(query);
    within(deadline, move || {
        check(&owned.as_query(), deadline, &Instant::now)
    })
    .unwrap_or_else(|| Presence::Unchecked(REASON_TIMED_OUT.to_owned()))
}

/// The answer of `job`, or `None` when it has none by `deadline` (or no
/// thread could start for it).
pub(super) fn within<T: Send + 'static>(
    deadline: Instant,
    job: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("cli-session-files".to_owned())
        .spawn(move || {
            // The receiver is gone after the deadline; nobody wants the answer.
            let _ = sender.send(job());
        })
        .ok()?;
    receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()
}

pub(super) fn check(query: &PresenceQuery<'_>, deadline: Instant, now: Now<'_>) -> Presence {
    match look_for_session(query, deadline, now) {
        Ok(presence) => presence,
        Err(reason) => Presence::Unchecked(reason),
    }
}

fn look_for_session(
    query: &PresenceQuery<'_>,
    deadline: Instant,
    now: Now<'_>,
) -> Outcome<Presence> {
    Ok(match find_session(query, deadline, now)? {
        Found::Stored(_) => Presence::Present,
        Found::NoFolder => Presence::Missing(REASON_NO_FOLDER.to_owned()),
        Found::NotStored => Presence::Missing(format!(
            "pi no longer stores session {} for this folder",
            query.cli_session_id
        )),
    })
}

/// Where the session is stored.
enum Found {
    Stored(PathBuf),
    /// The folder of the sessions does not exist.
    NoFolder,
    NotStored,
}

/// The file of the session, or `None` when `pi` stores none.
pub(super) fn session_file(
    query: &PresenceQuery<'_>,
    deadline: Instant,
) -> Outcome<Option<PathBuf>> {
    Ok(match find_session(query, deadline, &Instant::now)? {
        Found::Stored(file) => Some(file),
        Found::NoFolder | Found::NotStored => None,
    })
}

fn find_session(query: &PresenceQuery<'_>, deadline: Instant, now: Now<'_>) -> Outcome<Found> {
    let working_folder = physical_folder(query.working_folder)?;
    let arguments: Vec<&str> = query
        .fixed_arguments
        .iter()
        .chain(query.flags)
        .map(String::as_str)
        .collect();
    let places = Places {
        home: home_folder(query.environment),
        working_folder: &working_folder,
        environment: query.environment,
        arguments: &arguments,
    };
    let sessions = places.session_folder()?;
    let in_default_folder = places.default_session_folder().ok().as_ref() == Some(&sessions);
    let stored = match list_session_files(&sessions, deadline, now) {
        Ok(files) => files,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Found::NoFolder);
        }
        Err(error) => return Err(format!("{} cannot be listed: {error}", sessions.display())),
    };
    let wanted = StoredSession {
        id: query.cli_session_id,
        working_folder: if in_default_folder {
            None
        } else {
            Some(&working_folder)
        },
    };
    Ok(stored_file_of(&stored, &wanted, deadline, now)?.map_or(Found::NotStored, Found::Stored))
}

/// Whether the person has a file of added instructions for this start, in the
/// project or in `pi`'s own folder. `pi` reads it only when no option gives
/// such instructions, so an option of the office would switch it off. The file
/// of the project counts also when `pi` does not trust the project. A file
/// system that does not answer in time gives the reason, so it never holds up
/// the start.
pub(super) fn own_instructions_file(start: &InstructionsStart<'_>) -> Outcome<bool> {
    let working_folder = start.working_folder.to_path_buf();
    let arguments = start.arguments.to_vec();
    let environment = start.environment.to_vec();
    within(Instant::now() + OWN_INSTRUCTIONS_LIMIT, move || {
        has_own_instructions(&working_folder, &arguments, &environment)
    })
    .unwrap_or_else(|| Err(REASON_TIMED_OUT.to_owned()))
}

fn has_own_instructions(
    working_folder: &Path,
    arguments: &[String],
    environment: &[(String, String)],
) -> Outcome<bool> {
    let working_folder = physical_folder(working_folder)?;
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let places = Places {
        home: home_folder(environment),
        working_folder: &working_folder,
        environment,
        arguments: &arguments,
    };
    for folder in [working_folder.join(PROJECT_FOLDER), places.agent_folder()?] {
        let file = folder.join(OWN_INSTRUCTIONS_FILE);
        if file
            .try_exists()
            .map_err(|error| unreadable(&file, &error))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Where `pi` keeps its data for one launch.
struct Places<'a> {
    home: Option<PathBuf>,
    working_folder: &'a Path,
    environment: &'a [(String, String)],
    arguments: &'a [&'a str],
}

impl Places<'_> {
    /// Option, then variable, then the project's setting, then the person's
    /// setting, then the default folder (`pi` reads the project's setting
    /// whether or not the project is trusted).
    fn session_folder(&self) -> Outcome<PathBuf> {
        if let Some(value) = last_option_value(self.arguments, SESSION_DIR_OPTION) {
            return self.resolve(value);
        }
        if let Some(value) = variable_text(self.environment, SESSION_DIR_VARIABLE) {
            return self.resolve(value);
        }
        let project_settings = self.working_folder.join(PROJECT_FOLDER).join(SETTINGS_FILE);
        let setting = match session_dir_setting(&project_settings)? {
            SessionDirSetting::Unset => {
                session_dir_setting(&self.agent_folder()?.join(SETTINGS_FILE))?
            }
            set => set,
        };
        match setting {
            SessionDirSetting::Folder(value) => self.resolve(&value),
            SessionDirSetting::Unset | SessionDirSetting::UseDefault => {
                self.default_session_folder()
            }
        }
    }

    fn agent_folder(&self) -> Outcome<PathBuf> {
        if let Some(value) = last_option_value(self.arguments, AGENT_DIR_OPTION) {
            return self.resolve(value);
        }
        if let Some(value) = variable_text(self.environment, AGENT_DIR_VARIABLE) {
            return self.resolve(value);
        }
        let home = self
            .home
            .as_ref()
            .ok_or_else(|| REASON_NO_HOME.to_owned())?;
        Ok(DEFAULT_AGENT_FOLDER
            .iter()
            .fold(home.clone(), |folder, part| folder.join(part)))
    }

    fn default_session_folder(&self) -> Outcome<PathBuf> {
        Ok(self
            .agent_folder()?
            .join(SESSIONS_FOLDER)
            .join(default_folder_name(self.working_folder)))
    }

    fn resolve(&self, value: &str) -> Outcome<PathBuf> {
        normalize_path(value, self.home.as_deref(), self.working_folder)
    }
}

/// The working folder as `pi` sees it. On Unix `process.cwd()` is the
/// physical path, so links are resolved. On Windows node keeps the path as
/// the shell gave it (junctions, mapped drives, and 8.3 names stay, and no
/// `\\?\` prefix appears), so the path is only made absolute and
/// normalized.
#[cfg(not(windows))]
pub(super) fn physical_folder(folder: &Path) -> Outcome<PathBuf> {
    fs::canonicalize(folder).map_err(|error| format!("{REASON_WORKING_FOLDER_UNKNOWN}: {error}"))
}

#[cfg(windows)]
pub(super) fn physical_folder(folder: &Path) -> Outcome<PathBuf> {
    // `absolute` does not look at the disk, so a folder that is gone or is
    // not a folder is refused here, as `canonicalize` refuses it on Unix.
    let metadata = fs::metadata(folder)
        .map_err(|error| format!("{REASON_WORKING_FOLDER_UNKNOWN}: {error}"))?;
    if !metadata.is_dir() {
        return Err(format!("{REASON_WORKING_FOLDER_UNKNOWN}: not a folder"));
    }
    std::path::absolute(folder)
        .map(|absolute| absolute.components().collect())
        .map_err(|error| format!("{REASON_WORKING_FOLDER_UNKNOWN}: {error}"))
}

/// The home folder as node's `os.homedir()` reads it: `USERPROFILE` first on
/// Windows, `HOME` first elsewhere.
fn home_folder(environment: &[(String, String)]) -> Option<PathBuf> {
    let names = if cfg!(windows) {
        WINDOWS_HOME_VARIABLES
    } else {
        HOME_VARIABLES
    };
    names
        .iter()
        .find_map(|name| variable_text(environment, name))
        .map(PathBuf::from)
}

/// The value after the last occurrence of `option`, read as `pi` reads it:
/// two arguments, and nothing after `--`. The `option=value` form is not
/// read because pi refuses it ("Unknown option"), so such a command never
/// starts.
fn last_option_value<'a>(arguments: &[&'a str], option: &str) -> Option<&'a str> {
    let mut value = None;
    let mut remaining = arguments.iter();
    while let Some(argument) = remaining.next() {
        if *argument == END_OF_OPTIONS {
            break;
        }
        if *argument == option {
            value = remaining.next().copied().or(value);
        }
    }
    value
}

fn variable_text<'a>(environment: &'a [(String, String)], name: &str) -> Option<&'a str> {
    environment
        .iter()
        .find(|(key, value)| key == name && !value.is_empty())
        .map(|(_, value)| value.as_str())
}

/// `pi`'s `normalizePath`: `~` and `~/` (`~\` on Windows) start at the home
/// folder, and a result that is not absolute starts at the working folder.
/// A `file://` value (and, on Windows, a Git Bash, Cygwin, or WSL drive path)
/// is converted by `pi` in ways that the office does not repeat, so it gives
/// no answer, as does `~` with no home folder known.
pub(super) fn normalize_path(
    value: &str,
    home: Option<&Path>,
    working_folder: &Path,
) -> Outcome<PathBuf> {
    if cfg!(windows) && is_windows_shell_drive_path(value) {
        return Err(REASON_UNSUPPORTED_FORM.to_owned());
    }
    let expanded = match home_remainder(value) {
        Some(rest) => {
            let home = home.ok_or_else(|| REASON_NO_HOME.to_owned())?;
            if rest.is_empty() {
                home.to_path_buf()
            } else {
                home.join(rest)
            }
        }
        None if value.starts_with(FILE_URL_PREFIX) => {
            return Err(REASON_UNSUPPORTED_FORM.to_owned());
        }
        None => PathBuf::from(value),
    };
    Ok(if expanded.is_absolute() {
        expanded
    } else {
        working_folder.join(expanded)
    })
}

/// `/c/x`, `/mnt/c/x`, and `/cygdrive/c/x`, which `pi` turns into `C:\x` on
/// Windows.
fn is_windows_shell_drive_path(value: &str) -> bool {
    if !value.starts_with('/') || value.starts_with("//") || value.contains('\\') {
        return false;
    }
    WINDOWS_SHELL_DRIVE_PREFIXES.iter().any(|prefix| {
        let Some(rest) = value.strip_prefix(prefix) else {
            return false;
        };
        let mut characters = rest.chars();
        characters
            .next()
            .is_some_and(|letter| letter.is_ascii_alphabetic())
            && matches!(characters.next(), None | Some('/'))
    })
}

/// What follows the home mark of `value`; `None` when `value` does not start
/// at the home folder.
fn home_remainder(value: &str) -> Option<&str> {
    let rest = value.strip_prefix(HOME_MARK)?;
    if rest.is_empty() {
        return Some(rest);
    }
    let after_slash = rest.strip_prefix('/');
    if cfg!(windows) {
        after_slash.or_else(|| rest.strip_prefix('\\'))
    } else {
        after_slash
    }
}

/// `--<working folder>--` with one leading `/` or `\` removed and every `/`,
/// `\`, and `:` replaced by `-` (`pi`'s `getDefaultSessionDirPath`).
pub(super) fn default_folder_name(working_folder: &Path) -> String {
    let text = working_folder.to_string_lossy();
    let without_root = text.strip_prefix(['/', '\\']).unwrap_or(&text);
    let encoded = without_root.replace(['/', '\\', ':'], "-");
    format!("{FOLDER_NAME_EDGE}{encoded}{FOLDER_NAME_EDGE}")
}

/// What a settings file says about `sessionDir`. A key that is present with
/// `null` or an empty text overrides the person's file and means `pi`'s
/// default folder, as `pi` merges the files.
#[derive(Debug, PartialEq, Eq)]
enum SessionDirSetting {
    Unset,
    UseDefault,
    Folder(String),
}

/// The `sessionDir` of a settings file, read as `pi` reads it: a UTF-8 byte
/// order mark is dropped and an empty file sets nothing. A missing file sets
/// nothing; a file that cannot be read or parsed, or is not a regular file
/// (a named pipe could block the read), is a reason not to tell.
fn session_dir_setting(file: &Path) -> Outcome<SessionDirSetting> {
    // `metadata` follows links, as `pi` does when it opens the file.
    match fs::metadata(file) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(format!("{} is not a regular file", file.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(SessionDirSetting::Unset);
        }
        Err(error) => return Err(unreadable(file, &error)),
    }
    let mut bytes = Vec::new();
    fs::File::open(file)
        .and_then(|opened| opened.take(MAX_SETTINGS_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| unreadable(file, &error))?;
    if bytes.len() as u64 > MAX_SETTINGS_BYTES {
        return Err(format!("{} is too large to read", file.display()));
    }
    let content = bytes.strip_prefix(UTF8_BOM).unwrap_or(&bytes);
    if content.is_empty() {
        return Ok(SessionDirSetting::Unset);
    }
    let settings: Value =
        serde_json::from_slice(content).map_err(|error| unreadable(file, &error))?;
    match settings.get(SESSION_DIR_KEY) {
        None => Ok(SessionDirSetting::Unset),
        Some(Value::Null) => Ok(SessionDirSetting::UseDefault),
        Some(Value::String(text)) if text.is_empty() => Ok(SessionDirSetting::UseDefault),
        Some(Value::String(text)) => Ok(SessionDirSetting::Folder(text.clone())),
        Some(_) => Err(format!(
            "{} has a sessionDir that is not text",
            file.display()
        )),
    }
}

fn unreadable(file: &Path, error: &dyn std::fmt::Display) -> String {
    format!("{} cannot be read: {error}", file.display())
}

/// The `*.jsonl` files of the folder, those named `..._<id>.jsonl` placed
/// first by `stored_file_of`.
fn list_session_files(folder: &Path, deadline: Instant, now: Now<'_>) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        if now() >= deadline {
            return Err(io::Error::new(io::ErrorKind::TimedOut, REASON_TIMED_OUT));
        }
        let entry = entry?;
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if is_file
            && entry
                .file_name()
                .to_string_lossy()
                .ends_with(SESSION_EXTENSION)
        {
            files.push(entry.path());
        }
    }
    Ok(files)
}

/// The session to find: its id, and the working folder that its header must
/// name when the folder is not the default one of the working folder.
struct StoredSession<'a> {
    id: &'a str,
    working_folder: Option<&'a Path>,
}

/// The stored session that matches. No match and a first line that could
/// not be read is a reason not to tell.
fn stored_file_of(
    files: &[PathBuf],
    wanted: &StoredSession<'_>,
    deadline: Instant,
    now: Now<'_>,
) -> Outcome<Option<PathBuf>> {
    let id_suffix = format!("_{}{SESSION_EXTENSION}", wanted.id);
    let named_for_id = |file: &&PathBuf| {
        file.file_name()
            .is_some_and(|name| name.to_string_lossy().ends_with(&id_suffix))
    };
    let (likely, others): (Vec<&PathBuf>, Vec<&PathBuf>) = files.iter().partition(named_for_id);
    let mut first_line_unreadable = false;
    for file in likely.into_iter().chain(others) {
        if now() >= deadline {
            return Err(REASON_TIMED_OUT.to_owned());
        }
        match read_header(file) {
            Ok(Some(header)) if header.is_of(wanted) => return Ok(Some(file.clone())),
            Ok(_) => {}
            Err(_) => first_line_unreadable = true,
        }
    }
    if first_line_unreadable {
        return Err(REASON_FIRST_LINE_UNREADABLE.to_owned());
    }
    Ok(None)
}

struct Header {
    id: String,
    cwd: Option<String>,
}

impl Header {
    fn is_of(&self, wanted: &StoredSession<'_>) -> bool {
        if self.id != wanted.id {
            return false;
        }
        match (wanted.working_folder, &self.cwd) {
            (None, _) => true,
            (Some(folder), Some(cwd)) => same_folder(cwd, folder, cfg!(windows)),
            (Some(_), None) => false,
        }
    }
}

/// The header of a stored session: the first line only, at most 1 MiB. A
/// first line that is not a session header gives `None`.
fn read_header(file: &Path) -> io::Result<Option<Header>> {
    let mut line = Vec::new();
    let mut reader = BufReader::new(fs::File::open(file)?.take(MAX_FIRST_LINE_BYTES));
    reader.read_until(b'\n', &mut line)?;
    if line.len() as u64 >= MAX_FIRST_LINE_BYTES && !line.ends_with(b"\n") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "first line too long",
        ));
    }
    let Ok(value) = serde_json::from_slice::<Value>(&line) else {
        return Ok(None);
    };
    if value.get("type").and_then(Value::as_str) != Some(HEADER_TYPE) {
        return Ok(None);
    }
    let text_of = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned);
    Ok(text_of("id").map(|id| Header {
        id,
        cwd: text_of("cwd"),
    }))
}

/// Whether the header's folder is the working folder; Windows folds case.
pub(super) fn same_folder(header_cwd: &str, working_folder: &Path, fold_case: bool) -> bool {
    if fold_case {
        let folded = |text: &str| PathBuf::from(text.to_lowercase());
        folded(header_cwd) == folded(&working_folder.to_string_lossy())
    } else {
        Path::new(header_cwd) == working_folder
    }
}

#[cfg(test)]
#[path = "pi_sessions.tests.rs"]
mod tests;
