// SPDX-License-Identifier: AGPL-3.0-or-later

//! One adapter for each supported CLI (D5, research R3). An adapter builds
//! command lines and reads the CLI's session files; it never writes a file
//! of the CLI (FR-021).

mod claude;
mod claude_config;
mod codex;
mod codex_sessions;
mod command_builder;
mod gemini;
mod generic;
mod opencode;
mod registry;
mod session_presence;
mod session_titler;

pub use claude_config::{claude_config_folder, claude_config_folder_in, plan_key_folder};
pub use codex_sessions::AttributionTiming;
pub use registry::CliAdapterRegistry;
pub use session_presence::CliSessionPresence;
pub use session_titler::CliSessionTitler;
