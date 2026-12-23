// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use super::PresenceQuery;

/// What a title command needs to know about the launch of a task run.
#[derive(Debug, Clone, Copy)]
pub struct TitleQuery<'a> {
    /// The program as the launch resolved it (a path or a bare name).
    pub program: &'a str,
    /// The arguments typed in the agent's command after the program
    /// (`opencode` reads `--server <url>` and `--standalone` from them).
    pub fixed_arguments: &'a [String],
    /// The flags of the office additions.
    pub flags: &'a [String],
    pub cli_session_id: &'a str,
    pub title: &'a str,
    pub working_folder: &'a Path,
    /// The complete environment of the launch.
    pub environment: &'a [(String, String)],
}

/// Gives a CLI session its title after the task was submitted, for a CLI
/// whose session exists only after its first input (0052 D11, amendment
/// A2). It runs the CLI's own commands as separate processes and never
/// types into a terminal.
pub trait SessionTitler: Send + Sync {
    /// Takes at most 10 seconds: waits until the session shows, sets the
    /// title, and checks that the title shows.
    ///
    /// # Errors
    /// Why the title is kept in the office only: the CLI has no title
    /// command, the agent's command runs a standalone server, a command
    /// failed, or the time ran out.
    fn set_title(&self, query: &TitleQuery<'_>) -> Result<(), String>;

    /// The name that the CLI keeps for the session now, read from its own
    /// files, which are never written (0102 D6). `None` when it keeps none.
    ///
    /// # Errors
    /// Why the office cannot tell. No text of a file is in it.
    fn stored_title(&self, query: &PresenceQuery<'_>) -> Result<Option<String>, String>;
}
