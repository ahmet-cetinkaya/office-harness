// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use backup_application::{
    BackupError, BackupRecorder, ExportService, ImportService, SlotClock, SlotHolder,
};
use backup_domain::{MAX_FILE_BYTES, check_size};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use wire::{PAGE_BYTES, Request, Response};

use crate::office_errors::{
    HandlerError, REASON_CHUNK_OUT_OF_ORDER, REASON_FILE_TOO_LARGE, REASON_UNKNOWN_UPLOAD,
    REASON_UPLOAD_INCOMPLETE,
};
use crate::office_requests::{
    EXPORT_CANCEL, EXPORT_CHUNK, EXPORT_DONE, EXPORT_PREPARE, Fields, IMPORT_CANCEL, IMPORT_CHUNK,
    IMPORT_CONFIRM, IMPORT_PREVIEW, IMPORT_PREVIEW_PAGE, IMPORT_RESULT_PAGE, counts_json,
    memory_json, prepared_json, refuse_unknown_fields,
};

const UPLOAD_ID_PREFIX: &str = "upload";
const FIRST_CHUNK_INDEX: usize = 0;
const OFFICE_NOT_EMPTY_REASON: &str = "office_not_empty";

/// The wall clock in Unix milliseconds, for the check and the write of an
/// import.
pub type NowMillis = Arc<dyn Fn() -> i64 + Send + Sync>;

/// The answer to one request, and the disk failure text when the disk is at
/// fault.
#[derive(Debug)]
pub struct Handled {
    pub response: Response,
    pub disk_failure: Option<String>,
}

/// The file bytes received so far; chunks must come in order.
#[derive(Default)]
struct Upload {
    bytes: Vec<u8>,
    next_index: usize,
    is_complete: bool,
}

/// One page of a text: a slice of at most `PAGE_BYTES` raw bytes, as base64.
struct Page {
    data: String,
    is_last: bool,
}

/// The handlers of the `office.export.*` and `office.import.*` requests over
/// the two services. They block, so the host runs them on a blocking thread.
pub struct OfficeBackupHandlers {
    export: ExportService,
    import: ImportService,
    recorder: Arc<dyn BackupRecorder>,
    uploads: Mutex<SlotHolder<Upload>>,
    now_millis: NowMillis,
}

impl OfficeBackupHandlers {
    #[must_use]
    pub fn new(
        export: ExportService,
        import: ImportService,
        recorder: Arc<dyn BackupRecorder>,
        clock: Arc<dyn SlotClock>,
        now_millis: NowMillis,
    ) -> Self {
        Self {
            export,
            import,
            recorder,
            uploads: Mutex::new(SlotHolder::new(clock, UPLOAD_ID_PREFIX)),
            now_millis,
        }
    }

    #[must_use]
    pub fn handle(&self, request: &Request) -> Handled {
        match self.route(request) {
            Ok(result) => Handled {
                response: Response::success(request.id, result),
                disk_failure: None,
            },
            Err(error) => Handled {
                response: Response::failure_with_fields(
                    request.id,
                    error.code,
                    error.message,
                    Some(error.fields),
                ),
                disk_failure: error.disk_failure,
            },
        }
    }

    fn route(&self, request: &Request) -> Result<Value, HandlerError> {
        refuse_unknown_fields(request)?;
        let fields = Fields(&request.fields);
        match request.kind.as_str() {
            EXPORT_PREPARE => Ok(prepared_json(&self.export.prepare()?)),
            EXPORT_CHUNK => self.export_chunk(&fields),
            EXPORT_DONE => {
                let done = self.export.done(&fields.required_text("export_id")?)?;
                Ok(json!({
                    "counts": counts_json(&done.counts),
                    "memory": memory_json(&done.memory),
                }))
            }
            EXPORT_CANCEL => {
                self.export.cancel(&fields.required_text("export_id")?);
                Ok(json!({}))
            }
            IMPORT_CHUNK => self.import_chunk(&fields),
            IMPORT_PREVIEW => self.import_preview(&fields),
            IMPORT_PREVIEW_PAGE => self.preview_page(&fields),
            IMPORT_CONFIRM => self.import_confirm(&fields),
            IMPORT_RESULT_PAGE => self.result_page(&fields),
            IMPORT_CANCEL => self.import_cancel(&fields),
            other => Err(HandlerError::not_found(
                "unknown_request",
                format!("no request of the type {other}"),
            )),
        }
    }

