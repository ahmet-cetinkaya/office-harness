// SPDX-License-Identifier: AGPL-3.0-or-later

//! Which server does the work of an `opencode` run. The office gives each run
//! a server of its own, inside its session, so that the session's hiding
//! covers what the agent runs (0080/FR-002).

use agent_domain::services::{passes_option, without_model_options};

use super::session_presence::{OPENCODE_SERVER_FLAG, OPENCODE_STANDALONE_FLAG};

const PROGRAM: &str = "opencode";
/// After this word the program reads every word as text.
const END_OF_OPTIONS: &str = "--";
/// The person's ways to switch the own server off (version 2.5.1): this
/// option, or a value of `--standalone` that does not switch it on.
const NO_STANDALONE_FLAG: &str = "--no-standalone";
const ON_VALUES: &[&str] = &["true", "1", "yes", "y", "on"];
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
    // Of older versions: it joins a server that already runs.
    "attach",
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
    let (command, additions) = (options_of(fixed_arguments), options_of(flags));
    takes_own_server(command)
        && !passes_either(OPENCODE_STANDALONE_FLAG, command, additions)
        && !passes_either(NO_STANDALONE_FLAG, command, additions)
        && !passes_either(OPENCODE_SERVER_FLAG, command, additions)
}

/// Whether a server outside the session can do the work of the run: the person
/// named one or switched the own one off, the subcommand takes no such option,
/// or a `--` in the command puts the office's option behind it, where it is
/// none. The office does not call such a session hidden.
pub(super) fn works_outside_session(fixed_arguments: &[String], flags: &[String]) -> bool {
    let (command, additions) = (options_of(fixed_arguments), options_of(flags));
    command.len() < fixed_arguments.len()
        || !takes_own_server(command)
        || passes_either(OPENCODE_SERVER_FLAG, command, additions)
        || passes_either(NO_STANDALONE_FLAG, command, additions)
        || may_switch_own_server_off(command)
        || may_switch_own_server_off(additions)
}

/// The words that the program reads as options; after a `--` every word is
/// text.
pub(super) fn options_of(arguments: &[String]) -> &[String] {
    let end = arguments
        .iter()
        .position(|argument| argument == END_OF_OPTIONS)
        .unwrap_or(arguments.len());
    &arguments[..end]
}

/// An attached value that is not a known "on" may switch the server off; the
/// next word counts only when it is an "off", because it can be a folder.
fn may_switch_own_server_off(arguments: &[String]) -> bool {
    let is_one_of = |values: &[&str], word: &str| values.contains(&word.to_lowercase().as_str());
    let attached_is_not_on = arguments.iter().any(|argument| {
        argument
            .strip_prefix(OPENCODE_STANDALONE_FLAG)
            .and_then(|rest| rest.strip_prefix('='))
            .is_some_and(|value| !is_one_of(ON_VALUES, value))
    });
    let next_word_is_off = arguments
        .windows(2)
        .any(|pair| pair[0] == OPENCODE_STANDALONE_FLAG && is_one_of(OFF_VALUES, &pair[1]));
    attached_is_not_on || next_word_is_off
}

fn takes_own_server(command: &[String]) -> bool {
    subcommand_of(command)
        .is_none_or(|subcommand| SUBCOMMANDS_WITH_OWN_SERVER.contains(&subcommand))
}

fn passes_either(option: &str, command: &[String], additions: &[String]) -> bool {
    passes_option(command, &[option]) || passes_option(additions, &[option])
}

#[cfg(test)]
#[path = "opencode_server.tests.rs"]
mod tests;
