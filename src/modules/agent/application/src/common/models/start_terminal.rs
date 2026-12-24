// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

use super::{CliVersion, SignIn};

/// How a CLI takes the office's status hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusHookStyle {
    /// The CLI has no status hooks.
    None,
    /// The office writes a settings file and passes it to the CLI (0024).
    SettingsFile,
    /// The office adds options to the CLI's command line and writes no file.
    RunOptions,
}

/// Whether a session of the program gets the status hooks, and in which
/// style (0024).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusHooksRequest {
    /// The CLI has no status hooks.
    Unsupported,
    /// The command or the office additions already pass a settings option
    /// of their own (0024/FR-004). The text says so for the agent's details.
    Refused(String),
    /// The CLI has status hooks and nothing stands in the way. The host
    /// still checks the setting and the CLI version.
    Wanted(StatusHookStyle),
}

/// What the terminal host needs to find the program and its environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrepareLaunch {
    /// The program as typed in the agent's command.
    pub program: String,
    pub working_folder: PathBuf,
    /// The office additions' variables, applied over the login environment
    /// (FR-020).
    pub environment_additions: Vec<(String, String)>,
    /// The agent and the session this launch is for, so the host can give the
    /// child the call credential of exactly this session (0002).
    pub agent_id: AgentId,
    pub session_id: SessionId,
    pub status_hooks: StatusHooksRequest,
    /// The start would pass the session name as a start option, so the host
    /// checks that the CLI version takes one (0052 D2).
    pub wants_name_option: bool,
    /// The lowest version that takes a setting which the start would pass, so
    /// the host checks that the CLI is not older (0106/FR-003).
    pub setting_version: Option<CliVersion>,
}

/// The program found on the login `PATH`, and the complete environment the
/// child gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedLaunch {
    pub program: String,
    pub environment: Vec<(String, String)>,
    /// True for a Windows `.cmd` or `.bat` file, whose arguments cannot carry
    /// shell characters safely (D5).
    pub is_batch_script: bool,
    /// The arguments that name the office settings file of 0024, empty when
    /// the session gets none. The launcher adds them to the command line.
    pub hook_arguments: Vec<String>,
    /// What the agent's details say of the status source until the first
    /// report arrives, or why the session runs without hooks (0024/FR-019).
    pub hook_note: Option<String>,
    /// The CLI version takes the session name as a start option; false when
    /// the start did not ask (0052 D2).
    pub takes_name_option: bool,
    /// The CLI answered `PrepareLaunch::setting_version` or a later version;
    /// false when the start did not ask.
    pub takes_setting: bool,
    /// Where the instructions file of the session goes, for a CLI that takes
    /// its start instructions from one (0106/FR-002).
    pub instructions_file: PathBuf,
}

/// What the terminal host needs to start one session. The host adds the size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartTerminal {
    pub agent_id: AgentId,
    /// Names the session's output file.
    pub session_id: SessionId,
    pub program: String,
    pub arguments: Vec<String>,
    pub working_folder: PathBuf,
    pub environment: Vec<(String, String)>,
    /// Typed into the terminal after its first output, as a paste.
    pub typed_input: Option<String>,
    /// The style of the status hook arguments that `arguments` carry, which
    /// the host backs with a secret (and a settings file) right before the
    /// spawn (0024); `None` when they carry none.
    pub hook_style: StatusHookStyle,
    /// The note of `PreparedLaunch::hook_note`.
    pub hook_note: Option<String>,
    /// The note of `SessionCommand::note`: why the office cannot continue
    /// the session (0053 D12).
    pub session_note: Option<String>,
    /// The command runs the CLI without its terminal interface (0053 D4).
    pub without_terminal_interface: bool,
    /// The note of `SessionCommand::works_outside_session`.
    pub works_outside_session: bool,
    /// The CLI of the start reports its own status in its terminal output, and
    /// passed the version check (0053 D7).
    pub reports_program_status: bool,
    /// The CLI's sign-in knowledge: the first seconds are watched for its
    /// sign-in screen words, if it has any (0019/FR-005).
    pub sign_in: SignIn,
}
