// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::interfaces::CliAdapter;
use agent_application::common::models::{
    RenameWay, SessionCommand, SessionNaming, SessionPlan, SignIn, StatusCommand, StatusHookStyle,
};

use super::command_builder::{continue_command, new_session_command};

/// `claude`: the id is chosen at the start with `--session-id`, and a
/// session continues with `--resume <id>` (research R3). A task run and a
/// continue of a renamed session pass the name with `--name` (0052 D2, 0102
/// D5c).
pub struct ClaudeAdapter;

/// The command that names the open session.
const RENAME_COMMAND: &str = "/rename ";

/// The longest session name that `claude` shows (0052 D11).
const SESSION_NAME_MAX_CHARS: usize = 200;

/// `claude auth status --text` ends with exit 1 and `Not logged in` when the
/// CLI is not signed in; its sign-in screen offers the two kinds of account
/// or asks to run `/login` (0019 research R1, R4).
const SIGN_IN: SignIn = SignIn {
    cli: "claude",
    status: Some(StatusCommand {
        arguments: &["auth", "status", "--text"],
        not_signed_in_words: &["not logged in"],
        key_variables: &[
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            "CLAUDE_CODE_OAUTH_TOKEN",
            "CLAUDE_CODE_USE_BEDROCK",
            "CLAUDE_CODE_USE_VERTEX",
        ],
        own_settings_example: "--settings <file>",
    }),
    screen_words: &[
        "claude account with subscription",
        "anthropic console account",
        "run /login",
    ],
};

impl CliAdapter for ClaudeAdapter {
    fn supports_continue(&self) -> bool {
        true
    }

    fn new_session(&self, plan: &SessionPlan<'_>) -> SessionCommand {
        let mut own_arguments = vec!["--session-id", plan.proposed_cli_session_id];
        if let Some(session_name) = plan.session_name {
            own_arguments.extend(["--name", session_name]);
        }
        new_session_command(
            plan,
            &own_arguments,
            Some(plan.proposed_cli_session_id.to_owned()),
        )
    }

    fn continue_session(
        &self,
        plan: &SessionPlan<'_>,
        cli_session_id: &str,
    ) -> Option<SessionCommand> {
        let mut own_arguments = vec!["--resume", cli_session_id];
        if let Some(session_name) = plan.session_name {
            own_arguments.extend(["--name", session_name]);
        }
        Some(continue_command(plan, &own_arguments))
    }

    fn status_hook_style(&self) -> StatusHookStyle {
        StatusHookStyle::SettingsFile
    }

    fn session_naming(&self) -> SessionNaming {
        SessionNaming::StartOption {
            max_chars: SESSION_NAME_MAX_CHARS,
        }
    }

    /// `/rename` tells the model that the user named the session, so the
    /// office types it for a name of the person only (0102/A1, 0109/A1).
    fn rename_way(&self) -> RenameWay {
        RenameWay::PromptAnswer {
            person_command: RENAME_COMMAND,
        }
    }

    fn sign_in(&self) -> SignIn {
        SIGN_IN
    }
}
