// SPDX-License-Identifier: AGPL-3.0-or-later

//! Which server does the work of an `opencode` run. The office gives each run
//! a server of its own, inside its session, so that the session's hiding
//! covers what the agent runs (0080/FR-002).

use agent_domain::services::{passes_option, without_model_options};

use super::session_presence::{OPENCODE_SERVER_FLAG, OPENCODE_STANDALONE_FLAG};

const PROGRAM: &str = "opencode";
/// The person's ways to switch the own server off (version 2.5.1): this
/// option, or one of these values of `--standalone`, attached or as the next
/// word.
const NO_STANDALONE_FLAG: &str = "--no-standalone";
const OFF_VALUES: &[&str] = &["false", "0", "no", "n", "off"];

/// The subcommands that start an agent and take the option for an own server.
const SUBCOMMANDS_WITH_OWN_SERVER: &[&str] = &["mini", "run"];

/// Options of the interactive program that take the next word as their value
/// (version 2.5.1).
const VALUE_OPTIONS: &[&str] = &[
    OPENCODE_SERVER_FLAG,
    "--session",
    "-s",
    "--prompt",
    "-p",
    "--log-level",
    "--completions",
];

/// The subcommands of version 2.5.1. Another first word is a folder to start
/// the interactive program in.
const SUBCOMMANDS: &[&str] = &[
    "upgrade",
    "update",
    "uninstall",
    "acp",
    "api",
    "debug",
    "auth",
    "mcp",
    "plugin",
    "models",
    "stats",
    "mini",
    "run",
    "session",
    "service",
    "reload",
    "machine",
    "pair",
    "serve",
];

/// The subcommand that the arguments start, if they start one.
pub(super) fn subcommand_of(arguments: &[String]) -> Option<&'static str> {
    // The value of a model option is no first word.
    let arguments = without_model_options(PROGRAM, arguments);
    let mut words = arguments.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if VALUE_OPTIONS.contains(&word) {
            words.next();
        } else if !word.starts_with('-') {
            return SUBCOMMANDS.iter().copied().find(|name| *name == word);
        }
    }
    None
}

/// Whether the office adds the option for an own server. `opencode` refuses a
/// second one, and cannot use a named server with it.
pub(super) fn needs_own_server(fixed_arguments: &[String], flags: &[String]) -> bool {
    takes_own_server(fixed_arguments)
        && !passes_either(OPENCODE_STANDALONE_FLAG, fixed_arguments, flags)
        && !passes_either(NO_STANDALONE_FLAG, fixed_arguments, flags)
        && !passes_either(OPENCODE_SERVER_FLAG, fixed_arguments, flags)
}

/// Whether a server outside the session can do the work of the run: the person
/// named one or switched the own one off, or the subcommand takes no such
/// option. The office does not call such a session hidden.
pub(super) fn works_outside_session(fixed_arguments: &[String], flags: &[String]) -> bool {
    !takes_own_server(fixed_arguments)
        || passes_either(OPENCODE_SERVER_FLAG, fixed_arguments, flags)
        || passes_either(NO_STANDALONE_FLAG, fixed_arguments, flags)
        || switches_own_server_off(fixed_arguments)
        || switches_own_server_off(flags)
}

fn switches_own_server_off(arguments: &[String]) -> bool {
    let attached = arguments.iter().filter_map(|argument| {
        argument
            .strip_prefix(OPENCODE_STANDALONE_FLAG)?
            .strip_prefix('=')
    });
    let following = arguments
        .windows(2)
        .filter(|pair| pair[0] == OPENCODE_STANDALONE_FLAG)
        .map(|pair| pair[1].as_str());
    attached
        .chain(following)
        .any(|value| OFF_VALUES.contains(&value))
}

fn takes_own_server(fixed_arguments: &[String]) -> bool {
    subcommand_of(fixed_arguments)
        .is_none_or(|subcommand| SUBCOMMANDS_WITH_OWN_SERVER.contains(&subcommand))
}

fn passes_either(option: &str, fixed_arguments: &[String], flags: &[String]) -> bool {
    passes_option(fixed_arguments, &[option]) || passes_option(flags, &[option])
}

#[cfg(test)]
#[path = "opencode_server.tests.rs"]
mod tests;
