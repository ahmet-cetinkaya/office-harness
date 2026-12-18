// SPDX-License-Identifier: AGPL-3.0-or-later

mod config_error;
mod server_config;

pub use config_error::ConfigError;
pub use server_config::{Config, Layout, default_data_folder};
