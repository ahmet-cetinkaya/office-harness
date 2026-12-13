// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_application::BackupError;
use serde_json::{Value, json};
use wire::ErrorCode;

pub(crate) const REASON_FILE_TOO_LARGE: &str = "file_too_large";
pub(crate) const REASON_CHUNK_OUT_OF_ORDER: &str = "chunk_out_of_order";
pub(crate) const REASON_UNKNOWN_UPLOAD: &str = "unknown_upload";
pub(crate) const REASON_UPLOAD_INCOMPLETE: &str = "upload_incomplete";
pub(crate) const REASON_CHUNK_OUT_OF_RANGE: &str = "chunk_out_of_range";
pub(crate) const REASON_INVALID_FIELD: &str = "invalid_field";

/// A failed request: the wire code, a message, and the `fields` of the
/// answer, which always name the `reason` and, for a refused file, the record
/// and the field. None of them holds a value of the file.
#[derive(Debug, PartialEq)]
pub struct HandlerError {
    pub code: ErrorCode,
    pub message: String,
    pub fields: Value,
    /// The text for `storage.error` when the disk, not the request, is at
    /// fault.
    pub disk_failure: Option<String>,
}

impl HandlerError {
    pub(crate) fn new(code: ErrorCode, reason: &str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            fields: json!({ "reason": reason }),
            disk_failure: None,
        }
    }

    pub(crate) fn invalid_field(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Invalid, REASON_INVALID_FIELD, message)
    }

    pub(crate) fn refused(reason: &str, message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Refused, reason, message)
    }

    pub(crate) fn not_found(reason: &str, message: impl Into<String>) -> Self {
        Self::new(ErrorCode::NotFound, reason, message)
    }

    pub(crate) fn with_details(mut self, details: Value) -> Self {
        if let (Some(fields), Value::Object(details)) = (self.fields.as_object_mut(), details) {
            fields.extend(details);
        }
        self
    }
}

impl From<BackupError> for HandlerError {
    fn from(error: BackupError) -> Self {
        let message = error.to_string();
        match error {
            BackupError::NameCollision {
                kind,
                first,
                second,
            } => Self::refused("name_collision", message).with_details(json!({
                "kind": kind,
                "first": first,
                "second": second,
            })),
            BackupError::TooLarge {
                limit_bytes,
                size_bytes,
            } => Self::refused("too_large", message).with_details(json!({
                "limit_bytes": limit_bytes,
                "size_bytes": size_bytes,
            })),
            BackupError::Storage(_) => {
                let mut failure = Self::new(ErrorCode::Internal, "storage", message.clone());
                failure.disk_failure = Some(message);
                failure
            }
            BackupError::Refused(refusal) => Self {
                code: ErrorCode::Refused,
                message,
                fields: json!({
                    "record": refusal.record(),
                    "field": refusal.field(),
                    "reason": refusal.reason(),
                }),
                disk_failure: None,
            },
            BackupError::OfficeNotEmpty(kinds) => {
                Self::refused("office_not_empty", message).with_details(json!({ "kinds": kinds }))
            }
            BackupError::UnknownImport => Self::not_found("unknown_import", message),
            BackupError::UnknownExport => Self::not_found("unknown_export", message),
            BackupError::ChunkOutOfRange => {
                Self::new(ErrorCode::Invalid, REASON_CHUNK_OUT_OF_RANGE, message)
            }
        }
    }
}
