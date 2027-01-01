// SPDX-License-Identifier: AGPL-3.0-or-later

//! A scratch office folder for a test that starts the server binary (0061
//! D13): a new folder under the OS temp folder, the guard run before anything
//! is made, and a home and data folders for the child that are scratch too, so
//! nothing of the owner's office is read or written.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use office_harnessd::config::{Config, default_data_folders_of_all_builds};
use secret_application::StoreKeyVault;
use secret_infrastructure::KeyringVault;
use wire::APP_IDENTITY;

use super::fake_cli::FakeClis;
use super::guard::{self, RealFileSystem};
use super::server_process::ServerProcess;

const OFFICE_FOLDER: &str = "office";
const HOME_FOLDER: &str = "home";
const ENVIRONMENT_FOLDERS: [(&str, &str); 10] = [
    ("HOME", HOME_FOLDER),
    ("USERPROFILE", HOME_FOLDER),
    ("XDG_DATA_HOME", "xdg-data"),
    ("XDG_CONFIG_HOME", "xdg-config"),
    ("XDG_STATE_HOME", "xdg-state"),
    ("XDG_CACHE_HOME", "xdg-cache"),
    ("LOCALAPPDATA", "local-app-data"),
    ("APPDATA", "app-data"),
    ("TEMP", "temp"),
    ("TMP", "temp"),
];
/// Variables that name Windows' own folders, not the person's. A process
/// without `SystemRoot` cannot start its sockets or its random source, so the
/// server would not start.
#[cfg(windows)]
const WINDOWS_SYSTEM_VARIABLES: [&str; 3] = ["SystemRoot", "windir", "ComSpec"];
static FOLDER_COUNTER: AtomicUsize = AtomicUsize::new(0);
static DEFAULT_FOLDERS: OnceLock<[PathBuf; 2]> = OnceLock::new();

/// The owner's own data folders, of the installed app and of a development
/// build, computed once, before a test changes any variable of its own.
pub fn owner_data_folders() -> &'static [PathBuf] {
    DEFAULT_FOLDERS
        .get_or_init(|| default_data_folders_of_all_builds().expect("the default data folders"))
}

/// A scratch office folder that is removed when the value is dropped, with the
/// keyring entry that a server of this folder added.
pub struct ScratchOffice {
    root: PathBuf,
}

impl ScratchOffice {
    /// # Panics
    /// When the guard refuses the new folder or the folder cannot be made.
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "office-scratch-{}-{}-{}",
            std::process::id(),
            FOLDER_COUNTER.fetch_add(1, Ordering::SeqCst),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("a time after the epoch")
                .as_nanos()
        ));
        let root = guard::prepare_folder(&RealFileSystem, owner_data_folders(), &root)
            .expect("the guard accepts a new scratch folder");
        for (_, folder) in ENVIRONMENT_FOLDERS {
            fs::create_dir_all(root.join(folder)).expect("a scratch environment folder");
        }
        Self { root }
    }

    pub fn config(&self) -> Config {
        Config::at(self.root.join(OFFICE_FOLDER))
    }

    /// Starts the server binary with the scratch folder, a home and data
    /// folders that are scratch, and nothing else of the test's environment.
    pub fn spawn_server(&self, clis: &FakeClis) -> ServerProcess {
        self.spawn_server_with(clis, &[])
    }

    /// The same, with extra variables for the server process (a failpoint of
    /// a test build).
    pub fn spawn_server_with(
        &self,
        clis: &FakeClis,
        variables: &[(&str, &std::ffi::OsStr)],
    ) -> ServerProcess {
        let mut command = Command::new(env!("CARGO_BIN_EXE_office-harnessd"));
        command
            .arg("--data-folder")
            .arg(self.config().data_folder)
            .env_clear()
            .env("SHELL", clis.tool_folder().with_file_name("login-shell"));
        for (variable, folder) in ENVIRONMENT_FOLDERS {
            command.env(variable, self.root.join(folder));
        }
        #[cfg(windows)]
        for variable in WINDOWS_SYSTEM_VARIABLES {
            if let Some(value) = std::env::var_os(variable) {
                command.env(variable, value);
            }
        }
        command.envs(variables.iter().copied());
        ServerProcess(
            command
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn server"),
        )
    }

    /// A path in the scratch folder that is not the office's own, for a file
    /// that a test shares with the server process.
    pub fn side_file(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    /// Removes the keyring entry that a server of this folder adds under its
    /// own account. Only the account built from this folder's own id is used.
    fn remove_keyring_entry(&self) {
        let id_path = self.config().secret_office_id_path();
        let Ok(id) = fs::read_to_string(&id_path) else {
            return;
        };
        let id = id.trim();
        let account = secret_infrastructure::account_for(id);
        guard::check_keyring_account(&account, id).expect("the account of the scratch office");
        let removed = KeyringVault::for_office(APP_IDENTITY.keyring_service, &id_path)
            .and_then(|vault| vault.remove());
        if let Err(error) = removed {
            eprintln!("no keyring entry removed for the scratch office: {error}");
        }
    }
}

impl Drop for ScratchOffice {
    fn drop(&mut self) {
        self.remove_keyring_entry();
        let _ = fs::remove_dir_all(&self.root);
    }
}
