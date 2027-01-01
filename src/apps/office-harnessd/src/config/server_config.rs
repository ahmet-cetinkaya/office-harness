// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use wire::{
    APP_IDENTITY, APP_ORGANIZATION, APP_QUALIFIER, AppIdentity, DEVELOPMENT_IDENTITY,
    RELEASE_IDENTITY,
};

use super::ConfigError;

const DATA_FOLDER_FLAG: &str = "--data-folder";
pub const DATABASE_FILE: &str = "office.db";
const LOCK_FILE: &str = "server.lock";
const LOG_FILE: &str = "server.log";
const TOKEN_FILE: &str = "token";
const SECRET_KEY_FILE: &str = "secrets.key";
const SECRET_OFFICE_ID_FILE: &str = "secret-office-id";
pub const OUTPUT_FOLDER: &str = "output";
/// The kept documents of the Needs you items (0107/FR-003).
pub const DOCUMENTS_FOLDER: &str = "documents";
pub const WORKTREES_FOLDER: &str = "worktrees";
const HOOKS_FOLDER: &str = "hooks";
/// The folder of the instructions files, which the shim covers by this name.
pub const INSTRUCTIONS_FOLDER: &str = "instructions";
const ATTACHMENTS_FOLDER: &str = "attachments";
const BIN_FOLDER: &str = "bin";
const CALL_FOLDER: &str = "call";
const PRIVATE_FOLDER: &str = "private";

/// The entries that the private layout keeps in the private folder, by name
/// (0080/FR-001). The database comes first, so a move that cannot finish
/// stops before the files that only make sense beside it.
pub const PRIVATE_ENTRIES: [&str; 7] = [
    DATABASE_FILE,
    TOKEN_FILE,
    SECRET_KEY_FILE,
    SECRET_OFFICE_ID_FILE,
    LOG_FILE,
    OUTPUT_FOLDER,
    DOCUMENTS_FOLDER,
];

/// Where the files that agents must not read live (0080/FR-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// Inside `private/` of the data folder.
    Private,
    /// Beside `server.json`, as every version before 0080 kept them. The
    /// server serves it while the files have not moved.
    Legacy,
}

impl Layout {
    /// The name that `server.json` carries.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Private => "private",
            Self::Legacy => "legacy",
        }
    }

    /// `Legacy` only for an office that kept its files in the old place and
    /// has no private folder yet; every other folder, a new one included, is
    /// `Private`. A `private` entry of any kind, a link included, counts as
    /// present, so the start checks it instead of passing it by.
    fn detect(data_folder: &Path) -> Self {
        let has_old_files = [DATABASE_FILE, TOKEN_FILE]
            .iter()
            .any(|name| data_folder.join(name).exists());
        let has_private_entry = data_folder.join(PRIVATE_FOLDER).symlink_metadata().is_ok();
        if has_old_files && !has_private_entry {
            Self::Legacy
        } else {
            Self::Private
        }
    }
}

/// Where the server keeps its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub data_folder: PathBuf,
    pub layout: Layout,
}

impl Config {
    /// Reads the command-line arguments (without the program name). The data
    /// folder is the user's local application data folder unless
    /// `--data-folder <path>` names another one.
    ///
    /// # Errors
    /// An unknown argument, a flag without a value, or no home folder.
    pub fn load(arguments: impl IntoIterator<Item = OsString>) -> Result<Self, ConfigError> {
        let mut arguments = arguments.into_iter();
        let mut data_folder = None;
        while let Some(argument) = arguments.next() {
            if argument != DATA_FOLDER_FLAG {
                return Err(ConfigError::UnknownArgument(
                    argument.to_string_lossy().into_owned(),
                ));
            }
            let value = arguments
                .next()
                .ok_or(ConfigError::MissingValue(DATA_FOLDER_FLAG))?;
            data_folder = Some(PathBuf::from(value));
        }
        let data_folder = data_folder.map_or_else(default_data_folder, Ok)?;
        let layout = Layout::detect(&data_folder);
        Ok(Self {
            data_folder,
            layout,
        })
    }

    /// A configuration for `data_folder` with the private layout.
    #[must_use]
    pub const fn at(data_folder: PathBuf) -> Self {
        Self {
            data_folder,
            layout: Layout::Private,
        }
    }

    /// The configuration to log with while the move of the private files has
    /// not run or did not finish: `Legacy` while any private file is still in
    /// the old place. The log then goes where the files are and nothing is
    /// created in `private/`, so the move is tried again at the next start
    /// (0080/FR-004).
    #[must_use]
    pub fn with_layout_of_unmoved_files(&self) -> Self {
        let has_unmoved_files = PRIVATE_ENTRIES
            .iter()
            .any(|name| self.data_folder.join(name).symlink_metadata().is_ok());
        Self {
            data_folder: self.data_folder.clone(),
            layout: if has_unmoved_files {
                Layout::Legacy
            } else {
                self.layout
            },
        }
    }