    fn export_chunk(&self, fields: &Fields) -> Result<Value, HandlerError> {
        let chunk = self.export.chunk(
            &fields.required_text("export_id")?,
            fields.required_index("index")?,
        )?;
        Ok(json!({ "data": STANDARD.encode(&chunk.data), "last": chunk.last }))
    }

    fn import_chunk(&self, fields: &Fields) -> Result<Value, HandlerError> {
        let upload_id = fields.optional_text("upload_id")?;
        let index = fields.required_index("index")?;
        let data = decode_base64(&fields.required_text("data")?)?;
        let is_last = fields.required_flag("last")?;
        let mut uploads = self.uploads();
        let upload_id = match upload_id {
            Some(upload_id) => upload_id,
            None if index == FIRST_CHUNK_INDEX => uploads.put(Upload::default()),
            None => return Err(out_of_order()),
        };
        let upload = uploads.get_mut(&upload_id).ok_or_else(unknown_upload)?;
        let outcome = self.append_chunk(upload, index, &data, is_last);
        if outcome.is_err() {
            uploads.remove(&upload_id);
        }
        outcome.map(|()| json!({ "upload_id": upload_id }))
    }

    /// Checks the whole file once and keeps the one read in the import slot.
    /// The upload ends here, whether the file passes or not.
    fn import_preview(&self, fields: &Fields) -> Result<Value, HandlerError> {
        let bytes = self.take_upload(&fields.required_text("upload_id")?)?;
        let checked = self
            .import
            .preview(&bytes, (self.now_millis)())
            .map_err(|error| self.refusal_failure(error))?;
        drop(bytes);
        let counts = counts_json(&checked.document.counts);
        let preview_pages = page_count(checked.preview_text.len());
        let import_id = self.import.keep(checked);
        Ok(json!({
            "import_id": import_id,
            "counts": counts,
            "preview_pages": preview_pages,
        }))
    }

    fn preview_page(&self, fields: &Fields) -> Result<Value, HandlerError> {
        let text = self
            .import
            .preview_text(&fields.required_text("import_id")?)?;
        let page = page_of(&text, fields.required_index("index")?)?;
        Ok(json!({ "page": page.data, "last": page.is_last }))
    }

    fn import_confirm(&self, fields: &Fields) -> Result<Value, HandlerError> {
        let import_id = fields.required_text("import_id")?;
        let text = self
            .import
            .confirm(&import_id, (self.now_millis)())
            .map_err(|error| self.refusal_failure(error))?;
        let page = self.serve_result_page(&import_id, &text, FIRST_CHUNK_INDEX)?;
        Ok(json!({ "result_pages": page_count(text.len()), "page": page.data }))
    }

    fn result_page(&self, fields: &Fields) -> Result<Value, HandlerError> {
        let import_id = fields.required_text("import_id")?;
        let text = self.import.result_text(&import_id)?;
        let page = self.serve_result_page(&import_id, &text, fields.required_index("index")?)?;
        Ok(json!({ "page": page.data, "last": page.is_last }))
    }

    /// The slot ends once its last result page is served (D6).
    fn serve_result_page(
        &self,
        import_id: &str,
        text: &str,
        index: usize,
    ) -> Result<Page, HandlerError> {
        let page = page_of(text, index)?;
        if page.is_last {
            self.import.cancel(import_id);
        }
        Ok(page)
    }

    fn import_cancel(&self, fields: &Fields) -> Result<Value, HandlerError> {
        let upload_id = fields.optional_text("upload_id")?;
        let import_id = fields.optional_text("import_id")?;
        if upload_id.is_none() && import_id.is_none() {
            return Err(HandlerError::invalid_field(
                "upload_id or import_id is required",
            ));
        }
        if let Some(upload_id) = upload_id {
            self.uploads().remove(&upload_id);
        }
        if let Some(import_id) = import_id {
            self.import.cancel(&import_id);
        }
        Ok(json!({}))
    }

