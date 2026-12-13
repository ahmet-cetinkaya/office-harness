// SPDX-License-Identifier: AGPL-3.0-or-later

//! Which status line the office adds to the settings file of a `claude`
//! session (0054 D6). The settings files of the CLI are read only, through the
//! checked opens of `private-fs`, and only their `statusLine` entry is kept:
//! no other field, no parse error text, and no path ever leaves this file.

use std::fs;
use std::path::{Path, PathBuf};

use private_fs::{
    BeneathRefusal, FileIdentity, OpenedFile, file_identity, open_beneath, open_regular_bounded,
};
use serde_json::{Map, Number, Value};
use usage_domain::NoReading;

/// The most of one settings file that the office reads.
const MAX_SETTINGS_BYTES: u64 = 1024 * 1024;

const UTF8_BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

const STATUS_LINE_KEY: &str = "statusLine";
const SETTINGS_FILE: &str = "settings.json";
const LOCAL_SETTINGS_FILE: &str = "settings.local.json";
const PROJECT_SETTINGS_FOLDER: &str = ".claude";

/// The sign-in and account files of the CLI whose identities are never read,
/// however a link reaches them.
const SIGN_IN_FILE: &str = ".credentials.json";
const ACCOUNT_FILE: &str = ".claude.json";
const DEFAULT_CONFIG_FOLDER: &str = ".claude";

const MANAGED_FILE: &str = "managed-settings.json";
const MANAGED_DROP_IN_FOLDER: &str = "managed-settings.d";
const MANAGED_DROP_IN_EXTENSION: &str = "json";
/// A folder of drop-in files is read up to this many files.
const MAX_MANAGED_DROP_INS: usize = 64;

#[cfg(windows)]
const MANAGED_FOLDER: &str = r"C:\Program Files\ClaudeCode";
#[cfg(target_os = "macos")]
const MANAGED_FOLDER: &str = "/Library/Application Support/ClaudeCode";
#[cfg(not(any(windows, target_os = "macos")))]
const MANAGED_FOLDER: &str = "/etc/claude-code";
/// A Windows Subsystem for Linux session also reads the Windows managed
/// folder (research C10); the variable names such a session.
const WSL_MANAGED_FOLDER: &str = "/mnt/c/Program Files/ClaudeCode";
const WSL_VARIABLE: &str = "WSL_DISTRO_NAME";
/// The longest command of the person that the office takes over: its
/// base64url form and the helper path stay below the 128 KiB that Linux
/// allows one argument of `sh -c`. A longer one stays the person's own line.
const MAX_PERSON_COMMAND_BYTES: usize = 64 * 1024;

const OPTION_PADDING: &str = "padding";
const OPTION_REFRESH_INTERVAL: &str = "refreshInterval";
const OPTION_HIDE_VIM_MODE_INDICATOR: &str = "hideVimModeIndicator";
const MIN_REFRESH_INTERVAL_SECONDS: f64 = 1.0;

/// The systems where the office adds a status line (0054 OD-14). A system
/// joins the list only with the evidence of a hands-on run on it.
#[must_use]
pub const fn status_line_on_this_system() -> bool {
    cfg!(target_os = "linux")
}

/// What the office does about the status line of one session.
#[derive(Debug, Clone, PartialEq)]
pub enum StatusLineOutcome {
    /// The office adds none; the reason is the session's context reason for
    /// its life.
    Withheld(NoReading),
    /// The person's user file has a form the office does not know, so it adds
    /// none and the CLI shows the person's own line by itself (OD-7).
    LeftToPerson,
    /// The office adds its helper as the status line.
    Add(PersonStatusLine),
}

impl StatusLineOutcome {
    /// Why the session's context share has no reading, when it has none from
    /// the start.
    #[must_use]
    pub const fn reason(&self) -> Option<NoReading> {
        match self {
            Self::Withheld(reason) => Some(*reason),
            Self::LeftToPerson | Self::Add(_) => None,
        }
    }
}

/// What the helper takes over from the person's user status line: the command
/// it runs, and the optional fields that have their documented type.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PersonStatusLine {
    pub command: Option<String>,
    pub padding: Option<Number>,
    pub refresh_interval: Option<Number>,
    pub hide_vim_mode_indicator: Option<bool>,
}

/// The places the outcome is read from.
#[derive(Debug, Clone)]
pub struct StatusLinePlaces {
    /// False on a system where the status line is off: no file is opened.
    pub enabled: bool,
    pub config_folder: Option<PathBuf>,
    pub working_folder: PathBuf,
    /// The identities of the sign-in and account files that are never read.
    pub refused: Vec<FileIdentity>,
    pub managed_files: Vec<PathBuf>,
    pub managed_folders: Vec<PathBuf>,
}

