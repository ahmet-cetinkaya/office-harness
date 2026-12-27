// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::ContentDraft;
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

pub(super) fn draft(fields: &FieldMap) -> Result<ContentDraft, String> {
    Ok(ContentDraft {
        title: required_text(fields, "title")?,
        text: required_text(fields, "text")?,
        kind: required_text(fields, "kind")?,
        source: optional_text(fields, "source")?,
    })
}

pub(super) fn version(fields: &FieldMap) -> Result<u32, String> {
    fields
        .get("version")
        .and_then(Value::as_u64)
        .and_then(|version| u32::try_from(version).ok())
        .ok_or_else(|| "version must be the number of the version that you read".to_owned())
}
