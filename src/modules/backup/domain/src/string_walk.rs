// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::Value;

/// Where a string sits: the record (`agents[3]`, `settings`, `document`) and
/// the field path inside it.
pub struct Location {
    pub record: String,
    pub field: String,
}

/// Calls `visit` on every string value of the document tree (keys are fixed
/// by the format and are not visited).
pub fn for_each_string(root: &mut Value, visit: &mut impl FnMut(&Location, &mut String)) {
    let Value::Object(sections) = root else {
        return;
    };
    for (section, content) in sections.iter_mut() {
        match content {
            Value::Array(records) => {
                for (index, record) in records.iter_mut().enumerate() {
                    walk(record, &format!("{section}[{index}]"), "", visit);
                }
            }
            Value::String(_) => walk(content, "document", section, visit),
            other => walk(other, section, "", visit),
        }
    }
}

fn walk(
    value: &mut Value,
    record: &str,
    field: &str,
    visit: &mut impl FnMut(&Location, &mut String),
) {
    match value {
        Value::String(text) => visit(
            &Location {
                record: record.to_owned(),
                field: field.to_owned(),
            },
            text,
        ),
        Value::Array(items) => {
            for (index, item) in items.iter_mut().enumerate() {
                walk(item, record, &format!("{field}[{index}]"), visit);
            }
        }
        Value::Object(entries) => {
            for (key, item) in entries.iter_mut() {
                let path = if field.is_empty() {
                    key.clone()
                } else {
                    format!("{field}.{key}")
                };
                walk(item, record, &path, visit);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
