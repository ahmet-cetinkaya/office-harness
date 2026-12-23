// SPDX-License-Identifier: AGPL-3.0-or-later

//! The model of an `opencode` command (0103/FR-009). The interactive program
//! has no option for it, so the office takes the option out of the arguments
//! and passes the model in the inline configuration of that run. A background
//! service that already runs ignores that configuration, so the run gets a
//! server of its own.

use agent_domain::services::{passes_option, read_model_choice, without_model_options};
use serde_json::{Map, Value};

use super::session_presence::{OPENCODE_SERVER_FLAG, OPENCODE_STANDALONE_FLAG};

pub(super) const INLINE_CONFIGURATION: &str = "OPENCODE_CONFIG_CONTENT";
const PROGRAM: &str = "opencode";
const LEVEL_SEPARATOR: char = '#';
const MODEL_FIELD: &str = "model";

/// Options of the interactive program that take the next word as their value
/// (version 2.5.1).
const VALUE_OPTIONS: &[&str] = &[
    "--server",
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

/// The fixed arguments of a run without their model option, and the model
/// that the option named.
pub(super) struct ModelRun {
    pub arguments: Vec<String>,
    /// `provider/name`, with `#level` when the option holds a level.
    pub model: Option<String>,
}

impl ModelRun {
    /// A command that starts a subcommand stays as it is typed.
    pub fn of(fixed_arguments: &[String]) -> Self {
        let arguments = without_model_options(PROGRAM, fixed_arguments);
        if starts_subcommand(&arguments) {
            return Self {
                arguments: fixed_arguments.to_vec(),
                model: None,
            };
        }
        Self {
            arguments,
            model: chosen_model(fixed_arguments),
        }
    }
}

/// Whether the run has a server of its own, which no other process reaches:
/// the person asked for it, or the office does because of the model. A named
/// server is not the run's own.
pub(super) fn runs_own_server(fixed_arguments: &[String], flags: &[String]) -> bool {
    passes_either(OPENCODE_STANDALONE_FLAG, fixed_arguments, flags)
        || needs_own_server(fixed_arguments, flags)
}

/// Whether the office adds the option for an own server. `opencode` refuses a
/// second one, and cannot use a named server with it.
pub(super) fn needs_own_server(fixed_arguments: &[String], flags: &[String]) -> bool {
    ModelRun::of(fixed_arguments).model.is_some()
        && !passes_either(OPENCODE_STANDALONE_FLAG, fixed_arguments, flags)
        && !passes_either(OPENCODE_SERVER_FLAG, fixed_arguments, flags)
}

fn passes_either(option: &str, fixed_arguments: &[String], flags: &[String]) -> bool {
    passes_option(fixed_arguments, &[option]) || passes_option(flags, &[option])
}

fn chosen_model(fixed_arguments: &[String]) -> Option<String> {
    let choice = read_model_choice(PROGRAM, fixed_arguments);
    let name = choice.model?.value?;
    Some(match choice.level.and_then(|level| level.value) {
        Some(level) => format!("{name}{LEVEL_SEPARATOR}{level}"),
        None => name,
    })
}

fn starts_subcommand(arguments: &[String]) -> bool {
    let mut words = arguments.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if VALUE_OPTIONS.contains(&word) {
            words.next();
        } else if !word.starts_with('-') {
            return SUBCOMMANDS.contains(&word);
        }
    }
    false
}

/// The inline configuration that sets `model` and keeps every other part of
/// `configuration` in its order, because the order of the permission rules of
/// `opencode` matters. Of two equal keys, `opencode` takes the last.
///
/// # Errors
/// The reason, without the value, when `configuration` is no JSON object with
/// optional comments and trailing commas.
pub(super) fn configuration_with_model(
    configuration: Option<&str>,
    model: &str,
) -> Result<String, String> {
    let json = plain_json(configuration.unwrap_or_default());
    let json = if json.trim().is_empty() {
        "{}"
    } else {
        json.trim()
    };
    let members: Map<String, Value> = serde_json::from_str(json).map_err(|_| unreadable())?;
    let open_object = json.strip_suffix('}').ok_or_else(unreadable)?;
    let comma = if members.is_empty() { "" } else { "," };
    let model = Value::from(model);
    Ok(format!("{open_object}{comma}\"{MODEL_FIELD}\":{model}}}"))
}

fn unreadable() -> String {
    format!(
        "the variable {INLINE_CONFIGURATION} is not a JSON object, so the model of the command \
         cannot be added to it. Correct the variable, or set the model to Program default."
    )
}

/// `text` without the comments and the trailing commas that `opencode`
/// allows. Text inside strings stays.
fn plain_json(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    // Where a comma stands that has had no value after it yet.
    let mut open_comma: Option<usize> = None;
    let mut rest = text;
    while let Some(character) = rest.chars().next() {
        let length = match character {
            '"' => string_length(rest),
            '/' => comment_length(rest),
            _ => None,
        };
        if character == '/'
            && let Some(length) = length
        {
            // A comment separates two words, as a space does.
            plain.push(' ');
            rest = &rest[length..];
            continue;
        }
        if matches!(character, '}' | ']')
            && let Some(comma) = open_comma
        {
            plain.remove(comma);
        }
        if character == ',' && !plain.trim_end().ends_with(['{', '[']) {
            open_comma = Some(plain.len());
        } else if !character.is_whitespace() {
            open_comma = None;
        }
        let taken = length.unwrap_or(character.len_utf8());
        plain.push_str(&rest[..taken]);
        rest = &rest[taken..];
    }
    plain
}

/// The length of the string at the start of `text`, or `None` when it does
/// not end.
fn string_length(text: &str) -> Option<usize> {
    let mut is_escaped = false;
    text.char_indices().skip(1).find_map(|(index, character)| {
        let ends = character == '"' && !is_escaped;
        is_escaped = character == '\\' && !is_escaped;
        ends.then_some(index + 1)
    })
}

/// The length of the comment at the start of `text`, or `None` when there is
/// none or it does not end.
fn comment_length(text: &str) -> Option<usize> {
    if text.starts_with("//") {
        return Some(text.find('\n').unwrap_or(text.len()));
    }
    let body = text.strip_prefix("/*")?;
    Some("/*".len() + body.find("*/")? + "*/".len())
}

#[cfg(test)]
#[path = "opencode_model.tests.rs"]
mod tests;
