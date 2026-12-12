// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

/// Whether a CLI still has a session (0052 D10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence {
    Present,
    /// The session cannot be reopened; the text says why.
    Missing(String),
}

/// What a presence check needs to know about the launch of the agent.
#[derive(Debug, Clone, Copy)]
pub struct PresenceQuery<'a> {
    /// The program as the launch resolved it (a path or a bare name).
    pub program: &'a str,
    /// The arguments typed in the agent's command after the program
    /// (`opencode` reads `--server <url>` and `--standalone` from them).
    pub fixed_arguments: &'a [String],
    pub cli_session_id: &'a str,
    pub working_folder: &'a Path,
    /// The complete environment of the launch (`HOME`, `CLAUDE_CONFIG_DIR`,
    /// `CODEX_HOME`, and `GEMINI_CLI_HOME` live here).
    pub environment: &'a [(String, String)],
}

/// Asks a CLI whether a session of it still exists, without touching the
/// CLI's own data and without typing into any terminal, so the office never
/// types a task into a session that it could not confirm.
pub trait SessionPresence: Send + Sync {
    /// Takes at most 10 seconds. A check that fails or times out is
    /// `Missing` with its error.
    fn check(&self, query: &PresenceQuery<'_>) -> Presence;
}
