// SPDX-License-Identifier: AGPL-3.0-or-later

//! The background server host: configuration, the startup steps, and the
//! loopback WebSocket server. `main.rs`
//! is the composition root and stays thin.

// The fault hook makes the session shim fail on purpose, so a release binary
// must never carry it.
#[cfg(all(feature = "confine-fault", not(debug_assertions)))]
compile_error!("the confine-fault feature is for tests only and cannot be built in release");

pub mod bootstrap;
pub mod bridges;
pub mod cli;
pub mod config;
pub mod confine;
pub mod server;
pub mod sweep;
