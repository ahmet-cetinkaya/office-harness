// SPDX-License-Identifier: AGPL-3.0-or-later

mod config_error;
mod server_config;

pub use config_error::ConfigError;
pub use server_config::{
    Config, DATABASE_FILE, Layout, OUTPUT_FOLDER, PRIVATE_ENTRIES, default_data_folder,
};
