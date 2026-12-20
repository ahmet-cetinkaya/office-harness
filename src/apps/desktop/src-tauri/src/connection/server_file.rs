// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::Deserialize;
use wire::PROTOCOL_VERSION;

/// The part of `server.json` that the app uses.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct ServerFile {
    pub port: u16,
    pub protocol: u16,
    pub version: String,
    /// The SHA-256 of the server's program file (0048/FR-004). A server from
    /// before that change writes none.
    #[serde(default)]
    pub build: Option<String>,
    /// Where the server keeps the token: `private` or `legacy` (0080/FR-001).
    /// A server from before that change writes none.
    #[serde(default)]
    pub layout: Option<String>,
}

/// The server and the app cannot work together as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incompatibility {
    pub server_version: String,
    pub app_version: String,
    /// A different version or build can be asked to restart; a different
    /// protocol cannot even be spoken to.
    pub can_restart: bool,
}

impl ServerFile {
    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// `app_build` is the build id of the server program next to the app;
    /// without it only the protocol and the version count (0048/FR-006).
    pub fn incompatibility(
        &self,
        app_version: &str,
        app_build: Option<&str>,
    ) -> Option<Incompatibility> {
        let protocol_matches = self.protocol == PROTOCOL_VERSION;
        let build_matches = app_build.is_none_or(|build| self.build.as_deref() == Some(build));
        if protocol_matches && self.version == app_version && build_matches {
            return None;
        }
        Some(Incompatibility {
            server_version: self.version.clone(),
            app_version: app_version.to_owned(),
            can_restart: protocol_matches,
        })
    }
}

#[cfg(test)]
#[path = "server_file.tests.rs"]
mod tests;
