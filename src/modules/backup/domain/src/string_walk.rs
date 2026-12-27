// SPDX-License-Identifier: AGPL-3.0-or-later

//! Walks over the strings of a document. A walk copies one record at a time
//! (a template body not at all), and names the place of a string only when it
//! is found, so a file with long keys or many items costs one pass (FR-004).

use serde::Serialize;
use serde_json::Value;

use crate::records::OfficeDocument;
use crate::refusal::{Refusal, shown_name};

/// Where a string sits: the record (`agents[3]`, `settings`, `document`) and
/// the field path inside it.
#[derive(Debug, PartialEq, Eq)]
pub struct Location {
    pub record: String,
    pub field: String,
}

enum Step<'a> {
    Key(&'a str),
    Index(usize),
}

/// The place of the first string of the document for which `is_found` holds.
///
/// # Errors
/// A `Refusal` when a record cannot be walked, which a document made of this
/// crate's own types never causes.
pub fn first_string_where(
    document: &OfficeDocument,
    is_found: &mut impl FnMut(&str) -> bool,
) -> Result<Option<Location>, Refusal> {
    if is_found(&document.format) {
        return Ok(Some(location("document".to_owned(), "format".to_owned())));
    }
    if let Some(found) = in_record(&document.settings, "settings", is_found)? {
        return Ok(Some(found));
    }
    let lists = [
        in_list(&document.projects, "projects", is_found)?,
        in_list(&document.agents, "agents", is_found)?,
        in_list(&document.teams, "teams", is_found)?,
        in_templates(document, is_found),
        in_list(&document.schedules, "schedules", is_found)?,
        in_list(&document.cards, "cards", is_found)?,
        in_list(&document.tasks, "tasks", is_found)?,
        in_list(&document.task_sessions, "task_sessions", is_found)?,
        in_list(&document.memory_entries, "memory_entries", is_found)?,
    ];
    Ok(lists.into_iter().flatten().next())
}

/// Calls `visit` on every string of the tree, for a pass that changes them.
pub fn for_each_string_mut(value: &mut Value, visit: &mut impl FnMut(&mut String)) {
    match value {
        Value::String(text) => visit(text),
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| for_each_string_mut(item, visit)),
        Value::Object(entries) => entries
            .values_mut()
            .for_each(|item| for_each_string_mut(item, visit)),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

fn in_list<T: Serialize>(
    records: &[T],
    section: &str,
    is_found: &mut impl FnMut(&str) -> bool,
) -> Result<Option<Location>, Refusal> {
    for (index, record) in records.iter().enumerate() {
        let tree = serde_json::to_value(record).map_err(|_| unreadable())?;
        if let Some(field) = field_where(&tree, is_found) {
            return Ok(Some(location(format!("{section}[{index}]"), field)));
        }
    }
    Ok(None)
}

fn in_record<T: Serialize>(
    record: &T,
    name: &str,
    is_found: &mut impl FnMut(&str) -> bool,
) -> Result<Option<Location>, Refusal> {
    let tree = serde_json::to_value(record).map_err(|_| unreadable())?;
    Ok(field_where(&tree, is_found).map(|field| location(name.to_owned(), field)))
}

/// Templates are walked in place: the body is already a tree.
fn in_templates(
    document: &OfficeDocument,
    is_found: &mut impl FnMut(&str) -> bool,
) -> Option<Location> {
    document
        .templates
        .iter()
        .enumerate()
        .find_map(|(index, template)| {
            let field = if is_found(&template.name) {
                Some("name".to_owned())
            } else {
                field_where(&template.body, is_found).map(|path| join("body", &path))
            };
            field.map(|field| location(format!("templates[{index}]"), field))
        })
}

/// The field path of the first string of the tree for which `is_found`
/// holds.
fn field_where(value: &Value, is_found: &mut impl FnMut(&str) -> bool) -> Option<String> {
    let mut path = Vec::new();
    walk(value, &mut path, is_found).then(|| rendered(&path))
}

fn walk<'a>(
    value: &'a Value,
    path: &mut Vec<Step<'a>>,
    is_found: &mut impl FnMut(&str) -> bool,
) -> bool {
    match value {
        Value::String(text) => is_found(text),
        Value::Array(items) => items.iter().enumerate().any(|(index, item)| {
            path.push(Step::Index(index));
            let found = walk(item, path, is_found);
            if !found {
                path.pop();
            }
            found
        }),
        Value::Object(entries) => entries.iter().any(|(key, item)| {
            path.push(Step::Key(key));
            let found = walk(item, path, is_found);
            if !found {
                path.pop();
            }
            found
        }),
        Value::Null | Value::Bool(_) | Value::Number(_) => false,
    }
}

/// A key may come from the file (a template body), so each is shortened and
/// escaped.
fn rendered(path: &[Step<'_>]) -> String {
    path.iter().fold(String::new(), |field, step| match step {
        Step::Key(key) => join(&field, &shown_name(key)),
        Step::Index(index) => format!("{field}[{index}]"),
    })
}

fn join(field: &str, key: &str) -> String {
    if field.is_empty() {
        key.to_owned()
    } else {
        format!("{field}.{key}")
    }
}

fn location(record: String, field: String) -> Location {
    Location { record, field }
}

fn unreadable() -> Refusal {
    Refusal::new("document", "-", "the document could not be read")
}

#[cfg(test)]
#[path = "string_walk.tests.rs"]
mod tests;
