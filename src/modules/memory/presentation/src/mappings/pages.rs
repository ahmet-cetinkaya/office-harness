// SPDX-License-Identifier: AGPL-3.0-or-later

//! Answers that can be larger than one message (0101 contract, Pages).

use serde_json::{Map, Value, json};
use wire::PAGE_BYTES;

/// One part of a long answer, with the key that names it in `after`.
pub(crate) struct Part {
    pub key: String,
    pub value: Value,
}

/// The parts after `after`, as many as fit, under `field` beside the fields of
/// `head`. A key that is not there any more gets no parts: the memory changed,
/// and the revision in `head` tells the window to start again.
pub(crate) fn page(head: Value, field: &str, parts: Vec<Part>, after: Option<&str>) -> Value {
    let start = match after {
        None => 0,
        Some(after) => parts
            .iter()
            .position(|part| part.key == after)
            .map_or(parts.len(), |found| found + 1),
    };
    let mut answer = match head {
        Value::Object(fields) => fields,
        _ => Map::new(),
    };
    let mut free_bytes = PAGE_BYTES.saturating_sub(json_bytes(&json!(answer)));
    let mut shown: Vec<Value> = Vec::new();
    let mut last_key = None;
    let mut next = None;
    for part in parts.into_iter().skip(start) {
        // One more for the comma.
        let needed = json_bytes(&part.value) + 1;
        if needed > free_bytes && last_key.is_some() {
            next = last_key.take();
            break;
        }
        free_bytes = free_bytes.saturating_sub(needed);
        last_key = Some(part.key);
        shown.push(part.value);
    }
    answer.insert(field.to_owned(), Value::Array(shown));
    answer.insert("next".to_owned(), json!(next));
    Value::Object(answer)
}

fn json_bytes(value: &Value) -> usize {
    value.to_string().len()
}

#[cfg(test)]
#[path = "pages.tests.rs"]
mod tests;
