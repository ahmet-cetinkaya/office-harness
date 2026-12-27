// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Map, Value};

pub(super) type FieldMap = Map<String, Value>;

pub(super) fn check_names(fields: &FieldMap, known: &[&str]) -> Result<(), String> {
    const NAME_MAX_CHARS: usize = 64;
    match fields.keys().find(|name| !known.contains(&name.as_str())) {
        Some(name) => {
            let name: String = name.chars().take(NAME_MAX_CHARS).collect();
            Err(format!("the request does not take the field {name:?}"))
        }
        None => Ok(()),
    }
}

pub(super) fn required_text(fields: &FieldMap, name: &str) -> Result<String, String> {
    optional_text(fields, name)?.ok_or_else(|| format!("{name} is required"))
}

pub(super) fn optional_text(fields: &FieldMap, name: &str) -> Result<Option<String>, String> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{name} must be text")),
    }
}
