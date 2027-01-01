// SPDX-License-Identifier: AGPL-3.0-or-later

mod config_error;
mod server_config;

pub use config_error::ConfigError;
pub use server_config::{
    Config, DATABASE_FILE, DOCUMENTS_FOLDER, INSTRUCTIONS_FOLDER, Layout, OUTPUT_FOLDER,
    PRIVATE_ENTRIES, WORKTREES_FOLDER, default_data_folder, default_data_folders_of_all_builds,
};
