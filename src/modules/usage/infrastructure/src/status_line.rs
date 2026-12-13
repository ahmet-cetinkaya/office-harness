// SPDX-License-Identifier: AGPL-3.0-or-later

//! The parser of one status line body. It keeps the session id (in the one
//! form of `is_cli_session_id`) and the context share, and drops every other
//! field, among them `transcript_path`, the working folder, and the cost.

use serde_json::Value;
use usage_application::common::interfaces::{Field, StatusLineData};
use usage_domain::is_cli_session_id;

const SESSION_ID_FIELD: &str = "session_id";
const CONTEXT_WINDOW_FIELD: &str = "context_window";
const USED_PERCENTAGE_FIELD: &str = "used_percentage";
const MIN_SHARE: f64 = 0.0;
const MAX_SHARE: f64 = 100.0;

/// The kept fields of a status line body. A body that is not a JSON object
/// has no id and a context share in a form the office does not know. No error
/// text is made, so nothing of the body can reach a log through it.
#[must_use]
pub fn read_status_line(body: &[u8]) -> StatusLineData {
    let Ok(Value::Object(fields)) = serde_json::from_slice::<Value>(body) else {
        return StatusLineData {
            cli_session_id: None,
            context_share: Field::UnknownForm,
        };
    };
    StatusLineData {
        cli_session_id: fields
            .get(SESSION_ID_FIELD)
            .and_then(Value::as_str)
            .filter(|id| is_cli_session_id(id))
            .map(str::to_owned),
        context_share: context_share(fields.get(CONTEXT_WINDOW_FIELD)),
    }
}

fn context_share(window: Option<&Value>) -> Field<f64> {
    let Some(window) = window else {
        return Field::Absent;
    };
    match window {
        Value::Null => Field::Absent,
        Value::Object(fields) => match fields.get(USED_PERCENTAGE_FIELD) {
            None | Some(Value::Null) => Field::Absent,
            Some(Value::Number(number)) => number
                .as_f64()
                .filter(|share| (MIN_SHARE..=MAX_SHARE).contains(share))
                .map_or(Field::UnknownForm, Field::Value),
            Some(_) => Field::UnknownForm,
        },
        _ => Field::UnknownForm,
    }
}

#[cfg(test)]
#[path = "status_line.tests.rs"]
mod tests;
