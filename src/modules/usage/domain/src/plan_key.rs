// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

/// The CLI whose sessions the office reads usage from.
pub const CLAUDE_CLI: &str = "claude";

/// One plan: the CLI and its canonical configuration folder.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlanKey {
    pub cli: String,
    pub folder: PathBuf,
}

impl PlanKey {
    #[must_use]
    pub fn claude(folder: impl Into<PathBuf>) -> Self {
        Self {
            cli: CLAUDE_CLI.to_owned(),
            folder: folder.into(),
        }
    }
}
