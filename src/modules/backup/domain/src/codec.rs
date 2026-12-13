// SPDX-License-Identifier: AGPL-3.0-or-later

//! The text form of the export file: pretty JSON in fixed key order (so two
//! exports of one office are equal byte for byte) and a strict reader.

use serde::de::DeserializeOwned;
use serde_json::{Map, Value, error::Category};

use crate::format::{FORMAT_NAME, FORMAT_VERSION, MAX_FILE_BYTES};
use crate::records::{Counts, OfficeDocument};
use crate::refusal::Refusal;

const KNOWN_SECTIONS: [&str; 12] = [
    "format",
    "version",
    "counts",
    "settings",
    "projects",
    "agents",
    "teams",
    "templates",
    "schedules",
    "cards",
    "tasks",
    "task_sessions",
];
const DOCUMENT: &str = "document";
const UNLOCATED_FIELD: &str = "(a field of the record)";
const MAX_NAMED_FIELD_CHARS: usize = 64;

/// The file text of a document.
///
/// # Errors
/// A `Refusal` when the document cannot be written as text.
pub fn write(document: &OfficeDocument) -> Result<String, Refusal> {
    let mut text = serde_json::to_string_pretty(document)
        .map_err(|_| Refusal::new(DOCUMENT, "-", "the document could not be written as text"))?;
    text.push('\n');
    Ok(text)
}

/// Refuses a size over `MAX_FILE_BYTES`. The size is a number, not a value of
/// the file.
///
/// # Errors
/// A `Refusal` naming the limit.
pub fn check_size(size_bytes: usize) -> Result<(), Refusal> {
    if size_bytes > MAX_FILE_BYTES {
        return Err(Refusal::new(
            "file",
            "size",
            format!("the file is larger than the limit of {MAX_FILE_BYTES} bytes"),
        ));
    }
    Ok(())
}

/// Reads a file: size, text, header alone, then the strict parse and the
/// count check. The other structural checks are `structural_checks::check`.
///
/// # Errors
/// A `Refusal` for the first thing that is wrong.
pub fn read(bytes: &[u8]) -> Result<OfficeDocument, Refusal> {
    check_size(bytes.len())?;
    let text = std::str::from_utf8(bytes)
        .map_err(|_| Refusal::new("file", "content", "the file is not text"))?;
    let mut sections = read_object(text)?;
    check_header(&sections)?;
    refuse_unknown_sections(&sections)?;
    let document = OfficeDocument {
        format: FORMAT_NAME.to_owned(),
        version: FORMAT_VERSION,
        counts: read_record(take(&mut sections, "counts")?, "counts")?,
        settings: read_record(take(&mut sections, "settings")?, "settings")?,
        projects: read_list(&mut sections, "projects")?,
        agents: read_list(&mut sections, "agents")?,
        teams: read_list(&mut sections, "teams")?,
        templates: read_list(&mut sections, "templates")?,
        schedules: read_list(&mut sections, "schedules")?,
        cards: read_list(&mut sections, "cards")?,
        tasks: read_list(&mut sections, "tasks")?,
        task_sessions: read_list(&mut sections, "task_sessions")?,
    };
    check_counts(&document)?;
    Ok(document)
}

fn read_object(text: &str) -> Result<Map<String, Value>, Refusal> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(sections)) => Ok(sections),
        Ok(_) => Err(Refusal::new(
            DOCUMENT,
            "-",
            "the file is not an office export file",
        )),
        Err(error) if error.classify() == Category::Eof => Err(Refusal::new(
            DOCUMENT,
            "-",
            "the file ends before the document does",
        )),
        Err(error) => Err(Refusal::new(
            DOCUMENT,
            "-",
            format!(
                "the file is not JSON (line {}, column {})",
                error.line(),
                error.column()
            ),
        )),
    }
}

/// The header is judged before any other key, so a newer version is refused as
/// a newer version and not as an unknown field.
fn check_header(sections: &Map<String, Value>) -> Result<(), Refusal> {
    if sections.get("format").and_then(Value::as_str) != Some(FORMAT_NAME) {
        return Err(Refusal::new(
            DOCUMENT,
            "format",
            "the file is not an office export file",
        ));
    }
    let Some(version) = sections.get("version").and_then(Value::as_u64) else {
        return Err(Refusal::new(
            DOCUMENT,
            "version",
            "the format version is not a whole number",
        ));
    };
    if version != u64::from(FORMAT_VERSION) {
        return Err(Refusal::new(
            DOCUMENT,
            "version",
            format!("format version {version}; this build reads {FORMAT_VERSION}"),
        ));
    }
    Ok(())
}

fn refuse_unknown_sections(sections: &Map<String, Value>) -> Result<(), Refusal> {
    match sections
        .keys()
        .find(|key| !KNOWN_SECTIONS.contains(&key.as_str()))
    {
        Some(key) => Err(Refusal::new(DOCUMENT, shortened(key), "unknown field")),
        None => Ok(()),
    }
}

fn take(sections: &mut Map<String, Value>, name: &str) -> Result<Value, Refusal> {
    sections
        .remove(name)
        .ok_or_else(|| Refusal::new(DOCUMENT, name, "missing field"))
}

fn read_list<T: DeserializeOwned>(
    sections: &mut Map<String, Value>,
    name: &str,
) -> Result<Vec<T>, Refusal> {
    let Value::Array(items) = take(sections, name)? else {
        return Err(Refusal::new(DOCUMENT, name, "must be a list"));
    };
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| read_record(item, &format!("{name}[{index}]")))
        .collect()
}

fn read_record<T: DeserializeOwned>(value: Value, record: &str) -> Result<T, Refusal> {
    serde_json::from_value(value).map_err(|error| refusal_of(record, &error))
}

/// A refusal from a parse error. The error text may quote a value of the
/// file, so only the name of an unknown or missing field is taken from it.
fn refusal_of(record: &str, error: &serde_json::Error) -> Refusal {
    let message = error.to_string();
    for (prefix, reason) in [
        ("unknown field `", "unknown field"),
        ("missing field `", "missing field"),
    ] {
        if let Some(rest) = message.strip_prefix(prefix) {
            let name = rest.split("`, ").next().unwrap_or_default();
            let name = name.strip_suffix('`').unwrap_or(name);
            return Refusal::new(record, shortened(name), reason);
        }
    }
    Refusal::new(record, UNLOCATED_FIELD, "wrong type or value")
}

fn shortened(name: &str) -> String {
    name.chars().take(MAX_NAMED_FIELD_CHARS).collect()
}

fn check_counts(document: &OfficeDocument) -> Result<(), Refusal> {
    let stated = &document.counts;
    let actual = Counts::of(document);
    let pairs = [
        ("projects", stated.projects, actual.projects),
        ("agents", stated.agents, actual.agents),
        ("teams", stated.teams, actual.teams),
        ("templates", stated.templates, actual.templates),
        ("schedules", stated.schedules, actual.schedules),
        ("cards", stated.cards, actual.cards),
        ("tasks", stated.tasks, actual.tasks),
        ("task_sessions", stated.task_sessions, actual.task_sessions),
    ];
    match pairs.iter().find(|(_, stated, actual)| stated != actual) {
        Some((name, _, _)) => Err(Refusal::new(
            "counts",
            *name,
            "the count does not match the records of the file",
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
#[path = "codec.tests.rs"]
mod tests;
