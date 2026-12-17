// SPDX-License-Identifier: AGPL-3.0-or-later

//! The chunk and page loops of the office backup (0061 D6). The file text
//! moves between the core and the server only: the core sends the import in
//! chunks, pulls the export in chunks, and joins the pages of the preview and
//! of the result, so no message passes the frame limit and the webview never
//! holds the file text.

use std::future::Future;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Map, Value, json};
use wire::{CHUNK_BYTES, MAX_FILE_BYTES};

use crate::api_error::{ApiError, OFFICE_FILE_FAILED};
use crate::connection::Connection;

pub const EXPORT_CHUNK: &str = "office.export.chunk";
pub const IMPORT_CHUNK: &str = "office.import.chunk";
pub const IMPORT_PREVIEW: &str = "office.import.preview";
pub const IMPORT_PREVIEW_PAGE: &str = "office.import.preview_page";
pub const IMPORT_CONFIRM: &str = "office.import.confirm";
pub const IMPORT_RESULT_PAGE: &str = "office.import.result_page";

/// The prefixes of the office transfer kinds. The core sends every one of
/// them except `WEBVIEW_OFFICE_KINDS`, so a new kind stays with the core.
pub const OFFICE_TRANSFER_PREFIXES: [&str; 2] = ["office.export.", "office.import."];

/// The office transfer kinds that carry no file text, which the webview may
/// send.
pub const WEBVIEW_OFFICE_KINDS: [&str; 4] = [
    "office.export.prepare",
    "office.export.done",
    "office.export.cancel",
    "office.import.cancel",
];

/// True for an office transfer kind that only the core sends.
#[must_use]
pub fn is_core_only_kind(kind: &str) -> bool {
    OFFICE_TRANSFER_PREFIXES
        .iter()
        .any(|prefix| kind.starts_with(prefix))
        && !WEBVIEW_OFFICE_KINDS.contains(&kind)
}

/// The confirm answer carries page 0 of the result itself.
const FIRST_RESULT_PAGE_PULLED: u64 = 1;

/// Where the loops send their requests: the connection, or a test office.
pub trait OfficeRequests {
    fn send(
        &self,
        kind: &str,
        fields: Value,
    ) -> impl Future<Output = Result<Value, ApiError>> + Send;
}

impl OfficeRequests for Connection {
    async fn send(&self, kind: &str, fields: Value) -> Result<Value, ApiError> {
        let fields = match fields {
            Value::Object(fields) => fields,
            _ => Map::new(),
        };
        self.request(kind.to_owned(), fields).await
    }
}

/// Pulls every chunk of the prepared export, in order, until the one marked
/// last. A refusal of the server ends the pull with that refusal.
pub async fn download_export(
    office: &impl OfficeRequests,
    export_id: &str,
) -> Result<Vec<u8>, ApiError> {
    let mut bytes = Vec::new();
    let mut index: u64 = 0;
    loop {
        let chunk = office
            .send(
                EXPORT_CHUNK,
                json!({"export_id": export_id, "index": index}),
            )
            .await?;
        bytes.extend(decoded(&chunk, "data")?);
        if bytes.len() > MAX_FILE_BYTES {
            return Err(failure("the export is larger than 32 MiB"));
        }
        if flag(&chunk, "last")? {
            return Ok(bytes);
        }
        index += 1;
    }
}

/// Sends the file in chunks of `CHUNK_BYTES`, in order, and answers the
/// upload id. The first refusal stops the upload; no later chunk is sent.
pub async fn upload_import(office: &impl OfficeRequests, bytes: &[u8]) -> Result<String, ApiError> {
    // An empty file still goes as one chunk, so the server can refuse it.
    let chunks: Vec<&[u8]> = if bytes.is_empty() {
        vec![bytes]
    } else {
        bytes.chunks(CHUNK_BYTES).collect()
    };
    let mut upload_id: Option<String> = None;
    for (index, chunk) in chunks.iter().enumerate() {
        let answer = office
            .send(
                IMPORT_CHUNK,
                json!({
                    "upload_id": upload_id,
                    "index": index,
                    "data": STANDARD.encode(chunk),
                    "last": index + 1 == chunks.len(),
                }),
            )
            .await?;
        upload_id = Some(text(&answer, "upload_id")?.to_owned());
    }
    upload_id.ok_or_else(|| missing("upload_id"))
}

/// Asks for the preview of the uploaded file, pulls all its pages, and
/// answers `{ import_id, preview }` with the whole preview parsed. A refusal
/// of the file (0061/FR-004, FR-005) comes back as the server sent it.
pub async fn preview_import(
    office: &impl OfficeRequests,
    upload_id: &str,
) -> Result<Value, ApiError> {
    let answer = office
        .send(IMPORT_PREVIEW, json!({ "upload_id": upload_id }))
        .await?;
    let import_id = text(&answer, "import_id")?;
    let page_count = count(&answer, "preview_pages")?;
    let mut preview_text = Vec::new();
    for index in 0..page_count {
        let page = office
            .send(
                IMPORT_PREVIEW_PAGE,
                json!({"import_id": import_id, "index": index}),
            )
            .await?;
        preview_text.extend(decoded(&page, "page")?);
    }
    Ok(json!({
        "import_id": import_id,
        "preview": parsed(&preview_text)?,
    }))
}

/// Confirms the import, pulls every page of the result after the first one
/// that the confirm answer carries, and answers the whole result parsed.
pub async fn confirm_import(
    office: &impl OfficeRequests,
    import_id: &str,
) -> Result<Value, ApiError> {
    let answer = office
        .send(IMPORT_CONFIRM, json!({ "import_id": import_id }))
        .await?;
    let page_count = count(&answer, "result_pages")?;
    let mut result_text = decoded(&answer, "page")?;
    for index in FIRST_RESULT_PAGE_PULLED..page_count {
        let page = office
            .send(
                IMPORT_RESULT_PAGE,
                json!({"import_id": import_id, "index": index}),
            )
            .await?;
        result_text.extend(decoded(&page, "page")?);
    }
    parsed(&result_text)
}

fn failure(message: impl Into<String>) -> ApiError {
    ApiError::new(OFFICE_FILE_FAILED, message)
}

fn missing(field: &str) -> ApiError {
    failure(format!("the answer of the office has no {field}"))
}

fn text<'answer>(answer: &'answer Value, field: &str) -> Result<&'answer str, ApiError> {
    answer[field].as_str().ok_or_else(|| missing(field))
}

fn count(answer: &Value, field: &str) -> Result<u64, ApiError> {
    answer[field].as_u64().ok_or_else(|| missing(field))
}

fn flag(answer: &Value, field: &str) -> Result<bool, ApiError> {
    answer[field].as_bool().ok_or_else(|| missing(field))
}

fn decoded(answer: &Value, field: &str) -> Result<Vec<u8>, ApiError> {
    STANDARD
        .decode(text(answer, field)?)
        .map_err(|_| failure(format!("the {field} of the office answer is not base64")))
}

fn parsed(joined: &[u8]) -> Result<Value, ApiError> {
    serde_json::from_slice(joined)
        .map_err(|_| failure("the pages of the office answer do not join into one text"))
}

#[cfg(test)]
#[path = "office_transfer.tests.rs"]
mod tests;
