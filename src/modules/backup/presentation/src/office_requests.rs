// SPDX-License-Identifier: AGPL-3.0-or-later

//! The requests of the office export and import (contracts/office-requests.md):
//! the kinds, the fields each takes and no others, and the shape of each
//! answer.

use backup_application::{ExportNotice, ExportPrepared, MemoryLeftOut, MemorySummary};
use backup_domain::Counts;
use serde_json::{Map, Value, json};
use wire::Request;

use crate::office_errors::HandlerError;

/// The request types of this module start with one of these. `office.actions`
/// is the hold module's, so the prefix is never just `office.`.
pub const REQUEST_PREFIXES: [&str; 2] = ["office.export.", "office.import."];

pub(crate) const EXPORT_PREPARE: &str = "office.export.prepare";
pub(crate) const EXPORT_CHUNK: &str = "office.export.chunk";
pub(crate) const EXPORT_DONE: &str = "office.export.done";
pub(crate) const EXPORT_CANCEL: &str = "office.export.cancel";
pub(crate) const IMPORT_CHUNK: &str = "office.import.chunk";
pub(crate) const IMPORT_PREVIEW: &str = "office.import.preview";
pub(crate) const IMPORT_PREVIEW_PAGE: &str = "office.import.preview_page";
pub(crate) const IMPORT_CONFIRM: &str = "office.import.confirm";
pub(crate) const IMPORT_RESULT_PAGE: &str = "office.import.result_page";
pub(crate) const IMPORT_CANCEL: &str = "office.import.cancel";

/// True for the requests that this module answers.
#[must_use]
pub fn handles(kind: &str) -> bool {
    REQUEST_PREFIXES
        .iter()
        .any(|prefix| kind.starts_with(prefix))
}

fn known_fields(kind: &str) -> &'static [&'static str] {
    match kind {
        EXPORT_CHUNK => &["export_id", "index"],
        EXPORT_DONE | EXPORT_CANCEL => &["export_id"],
        IMPORT_CHUNK => &["upload_id", "index", "data", "last"],
        IMPORT_PREVIEW => &["upload_id"],
        IMPORT_PREVIEW_PAGE | IMPORT_RESULT_PAGE => &["import_id", "index"],
        IMPORT_CONFIRM => &["import_id"],
        IMPORT_CANCEL => &["upload_id", "import_id"],
        _ => &[],
    }
}

/// Refuses a field that the request does not take, so a misspelt `export_id`
/// never acts on a slot.
///
/// # Errors
/// `<field> is not a field of <request>`.
pub fn refuse_unknown_fields(request: &Request) -> Result<(), HandlerError> {
    let known = known_fields(&request.kind);
    match request
        .fields
        .keys()
        .find(|field| !known.contains(&field.as_str()))
    {
        Some(field) => Err(HandlerError::invalid_field(format!(
            "{field} is not a field of {}",
            request.kind
        ))),
        None => Ok(()),
    }
}

/// The body of a request, read field by field so that every failure names
/// the field.
pub(crate) struct Fields<'a>(pub &'a Map<String, Value>);

impl Fields<'_> {
    pub(crate) fn required_text(&self, name: &str) -> Result<String, HandlerError> {
        self.optional_text(name)?
            .ok_or_else(|| HandlerError::invalid_field(format!("{name} is required")))
    }

    /// A `null` counts as absent.
    pub(crate) fn optional_text(&self, name: &str) -> Result<Option<String>, HandlerError> {
        match self.0.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(HandlerError::invalid_field(format!("{name} must be text"))),
        }
    }

    pub(crate) fn required_index(&self, name: &str) -> Result<usize, HandlerError> {
        self.0
            .get(name)
            .and_then(Value::as_u64)
            .and_then(|index| usize::try_from(index).ok())
            .ok_or_else(|| {
                HandlerError::invalid_field(format!("{name} must be a whole number, 0 or more"))
            })
    }

    pub(crate) fn required_flag(&self, name: &str) -> Result<bool, HandlerError> {
        self.0
            .get(name)
            .and_then(Value::as_bool)
            .ok_or_else(|| HandlerError::invalid_field(format!("{name} must be true or false")))
    }
}

pub(crate) fn counts_json(counts: &Counts) -> Value {
    json!({
        "projects": counts.projects,
        "agents": counts.agents,
        "teams": counts.teams,
        "templates": counts.templates,
        "schedules": counts.schedules,
        "cards": counts.cards,
        "tasks": counts.tasks,
        "task_sessions": counts.task_sessions,
        "memory_entries": counts.memory_entries,
    })
}

pub(crate) fn memory_json(memory: &MemorySummary) -> Value {
    json!({
        "pinned_titles": memory.pinned_titles,
        "left_out": memory.left_out.map(MemoryLeftOut::as_str),
    })
}

fn notice_json(notice: &ExportNotice) -> Value {
    json!({
        "not_held": notice.not_held,
        "environment_values_emptied": notice.environment_values_emptied,
        "placeholders_made_nameless": notice.placeholders_made_nameless,
        "written_as_is": notice.written_as_is,
    })
}

pub(crate) fn prepared_json(prepared: &ExportPrepared) -> Value {
    json!({
        "export_id": prepared.export_id,
        "size_bytes": prepared.size_bytes,
        "notice": notice_json(&prepared.notice),
        "counts": counts_json(&prepared.counts),
        "memory": memory_json(&prepared.memory),
    })
}
