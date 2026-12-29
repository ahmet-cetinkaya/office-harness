// SPDX-License-Identifier: AGPL-3.0-or-later

//! One adapter for each supported CLI (D5, research R3). An adapter builds
//! command lines and reads the CLI's session files; it never writes a file
//! of the CLI (FR-021).

mod agy;
mod agy_sessions;
mod claude;
mod codex;
mod codex_sessions;
mod command_builder;
mod gemini;
mod generic;
mod home_folder;
mod opencode;
mod opencode_model;
mod opencode_server;
mod pi;
mod pi_sessions;
mod registry;
mod session_presence;
mod session_titler;
mod stored_title;

pub use codex_sessions::AttributionTiming;
pub use registry::CliAdapterRegistry;
pub use session_presence::CliSessionPresence;
pub use session_titler::CliSessionTitler;
