// SPDX-License-Identifier: AGPL-3.0-or-later

//! The status options of a `codex` session (0057 D5): one `-c` value that
//! holds seven status hooks and the trust of exactly those hooks, for that
//! run only. The value is the same for every session on one system and holds
//! nothing of a session: no id, port, path, or secret.

use std::fmt::Write as _;
use std::path::Path;

use agent_application::common::hook_options_gate::StatusOptionsOffer;
use agent_domain::services::program_stem;
use serde_json::json;
use sha2::{Digest, Sha256};

/// Whether the Windows hook shell of `codex` was checked on a real Windows
/// machine. Until then every Windows session runs without the options.
pub const WINDOWS_HOOKS_CHECKED: bool = false;

/// The shell that runs a hook, by the system of the office.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookShellSystem {
    /// Linux and macOS: the login shell, which takes the POSIX form.
    Posix,
    /// Windows: PowerShell.
    Windows,
}

const WINDOWS_UNCHECKED_REASON: &str =
    "codex status hooks are not checked on Windows yet, so it runs without status hooks";
const POWERSHELL_LOGIN_SHELL_REASON: &str = "the hook shell of codex is PowerShell on this system";
const POWERSHELL_STEMS: [&str; 2] = ["pwsh", "powershell"];

/// How long a hook may run, in seconds: above the sender's own two seconds,
/// and within the three-second cap of the `Interrupt` event.
const HOOK_TIMEOUT_SECONDS: u32 = 3;

/// The place of every hook in the per-run layer of the configuration: the
/// first group, the first handler.
const HOOK_POSITION: &str = "0:0";
const PER_RUN_LAYER_FILE: &str = "/<session-flags>/config.toml";
const HASH_PREFIX: &str = "sha256:";

const POSIX_COMMAND_SUFFIX: &str = " >/dev/null 2>&1 || :";

/// An event of `codex` that the office hooks, and the label that `codex`
/// gives it in the key of a hook.
struct HookedEvent {
    name: &'static str,
    label: &'static str,
}

const HOOKED_EVENTS: [HookedEvent; 7] = [
    HookedEvent {
        name: "UserPromptSubmit",
        label: "user_prompt_submit",
    },
    HookedEvent {
        name: "PermissionRequest",
        label: "permission_request",
    },
    HookedEvent {
        name: "PostToolUse",
        label: "post_tool_use",
    },
    HookedEvent {
        name: "PreCompact",
        label: "pre_compact",
    },
    HookedEvent {
        name: "PostCompact",
        label: "post_compact",
    },
    HookedEvent {
        name: "Stop",
        label: "stop",
    },
    HookedEvent {
        name: "Interrupt",
        label: "interrupt",
    },
];

/// What the office offers a `codex` start on this system: the option value,
/// or the reason why there is none (0057 D4, D8).
#[must_use]
pub fn status_options_offer() -> StatusOptionsOffer {
    let system = if cfg!(windows) {
        HookShellSystem::Windows
    } else {
        HookShellSystem::Posix
    };
    offer_for(system, login_shell().as_deref(), WINDOWS_HOOKS_CHECKED)
}

fn offer_for(
    system: HookShellSystem,
    login_shell: Option<&Path>,
    are_windows_hooks_checked: bool,
) -> StatusOptionsOffer {
    match system {
        HookShellSystem::Windows if !are_windows_hooks_checked => {
            StatusOptionsOffer::Unavailable(WINDOWS_UNCHECKED_REASON.to_owned())
        }
        HookShellSystem::Posix if login_shell.is_some_and(is_powershell) => {
            StatusOptionsOffer::Unavailable(POWERSHELL_LOGIN_SHELL_REASON.to_owned())
        }
        _ => StatusOptionsOffer::Value(status_option_value(system)),
    }
}

fn is_powershell(shell: &Path) -> bool {
    shell
        .to_str()
        .and_then(program_stem)
        .is_some_and(|stem| POWERSHELL_STEMS.contains(&stem.as_str()))
}

/// The login shell of the account that runs the office, from the password
/// database: the shell that `codex` runs a hook with. `None` when the
/// database has no entry or this is not a Unix system.
#[cfg(unix)]
fn login_shell() -> Option<std::path::PathBuf> {
    use nix::unistd::{Uid, User};
    User::from_uid(Uid::current())
        .ok()
        .flatten()
        .map(|user| user.shell)
}

#[cfg(not(unix))]
fn login_shell() -> Option<std::path::PathBuf> {
    None
}

/// The value of the `-c` option for `system`.
#[must_use]
pub fn status_option_value(system: HookShellSystem) -> String {
    let hooks: Vec<String> = HOOKED_EVENTS
        .iter()
        .map(|event| hook_entry(event, system))
        .collect();
    let trusted: Vec<String> = HOOKED_EVENTS
        .iter()
        .map(|event| trust_entry(event, system))
        .collect();
    format!(
        "hooks={{{},state={{{}}}}}",
        hooks.join(","),
        trusted.join(",")
    )
}

fn hook_entry(event: &HookedEvent, system: HookShellSystem) -> String {
    format!(
        "{}=[{{hooks=[{{type=\"command\",command={},timeout={HOOK_TIMEOUT_SECONDS}}}]}}]",
        event.name,
        toml_string(&command_of(event, system)),
    )
}

fn trust_entry(event: &HookedEvent, system: HookShellSystem) -> String {
    format!(
        "\"{PER_RUN_LAYER_FILE}:{}:{HOOK_POSITION}\"={{trusted_hash=\"{}\"}}",
        event.label,
        trust_hash(event, system),
    )
}

/// The command of an event: it names only `OFFICE_HARNESS_CLI`, and ends
/// with exit code 0 and no output, also when the program is missing.
fn command_of(event: &HookedEvent, system: HookShellSystem) -> String {
    let name = event.name;
    match system {
        HookShellSystem::Posix => {
            format!("\"$OFFICE_HARNESS_CLI\" hook-report {name}{POSIX_COMMAND_SUFFIX}")
        }
        HookShellSystem::Windows => format!(
            "try {{ & $env:OFFICE_HARNESS_CLI hook-report {name} | Out-Null }} catch {{ }}; exit 0"
        ),
    }
}

/// The hash that `codex` computes over the identity of a hook: SHA-256 of
/// the compact JSON text, keys sorted, of the event label and the hook.
fn trust_hash(event: &HookedEvent, system: HookShellSystem) -> String {
    let identity = json!({
        "event_name": event.label,
        "hooks": [{
            "async": false,
            "command": command_of(event, system),
            "timeout": HOOK_TIMEOUT_SECONDS,
            "type": "command",
        }],
    });
    let digest = Sha256::digest(identity.to_string().as_bytes());
    let mut hash = String::from(HASH_PREFIX);
    for byte in digest {
        let _ = write!(hash, "{byte:02x}");
    }
    hash
}

/// A TOML basic string: a JSON string is one.
fn toml_string(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

#[cfg(test)]
#[path = "status_hook_options.tests.rs"]
mod tests;
