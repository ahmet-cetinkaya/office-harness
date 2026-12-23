// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::{CliAdapter, SessionTracking};
use agent_application::common::models::{
    RenameWay, SessionCommand, SessionPlan, SignIn, StatusCommand, StatusHookStyle, TrackingRequest,
};

use super::codex_sessions::{
    AttributionTiming, CodexLayout, PendingStarts, SessionFileTracking, sessions_folder,
};
use super::command_builder::{continue_command, new_session_command};

/// `codex`: it does not take an id at the start, so the id is found by
/// reading the CLI's session files before and after the start (read only,
/// FR-021). A session continues with `codex resume <id>`.
/// `codex login status` ends with exit 1 and `Not logged in` when the CLI is
/// not signed in; its sign-in screen offers a `ChatGPT` sign-in or an API key (0019
/// research R1, R4).
const SIGN_IN: SignIn = SignIn {
    cli: "codex",
    status: Some(StatusCommand {
        arguments: &["login", "status"],
        not_signed_in_words: &["not logged in"],
        key_variables: &["OPENAI_API_KEY", "CODEX_API_KEY"],
        own_settings_example: "-c model_provider=<name>",
    }),
    screen_words: &["sign in with chatgpt", "provide your own api key"],
};

/// Without a name after it, the command opens a dialog (0102 research).
const RENAME_COMMAND: &str = "/rename ";

const OWN_HOOK_OPTIONS_REASON: &str = "the command sets its own codex hook options";
const NO_INTERACTIVE_SCREEN_REASON: &str = "the command runs codex without its interactive screen";
const DOUBLE_DASH_REASON: &str = "the command holds --, so the office adds no codex option";

/// Options that take a value as the next element, as `--name=value`, or
/// (short ones) with the value attached.
const VALUE_OPTIONS: &[&str] = &[
    "-c",
    "--config",
    "--enable",
    "--disable",
    "--remote",
    "--remote-auth-token-env",
    "--env",
    "-m",
    "--model",
    "--local-provider",
    "-p",
    "--profile",
    "-s",
    "--sandbox",
    "-C",
    "--cd",
    "--add-dir",
    "-a",
    "--ask-for-approval",
];
const IMAGE_OPTIONS: &[&str] = &["-i", "--image"];
const CONFIG_OPTIONS: &[&str] = &["-c", "--config"];
const FEATURE_SWITCH_OPTIONS: &[&str] = &["--enable", "--disable"];
/// The session runs on another server or on Codex Cloud, so its hooks do not
/// report from this machine.
const REMOTE_OPTIONS: &[&str] = &["--remote", "--remote-auth-token-env", "--cloud"];
const BYPASS_HOOK_TRUST_OPTION: &str = "--dangerously-bypass-hook-trust";
const HOOKS_FEATURE: &str = "hooks";
const FEATURES_KEY: &str = "features";

/// The subcommands of the checked releases (0.166.0 to 0.177.4) that run without the
/// interactive screen. `resume`, `fork`, and any other first word keep it: the
/// first word is a prompt or one of those two.
const NON_INTERACTIVE_SUBCOMMANDS: &[&str] = &[
    "agents",
    "exec",
    "e",
    "review",
    "login",
    "logout",
    "mcp",
    "plugin",
    "app-server",
    "remote-control",
    "completion",
    "update",
    "doctor",
    "sandbox",
    "debug",
    "apply",
    "a",
    "queue",
    "archive",
    "delete",
    "migrate-rollouts",
    "migrate-nfs-db",
    "unarchive",
    "cloud",
    "exec-server",
    "features",
    "help",
];

/// One option as written: its name and the value written with it.
struct WrittenOption<'a> {
    name: &'a str,
    attached_value: Option<&'a str>,
}

/// Reads `--name=value`, `--name`, `-x`, and `-xVALUE`. A word that does not
/// start with `-` is no option.
fn written_option(word: &str) -> Option<WrittenOption<'_>> {
    if word.starts_with("--") {
        let (name, attached_value) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (word, None),
        };
        return Some(WrittenOption {
            name,
            attached_value,
        });
    }
    let short = word.strip_prefix('-').filter(|rest| !rest.is_empty())?;
    let name_length = 1 + short.chars().next()?.len_utf8();
    let name = &word[..name_length];
    let takes_value = VALUE_OPTIONS.contains(&name) || IMAGE_OPTIONS.contains(&name);
    // The parser of codex drops the `=` of `-c=KEY=V`, as it does for `--name=value`.
    let rest = &word[name_length..];
    let rest = rest.strip_prefix('=').unwrap_or(rest);
    Some(WrittenOption {
        name,
        attached_value: (takes_value && !rest.is_empty()).then_some(rest),
    })
}

