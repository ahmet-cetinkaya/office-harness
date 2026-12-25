// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Arc;

use crate::common::models::{
    CliVersion, RenameWay, SessionCommand, SessionNaming, SessionPlan, SignIn, StatusHookStyle,
    TrackedSession, TrackingRequest,
};

/// Follows a started CLI until its own session id is known.
pub trait SessionTracking: Send {
    /// Starts looking in the background and calls `report` once, when the
    /// session is matched or when matching gave up.
    fn follow(self: Box<Self>, report: Box<dyn FnOnce(TrackedSession) + Send>);

    /// The task is about to be submitted: every session the CLI holds now
    /// belongs to someone else. Only a CLI that writes its session at the
    /// first submit needs this.
    fn forget_earlier_sessions(&mut self) {}

    /// True when the CLI writes its session only at the first submit, so
    /// that the look for it starts there, not at the start (amendment A1).
    fn appears_at_first_submit(&self) -> bool {
        false
    }
}

/// A start that would pass the briefing as start instructions.
pub struct InstructionsStart<'a> {
    /// The arguments of the person's command and the additions' flags.
    pub arguments: &'a [String],
    pub working_folder: &'a Path,
    pub environment: &'a [(String, String)],
    /// Where the host would write the file of a start that passes one.
    pub instructions_file: &'a Path,
    /// The version that a check before the start found, or the lowest one
    /// that the CLI is known to have reached.
    pub version: Option<CliVersion>,
}

/// What the variables of one run are made from.
pub struct RunVariables<'a> {
    pub fixed_arguments: &'a [String],
    pub environment: &'a [(String, String)],
    /// The file that holds the briefing of the run, when the start passes one.
    pub instructions_file: Option<&'a Path>,
}

/// What one CLI needs to start a new session or to continue one (research
/// R3). An adapter only builds command lines and reads the CLI's session
/// files; it never writes a CLI file (FR-021).
pub trait CliAdapter: Send + Sync {
    fn supports_continue(&self) -> bool;

    /// The command line of a new session (FR-024).
    fn new_session(&self, plan: &SessionPlan<'_>) -> SessionCommand;

    /// The command line that continues the CLI's own session, or `None` when
    /// the CLI cannot continue one (FR-025).
    fn continue_session(
        &self,
        plan: &SessionPlan<'_>,
        cli_session_id: &str,
    ) -> Option<SessionCommand>;

    /// The variables that the command and the briefing add to the environment
    /// of one run (0103/FR-009, 0106/FR-002). They are neither stored nor
    /// shown. The default has none.
    ///
    /// # Errors
    /// Why the session cannot start with this environment, without a value of
    /// it.
    fn run_variables(&self, _run: &RunVariables<'_>) -> Result<Vec<(String, String)>, String> {
        Ok(Vec::new())
    }

    /// The lowest version that takes the briefing as start instructions, for
    /// a CLI whose version no other check of the start asks for (0106/FR-003).
    /// The default asks no check.
    fn instructions_version(&self) -> Option<CliVersion> {
        None
    }

    /// Why `continue_session` gives `None` for this command, when the
    /// command itself is the reason (0053 D4). The default has none.
    fn continue_refusal(&self, _plan: &SessionPlan<'_>) -> Option<String> {
        None
    }

    /// Why this start cannot take the briefing as start instructions, for a
    /// reason that only the adapter knows (0106/FR-003). The default has none.
    fn start_instructions_refusal(&self, _start: &InstructionsStart<'_>) -> Option<&'static str> {
        None
    }

    /// For a CLI that does not accept a chosen id: starts to watch for the
    /// session that the next start creates. Called before the start.
    fn track_new_session(
        &self,
        _request: &TrackingRequest<'_>,
    ) -> Option<Box<dyn SessionTracking>> {
        None
    }

    /// How sessions of the CLI get the status hooks (0024). The default is
    /// none.
    fn status_hook_style(&self) -> StatusHookStyle {
        StatusHookStyle::None
    }

    /// Why the office adds no status option to this command line, when the
    /// command itself is the reason. Only a `RunOptions` CLI is asked. The
    /// default has none.
    fn status_options_refusal(
        &self,
        _fixed_arguments: &[String],
        _flags: &[String],
    ) -> Option<String> {
        None
    }

    /// How the CLI shows the session name of a task session (0052 D2). The
    /// default keeps the name in the office.
    fn session_naming(&self) -> SessionNaming {
        SessionNaming::OfficeOnly
    }

    /// How the CLI takes a new name while its session runs (0102 D5). The
    /// default keeps the name in the office.
    fn rename_way(&self) -> RenameWay {
        RenameWay::OfficeOnly
    }

    /// How the office tells whether the CLI is signed in (0019). The
    /// default knows no status command and no sign-in screen, so a start
    /// works as before (0019 PB-2).
    fn sign_in(&self) -> SignIn {
        SignIn::default()
    }

    /// The oldest version of the CLI that this adapter's session options
    /// work with. A start of an older one, or of one that gives no
    /// version, runs as a general command (0053 D3). The default asks no
    /// check.
    fn minimum_version(&self) -> Option<CliVersion> {
        None
    }

    /// Whether the CLI reports its own status in its terminal output. The
    /// default is no.
    fn reports_program_status(&self) -> bool {
        false
    }

    /// Whether the office checks that the CLI still stores a session
    /// before it continues it. The default is no.
    fn checks_presence_before_continue(&self) -> bool {
        false
    }
}

/// Chooses the adapter for a program name.
pub trait CliAdapters: Send + Sync {
    /// `program` is the first word of the agent's command: a bare name, or a
    /// path. An unknown program gets the generic adapter.
    fn for_program(&self, program: &str) -> Arc<dyn CliAdapter>;

    /// The adapter of a command that no adapter knows: the one that a
    /// start runs with when its own adapter cannot (0053 D3).
    fn general(&self) -> Arc<dyn CliAdapter>;
}
