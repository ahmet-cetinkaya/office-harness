// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

/// What an adapter needs to build one command line.
#[derive(Debug, Clone, Copy)]
pub struct SessionPlan<'a> {
    /// The arguments typed in the agent's command, after the program.
    pub fixed_arguments: &'a [String],
    /// The office additions' flags.
    pub flags: &'a [String],
    /// Absent on a continue: the prompt goes only to a new session.
    pub startup_prompt: Option<&'a str>,
    /// An id for a CLI that accepts one at the start.
    pub proposed_cli_session_id: &'a str,
    /// The session name of a task run, for a CLI that takes it as a start
    /// option (0052 D2). Absent for every other start.
    pub session_name: Option<&'a str>,
    /// The arguments that give the briefing at the start (0068 D2): they
    /// stay with the adapter's own arguments, before any `--` text.
    pub briefing_arguments: &'a [String],
}

/// How a CLI shows the session name of a task session (0052 D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionNaming {
    /// A start option names the session; the name is cut to `max_chars`.
    StartOption { max_chars: usize },
    /// As `StartOption`, but the name counts as shown only when the office
    /// finds the stored session after the submit (0053 D10).
    StartOptionChecked { max_chars: usize },
    /// The CLI's own server sets the title after the first submit.
    ServerTitle,
    /// The CLI cannot show the name; it stays in the office.
    OfficeOnly,
}

impl SessionNaming {
    /// The longest name the CLI takes, when it says one.
    #[must_use]
    pub fn max_chars(self) -> Option<usize> {
        match self {
            Self::StartOption { max_chars } | Self::StartOptionChecked { max_chars } => {
                Some(max_chars)
            }
            Self::ServerTitle | Self::OfficeOnly => None,
        }
    }

    /// A start option carries the name.
    #[must_use]
    pub fn is_start_option(self) -> bool {
        matches!(
            self,
            Self::StartOption { .. } | Self::StartOptionChecked { .. }
        )
    }

    /// The name counts as shown only after the office checked the CLI's
    /// stored session, once the task was submitted.
    #[must_use]
    pub fn is_checked_after_submit(self) -> bool {
        matches!(self, Self::StartOptionChecked { .. })
    }
}

/// How a CLI takes a new name for a session that runs (0102 D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameWay {
    /// A command at the input line: this text, then the name.
    Typed { command: &'static str },
    /// The answer to the next prompt report of the session (0102 D5b). A name
    /// of the person goes first by this command at the input line (0109).
    PromptAnswer { person_command: &'static str },
    /// The CLI's own title command, as a process of its own.
    Title,
    /// The CLI takes no new name; it stays in the office.
    OfficeOnly,
}

impl RenameWay {
    /// The command that the office types for this rename, if any.
    #[must_use]
    pub fn typed_command(self, is_by_person: bool) -> Option<&'static str> {
        match self {
            Self::Typed { command } => Some(command),
            Self::PromptAnswer { person_command } => is_by_person.then_some(person_command),
            Self::Title | Self::OfficeOnly => None,
        }
    }
}

/// The command line to start, and what goes with it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionCommand {
    pub arguments: Vec<String>,
    /// The CLI's session id when the start fixes it.
    pub cli_session_id: Option<String>,
    /// Text to type into the terminal after its first output.
    pub typed_input: Option<String>,
    /// Why the office cannot continue this session, or did not continue it
    /// as expected (0053 D12). It goes to the host with the start.
    pub note: Option<String>,
    /// The command line carries the session name as a start option.
    pub names_session: bool,
    /// The command runs the CLI without its terminal interface (0053 D4), so
    /// the CLI reports no status through the terminal.
    pub without_terminal_interface: bool,
    /// A server outside the session can do the work of this run, so the
    /// office does not call the session hidden (0080/FR-005).
    pub works_outside_session: bool,
}

/// Where to look for the session that a CLI start creates.
#[derive(Debug, Clone, Copy)]
pub struct TrackingRequest<'a> {
    pub working_folder: &'a Path,
    /// The complete environment of the start, which says where the CLI keeps
    /// its sessions.
    pub environment: &'a [(String, String)],
}

/// The result of following a start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackedSession {
    Found(String),
    /// The session could not be told apart from others; the text says why.
    Unmatched(String),
}
