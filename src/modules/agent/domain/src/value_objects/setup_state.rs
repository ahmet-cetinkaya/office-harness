// SPDX-License-Identifier: AGPL-3.0-or-later

//! The record of the first-run setup wizard (0078 D1): empty for "not started",
//! otherwise one JSON object with the state, the step reached, the values the
//! person typed, and the ids of what the wizard made.

use serde_json::{Map, Value};

use crate::errors::AgentError;

use super::SettingKey;

/// The largest `setup_state` text.
const SETUP_STATE_MAX_BYTES: usize = 8 * 1_024;

/// The longest single value of a setup state, in characters.
const SETUP_VALUE_MAX_CHARS: usize = 4_096;

/// What the event of a setup state that was never written names.
const NOT_STARTED: &str = "not_started";

const STATES: [&str; 3] = ["in_progress", "skipped", "done"];
const STEPS: [&str; 6] = ["welcome", "cli", "ceo", "project", "look", "done"];

const TEXT_VALUES: [&str; 8] = [
    "command",
    "ceoCommand",
    "ceoName",
    "folder",
    "projectName",
    "projectFolder",
    "teamName",
    "leadName",
];
const SWITCH_VALUES: [&str; 1] = ["startCeo"];
const MADE_IDS: [&str; 4] = ["ceoId", "projectId", "teamId", "leadId"];

/// Checks a stored setup state and returns it as given.
///
/// # Errors
/// `TooLarge` over 8 KiB; `InvalidSetupState` for text that is not the
/// documented object.
pub fn parse_setup_state(key: SettingKey, text: &str) -> Result<String, AgentError> {
    let field = key.as_str();
    if text.is_empty() {
        return Ok(String::new());
    }
    if text.len() > SETUP_STATE_MAX_BYTES {
        return Err(AgentError::TooLarge {
            field,
            max: SETUP_STATE_MAX_BYTES,
        });
    }
    let invalid = |problem: String| AgentError::InvalidSetupState { field, problem };
    let state: Map<String, Value> =
        serde_json::from_str(text).map_err(|error| invalid(error.to_string()))?;
    check_setup_state(&state).map_err(invalid)?;
    Ok(text.to_owned())
}

/// The state word and the step of a stored setup state, for the event that
/// tells every window; `not_started` and no step for the empty text.
#[must_use]
pub fn setup_position(stored: &str) -> (String, Option<String>) {
    let Ok(state) = serde_json::from_str::<Map<String, Value>>(stored) else {
        return (NOT_STARTED.to_owned(), None);
    };
    let word = |name: &str| state.get(name).and_then(Value::as_str).map(str::to_owned);
    (
        word("state").unwrap_or_else(|| NOT_STARTED.to_owned()),
        word("step"),
    )
}

fn check_setup_state(state: &Map<String, Value>) -> Result<(), String> {
    for (name, value) in state {
        match name.as_str() {
            "state" => check_word(name, value, &STATES)?,
            "step" => check_word(name, value, &STEPS)?,
            "values" => check_values(value)?,
            "made" => check_made(value)?,
            _ => return Err(format!("{name:?} is not a setup state field")),
        }
    }
    for required in ["state", "step"] {
        if !state.contains_key(required) {
            return Err(format!("{required} is missing"));
        }
    }
    Ok(())
}

fn check_word(name: &str, value: &Value, words: &[&str]) -> Result<(), String> {
    match value.as_str() {
        Some(word) if words.contains(&word) => Ok(()),
        _ => Err(format!("{name} must be one of {}", words.join(", "))),
    }
}

fn check_values(value: &Value) -> Result<(), String> {
    let values = value.as_object().ok_or("values must be an object")?;
    for (name, value) in values {
        if SWITCH_VALUES.contains(&name.as_str()) {
            if !value.is_boolean() {
                return Err(format!("{name} must be true or false"));
            }
        } else if TEXT_VALUES.contains(&name.as_str()) {
            check_text(name, value)?;
        } else {
            return Err(format!("{name:?} is not a setup value"));
        }
    }
    Ok(())
}

fn check_made(value: &Value) -> Result<(), String> {
    let made = value.as_object().ok_or("made must be an object")?;
    for (name, id) in made {
        if !MADE_IDS.contains(&name.as_str()) {
            return Err(format!("{name:?} is not a made id"));
        }
        if !id.is_null() {
            check_text(name, id)?;
        }
    }
    Ok(())
}

fn check_text(name: &str, value: &Value) -> Result<(), String> {
    let text = value
        .as_str()
        .ok_or_else(|| format!("{name} must be text"))?;
    if text.chars().count() > SETUP_VALUE_MAX_CHARS {
        return Err(format!(
            "{name} must be at most {SETUP_VALUE_MAX_CHARS} characters"
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "setup_state.tests.rs"]
mod tests;