/// Whether a `-c` value sets a hook, the hooks feature, or a table that may
/// hold it.
fn sets_hook_config(assignment: &str) -> bool {
    let key = assignment.split('=').next().unwrap_or_default().trim();
    key == HOOKS_FEATURE
        || key.starts_with("hooks.")
        || key == "features.hooks"
        || (key == FEATURES_KEY && assignment.contains(HOOKS_FEATURE))
}

/// The first reason in the words why the office adds no status option.
fn status_options_scan<'a>(words: impl Iterator<Item = &'a str>) -> Option<&'static str> {
    let mut words = words.peekable();
    let mut subcommand_decided = false;
    while let Some(word) = words.next() {
        if word == "--" {
            return Some(DOUBLE_DASH_REASON);
        }
        let Some(option) = written_option(word) else {
            if !subcommand_decided && NON_INTERACTIVE_SUBCOMMANDS.contains(&word) {
                return Some(NO_INTERACTIVE_SCREEN_REASON);
            }
            subcommand_decided = true;
            continue;
        };
        if let Some(reason) = option_refusal(&option, &mut words) {
            return Some(reason);
        }
    }
    None
}

/// The refusal that one option gives, taking its value from `words` when it
/// is not attached.
fn option_refusal<'a>(
    option: &WrittenOption<'_>,
    words: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>,
) -> Option<&'static str> {
    let name = option.name;
    if REMOTE_OPTIONS.contains(&name) {
        return Some(NO_INTERACTIVE_SCREEN_REASON);
    }
    if name == BYPASS_HOOK_TRUST_OPTION {
        return Some(OWN_HOOK_OPTIONS_REASON);
    }
    if IMAGE_OPTIONS.contains(&name) {
        if option.attached_value.is_none() {
            while words.next_if(|next| !next.starts_with('-')).is_some() {}
        }
        return None;
    }
    if !VALUE_OPTIONS.contains(&name) {
        return None;
    }
    let value = option.attached_value.or_else(|| words.next())?;
    let own_hook = (CONFIG_OPTIONS.contains(&name) && sets_hook_config(value))
        || (FEATURE_SWITCH_OPTIONS.contains(&name) && value == HOOKS_FEATURE);
    own_hook.then_some(OWN_HOOK_OPTIONS_REASON)
}

pub struct CodexAdapter {
    timing: AttributionTiming,
    pending: Arc<PendingStarts>,
}

impl CodexAdapter {
    #[must_use]
    pub fn new(timing: AttributionTiming) -> Self {
        Self {
            timing,
            pending: Arc::new(PendingStarts::default()),
        }
    }
}

impl CliAdapter for CodexAdapter {
    fn supports_continue(&self) -> bool {
        true
    }

    fn new_session(&self, plan: &SessionPlan<'_>) -> SessionCommand {
        new_session_command(plan, &[], None)
    }

    fn continue_session(
        &self,
        plan: &SessionPlan<'_>,
        cli_session_id: &str,
    ) -> Option<SessionCommand> {
        Some(continue_command(plan, &["resume", cli_session_id]))
    }

    fn track_new_session(&self, request: &TrackingRequest<'_>) -> Option<Box<dyn SessionTracking>> {
        let folder = sessions_folder(request.environment)?;
        Some(Box::new(SessionFileTracking::begin(
            &CodexLayout,
            folder,
            request.working_folder,
            self.timing,
            &self.pending,
        )))
    }

    fn rename_way(&self) -> RenameWay {
        RenameWay::Typed {
            command: RENAME_COMMAND,
        }
    }

    fn sign_in(&self) -> SignIn {
        SIGN_IN
    }

    fn status_hook_style(&self) -> StatusHookStyle {
        StatusHookStyle::RunOptions
    }

    fn status_options_refusal(
        &self,
        fixed_arguments: &[String],
        flags: &[String],
    ) -> Option<String> {
        status_options_scan(fixed_arguments.iter().chain(flags).map(String::as_str))
            .map(str::to_owned)
    }
}

#[cfg(test)]
#[path = "codex.tests.rs"]
mod tests;