    fn take_upload(&self, upload_id: &str) -> Result<Vec<u8>, HandlerError> {
        let mut uploads = self.uploads();
        let upload = uploads.get_mut(upload_id).ok_or_else(unknown_upload)?;
        if !upload.is_complete {
            return Err(HandlerError::new(
                wire::ErrorCode::Invalid,
                REASON_UPLOAD_INCOMPLETE,
                "the last chunk of the file has not arrived",
            ));
        }
        let bytes = std::mem::take(&mut upload.bytes);
        uploads.remove(upload_id);
        Ok(bytes)
    }

    /// The failure of a refused file. A file that the preview or the confirm
    /// refuses is one `import` entry with its reason; when the entry cannot be written
    /// the refusal still answers, and the disk failure is reported beside it.
    fn refusal_failure(&self, error: BackupError) -> HandlerError {
        let reason = match &error {
            BackupError::Refused(refusal) => refusal.to_string(),
            BackupError::OfficeNotEmpty(_) => OFFICE_NOT_EMPTY_REASON.to_owned(),
            _ => return error.into(),
        };
        self.recorded_refusal(HandlerError::from(error), &reason)
    }

    /// Writes the `import` entry of a refusal and puts the disk failure
    /// beside the refusal when the entry cannot be written.
    fn recorded_refusal(&self, mut failure: HandlerError, reason: &str) -> HandlerError {
        if let Err(write_error) = self.recorder.record_import_refused(reason) {
            failure.disk_failure = Some(write_error.to_string());
        }
        failure
    }

    fn append_chunk(
        &self,
        upload: &mut Upload,
        index: usize,
        data: &[u8],
        is_last: bool,
    ) -> Result<(), HandlerError> {
        if upload.is_complete || index != upload.next_index {
            return Err(out_of_order());
        }
        if check_size(upload.bytes.len().saturating_add(data.len())).is_err() {
            return Err(self.recorded_refusal(file_too_large(), REASON_FILE_TOO_LARGE));
        }
        upload.bytes.extend_from_slice(data);
        upload.next_index += 1;
        upload.is_complete = is_last;
        Ok(())
    }

    fn uploads(&self) -> MutexGuard<'_, SlotHolder<Upload>> {
        self.uploads.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn file_too_large() -> HandlerError {
    HandlerError::refused(
        REASON_FILE_TOO_LARGE,
        format!("the file is larger than the limit of {MAX_FILE_BYTES} bytes"),
    )
    .with_details(json!({ "record": "file", "field": "size" }))
}

fn decode_base64(text: &str) -> Result<Vec<u8>, HandlerError> {
    STANDARD
        .decode(text)
        .map_err(|_| HandlerError::invalid_field("data must be base64 text"))
}

fn out_of_order() -> HandlerError {
    HandlerError::refused(
        REASON_CHUNK_OUT_OF_ORDER,
        "a chunk came out of order; the upload is refused",
    )
}

fn unknown_upload() -> HandlerError {
    HandlerError::not_found(
        REASON_UNKNOWN_UPLOAD,
        "no upload with this id; it ended or was never made",
    )
}

fn page_count(text_bytes: usize) -> usize {
    text_bytes.div_ceil(PAGE_BYTES).max(1)
}

fn page_of(text: &str, index: usize) -> Result<Page, HandlerError> {
    let bytes = text.as_bytes();
    let start = index
        .checked_mul(PAGE_BYTES)
        .filter(|start| *start < bytes.len())
        .ok_or_else(|| HandlerError::from(BackupError::ChunkOutOfRange))?;
    let end = bytes.len().min(start + PAGE_BYTES);
    Ok(Page {
        data: STANDARD.encode(&bytes[start..end]),
        is_last: end == bytes.len(),
    })
}

#[cfg(test)]
#[path = "office_handlers.tests.rs"]
mod tests;