/// The places of a session started with `environment` in `working_folder`.
/// `known_config_folders` are the other configuration folders the office
/// knows, whose sign-in files are refused too. With `enabled` false (a system
/// where the status line is off), nothing is looked at.
#[must_use]
pub fn status_line_places(
    enabled: bool,
    environment: &[(String, String)],
    working_folder: &Path,
    known_config_folders: &[PathBuf],
) -> StatusLinePlaces {
    places_for(enabled, environment, working_folder, known_config_folders)
}

fn places_for(
    enabled: bool,
    environment: &[(String, String)],
    working_folder: &Path,
    known_config_folders: &[PathBuf],
) -> StatusLinePlaces {
    let mut places = StatusLinePlaces {
        enabled,
        config_folder: None,
        working_folder: working_folder.to_path_buf(),
        refused: Vec::new(),
        managed_files: Vec::new(),
        managed_folders: Vec::new(),
    };
    if !enabled {
        return places;
    }
    let config_folder =
        agent_infrastructure::services::claude_config_folder_in(environment, working_folder);
    let home = home_folder(environment);
    places.refused = sign_in_identities(
        config_folder.as_deref(),
        home.as_deref(),
        known_config_folders,
    );
    places.config_folder = config_folder;
    let mut managed = vec![Path::new(MANAGED_FOLDER)];
    if cfg!(target_os = "linux") && environment.iter().any(|(name, _)| name == WSL_VARIABLE) {
        managed.push(Path::new(WSL_MANAGED_FOLDER));
    }
    places.managed_files = managed
        .iter()
        .map(|folder| folder.join(MANAGED_FILE))
        .collect();
    places.managed_folders = managed
        .iter()
        .map(|folder| folder.join(MANAGED_DROP_IN_FOLDER))
        .collect();
    places
}

fn home_folder(environment: &[(String, String)]) -> Option<PathBuf> {
    let names = if cfg!(windows) {
        ["USERPROFILE", "HOME"]
    } else {
        ["HOME", "USERPROFILE"]
    };
    names.iter().find_map(|name| {
        environment
            .iter()
            .find(|(key, value)| key == name && !value.is_empty())
            .map(|(_, value)| PathBuf::from(value))
    })
}

/// The identities of the sign-in and account files of every configuration
/// folder the office knows, taken by `stat`; a missing file is left out.
fn sign_in_identities(
    session_folder: Option<&Path>,
    home: Option<&Path>,
    known_config_folders: &[PathBuf],
) -> Vec<FileIdentity> {
    let default_folder = home.map(|home| home.join(DEFAULT_CONFIG_FOLDER));
    let folders = session_folder
        .into_iter()
        .chain(default_folder.as_deref())
        .chain(known_config_folders.iter().map(PathBuf::as_path));
    let mut files: Vec<PathBuf> = folders
        .flat_map(|folder| [folder.join(SIGN_IN_FILE), folder.join(ACCOUNT_FILE)])
        .collect();
    files.extend(home.map(|home| home.join(ACCOUNT_FILE)));
    files
        .iter()
        .filter_map(|file| file_identity(file).ok())
        .collect()
}

/// The outcome in the order of D6: a managed line, a project line, a project
/// file that cannot be trusted, the person's own user line, else the helper.
#[must_use]
pub fn resolve_status_line(places: &StatusLinePlaces) -> StatusLineOutcome {
    if !places.enabled {
        return StatusLineOutcome::Withheld(NoReading::StatusLineOffOnSystem);
    }
    if managed_status_line_is_set(places) {
        return StatusLineOutcome::Withheld(NoReading::ManagedStatusLine);
    }
    let project = project_files(places);
    if project
        .iter()
        .any(|file| matches!(file, SettingsFile::Parsed(Some(_))))
    {
        return StatusLineOutcome::Withheld(NoReading::ProjectStatusLine);
    }
    if project
        .iter()
        .any(|file| matches!(file, SettingsFile::Unusable))
    {
        return StatusLineOutcome::Withheld(NoReading::ProjectSettingsUnreadable);
    }
    user_outcome(places)
}

/// What one settings file gave.
enum SettingsFile {
    Missing,
    /// A check failed, the file cannot be read, or it is not a JSON object.
    Unusable,
    /// A JSON object, with its `statusLine` entry when it has one.
    Parsed(Option<Value>),
}