    /// The folder of the files that agents must not read.
    #[must_use]
    pub fn private_folder_path(&self) -> PathBuf {
        self.data_folder.join(PRIVATE_FOLDER)
    }

    /// Where the layout keeps a file that agents must not read.
    fn private_file(&self, name: &str) -> PathBuf {
        match self.layout {
            Layout::Private => self.private_folder_path().join(name),
            Layout::Legacy => self.data_folder.join(name),
        }
    }

    #[must_use]
    pub fn database_path(&self) -> PathBuf {
        self.private_file(DATABASE_FILE)
    }

    /// The store key of the secrets, when no OS keyring keeps it (0026).
    #[must_use]
    pub fn secret_key_path(&self) -> PathBuf {
        self.private_file(SECRET_KEY_FILE)
    }

    /// The random id that names this office's account in the OS keyring (0026).
    #[must_use]
    pub fn secret_office_id_path(&self) -> PathBuf {
        self.private_file(SECRET_OFFICE_ID_FILE)
    }

    #[must_use]
    pub fn lock_path(&self) -> PathBuf {
        self.data_folder.join(LOCK_FILE)
    }

    #[must_use]
    pub fn token_path(&self) -> PathBuf {
        self.private_file(TOKEN_FILE)
    }

    #[must_use]
    pub fn server_file_path(&self) -> PathBuf {
        self.data_folder.join(wire::SERVER_FILE_NAME)
    }

    /// One capped output file for each terminal session lives here.
    #[must_use]
    pub fn output_folder_path(&self) -> PathBuf {
        self.private_file(OUTPUT_FOLDER)
    }

    /// One file for each kept document of a Needs you item (0107/FR-003).
    #[must_use]
    pub fn documents_folder_path(&self) -> PathBuf {
        self.private_file(DOCUMENTS_FOLDER)
    }

    /// The own worktrees of agents live here, outside every repository
    /// (0010 D2).
    #[must_use]
    pub fn worktrees_folder_path(&self) -> PathBuf {
        self.data_folder.join(WORKTREES_FOLDER)
    }

    /// The office settings file of each running `claude` session lives
    /// here, outside every CLI folder (0024/FR-002).
    #[must_use]
    pub fn hooks_folder_path(&self) -> PathBuf {
        self.data_folder.join(HOOKS_FOLDER)
    }

    /// The instructions file of each running session that takes its briefing
    /// from a file lives here (0106/FR-002). The shim shows a hidden session
    /// its own file and no other.
    #[must_use]
    pub fn instructions_folder_path(&self) -> PathBuf {
        self.data_folder.join(INSTRUCTIONS_FOLDER)
    }

    /// The files that are attached to cards live here, each under its id, in
    /// a folder that only the owner can read (0090/FR-011).
    #[must_use]
    pub fn attachments_folder_path(&self) -> PathBuf {
        self.data_folder.join(ATTACHMENTS_FOLDER)
    }

    /// The copies of the program that the login item runs live here; a
    /// session cannot change them (0080/FR-002).
    #[must_use]
    pub fn bin_folder_path(&self) -> PathBuf {
        self.data_folder.join(BIN_FOLDER)
    }

    /// The folder that is on the `PATH` of a `claude` session (0113/FR-002).
    #[must_use]
    pub fn call_folder_path(&self) -> PathBuf {
        self.data_folder.join(CALL_FOLDER)
    }

    #[must_use]
    pub fn log_path(&self) -> PathBuf {
        self.private_file(LOG_FILE)
    }
}

/// The user's own data folder, where the server keeps the office unless
/// `--data-folder` names another one. A development build has one of its own.
///
/// # Errors
/// `NoHomeFolder` when the OS names no home folder.
pub fn default_data_folder() -> Result<PathBuf, ConfigError> {
    data_folder_of(APP_IDENTITY)
}

/// The default data folders of an installed app and of a development build.
/// Public so that a test and a trial run can refuse to touch either.
///
/// # Errors
/// `NoHomeFolder` when the OS names no home folder.
pub fn default_data_folders_of_all_builds() -> Result<[PathBuf; 2], ConfigError> {
    Ok([
        data_folder_of(RELEASE_IDENTITY)?,
        data_folder_of(DEVELOPMENT_IDENTITY)?,
    ])
}

fn data_folder_of(identity: AppIdentity) -> Result<PathBuf, ConfigError> {
    ProjectDirs::from(APP_QUALIFIER, APP_ORGANIZATION, identity.application)
        .map(|directories| directories.data_local_dir().to_path_buf())
        .ok_or(ConfigError::NoHomeFolder)
}

#[cfg(test)]
#[path = "server_config.tests.rs"]
mod tests;
