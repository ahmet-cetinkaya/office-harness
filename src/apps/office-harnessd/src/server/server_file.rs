// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::path::Path;
use std::sync::OnceLock;

use private_fs::replace_private_file;
use serde_json::json;
use wire::{PROTOCOL_VERSION, program_build_id};

use crate::config::Layout;

/// Writes `server.json` owner-only, in one step, so a client never reads half
/// of it. `start_nonce` tells a client whether the file belongs to this start
/// of the server or to an older one, and `build` whether the server is the
/// same build as the app's (0048/FR-004). `layout` names where the token and
/// the other private files are (0080/FR-001).
///
/// # Errors
/// The I/O error of the write.
pub fn write_server_file(
    path: &Path,
    port: u16,
    start_nonce: &str,
    layout: Layout,
) -> io::Result<()> {
    let contents = json!({
        "port": port,
        "pid": std::process::id(),
        "protocol": PROTOCOL_VERSION,
        "version": env!("CARGO_PKG_VERSION"),
        "build": own_build_id(),
        "start_nonce": start_nonce,
        "layout": layout.name(),
    });
    replace_private_file(path, contents.to_string().as_bytes())
}

/// Read once: the program file does not change under a running process. A
/// program that cannot read its own file has no build id, and the app then
/// counts it as another build (0048/FR-005).
fn own_build_id() -> Option<&'static str> {
    static BUILD_ID: OnceLock<Option<String>> = OnceLock::new();
    BUILD_ID
        .get_or_init(|| {
            std::env::current_exe()
                .and_then(|program| program_build_id(&program))
                .ok()
        })
        .as_deref()
}

#[cfg(test)]
#[path = "server_file.tests.rs"]
mod tests;