fn read_settings(opened: Result<OpenedFile, BeneathRefusal>) -> SettingsFile {
    let mut opened = match opened {
        Ok(opened) => opened,
        Err(BeneathRefusal::NotFound) => return SettingsFile::Missing,
        Err(_) => return SettingsFile::Unusable,
    };
    if opened.len > MAX_SETTINGS_BYTES {
        return SettingsFile::Unusable;
    }
    opened
        .read_bounded(0)
        .map_or(SettingsFile::Unusable, |bytes| parse_status_line(&bytes))
}

/// The `statusLine` entry of a settings file's bytes; bytes that are not a
/// JSON object are unusable. No error text is made, so nothing of the file can
/// reach a log through it.
fn parse_status_line(bytes: &[u8]) -> SettingsFile {
    let bytes = bytes.strip_prefix(UTF8_BYTE_ORDER_MARK).unwrap_or(bytes);
    match serde_json::from_slice::<Map<String, Value>>(bytes) {
        Ok(mut fields) => SettingsFile::Parsed(fields.remove(STATUS_LINE_KEY)),
        Err(_) => SettingsFile::Unusable,
    }
}

fn managed_status_line_is_set(places: &StatusLinePlaces) -> bool {
    let drop_ins = places
        .managed_folders
        .iter()
        .flat_map(|folder| drop_in_files(folder));
    places
        .managed_files
        .iter()
        .cloned()
        .chain(drop_ins)
        .map(|path| {
            read_settings(open_regular_bounded(
                &path,
                MAX_SETTINGS_BYTES,
                &places.refused,
            ))
        })
        .any(|file| matches!(file, SettingsFile::Parsed(Some(_))))
}

/// The `.json` files of a drop-in folder, by name; a folder that cannot be
/// listed has none.
fn drop_in_files(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == MANAGED_DROP_IN_EXTENSION)
        })
        .collect();
    files.sort();
    files.truncate(MAX_MANAGED_DROP_INS);
    files
}

fn project_files(places: &StatusLinePlaces) -> Vec<SettingsFile> {
    [SETTINGS_FILE, LOCAL_SETTINGS_FILE]
        .iter()
        .map(|name| {
            read_settings(open_beneath(
                &places.working_folder,
                None,
                &[PROJECT_SETTINGS_FOLDER, name],
                MAX_SETTINGS_BYTES,
            ))
        })
        .collect()
}

fn user_outcome(places: &StatusLinePlaces) -> StatusLineOutcome {
    // Without a configuration folder the session has no record source, and
    // the person's own line is unknown, so the CLI shows it by itself.
    let Some(config_folder) = &places.config_folder else {
        return StatusLineOutcome::LeftToPerson;
    };
    let opened = open_regular_bounded(
        &config_folder.join(SETTINGS_FILE),
        MAX_SETTINGS_BYTES,
        &places.refused,
    );
    match read_settings(opened) {
        SettingsFile::Missing | SettingsFile::Parsed(None) => {
            StatusLineOutcome::Add(PersonStatusLine::default())
        }
        SettingsFile::Unusable => StatusLineOutcome::LeftToPerson,
        SettingsFile::Parsed(Some(line)) => person_status_line(&line)
            .map_or(StatusLineOutcome::LeftToPerson, StatusLineOutcome::Add),
    }
}

/// The person's status line when it is a command object; the optional fields
/// are kept only with their documented types.
fn person_status_line(line: &Value) -> Option<PersonStatusLine> {
    let fields = line.as_object()?;
    if fields.get("type")?.as_str()? != "command" {
        return None;
    }
    let command = fields.get("command")?.as_str()?;
    if command.len() > MAX_PERSON_COMMAND_BYTES {
        return None;
    }
    Some(PersonStatusLine {
        command: (!command.is_empty()).then(|| command.to_owned()),
        padding: number_option(fields, OPTION_PADDING, f64::MIN),
        refresh_interval: number_option(
            fields,
            OPTION_REFRESH_INTERVAL,
            MIN_REFRESH_INTERVAL_SECONDS,
        ),
        hide_vim_mode_indicator: fields
            .get(OPTION_HIDE_VIM_MODE_INDICATOR)
            .and_then(Value::as_bool),
    })
}

fn number_option(fields: &Map<String, Value>, name: &str, minimum: f64) -> Option<Number> {
    match fields.get(name)? {
        Value::Number(number) if number.as_f64().is_some_and(|value| value >= minimum) => {
            Some(number.clone())
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "status_line_settings.tests.rs"]
mod tests;
