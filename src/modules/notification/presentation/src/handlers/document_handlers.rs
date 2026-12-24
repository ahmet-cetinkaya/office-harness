// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use kernel::TextRedactor;
use notification_application::commands::documents::KeptDocuments;
use notification_application::common::errors::NotificationApplicationError;
use serde_json::json;
use wire::{ErrorCode, Request, Response};

use crate::contracts::ReadDocumentRequest;

const READ_DOCUMENT_REQUEST: &str = "needs_you.document.read";
const MISSING: &str = "the document is missing";
const NOT_SHOWN: &str = "the document cannot be shown";

/// Answers `needs_you.document.read` (0107 protocol). It blocks, so the host
/// runs it on a blocking thread.
#[derive(Clone)]
pub struct DocumentHandlers {
    documents: KeptDocuments,
    redactor: Arc<dyn TextRedactor>,
}

impl DocumentHandlers {
    #[must_use]
    pub fn new(documents: KeptDocuments, redactor: Arc<dyn TextRedactor>) -> Self {
        Self {
            documents,
            redactor,
        }
    }

    /// True for the request that these handlers answer.
    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind == READ_DOCUMENT_REQUEST
    }

    /// `report_failure` gets the cause of a document that cannot be shown.
    #[must_use]
    pub fn handle(
        &self,
        request: &Request,
        report_failure: impl FnOnce(&NotificationApplicationError),
    ) -> Response {
        let id = request.id;
        let body = match ReadDocumentRequest::read(&request.fields) {
            Ok(body) => body,
            Err(message) => return Response::failure(id, ErrorCode::Invalid, message),
        };
        match self
            .documents
            .part(&body.document_id, body.offset, &*self.redactor)
        {
            Ok(Some(part)) => Response::success(
                id,
                json!({
                    "data": STANDARD.encode(&part.bytes),
                    "end": part.is_end,
                    "size": part.size,
                    "fingerprint": part.fingerprint,
                }),
            ),
            Ok(None) => Response::failure(id, ErrorCode::NotFound, MISSING),
            Err(error) => {
                report_failure(&error);
                Response::failure(id, ErrorCode::Refused, NOT_SHOWN)
            }
        }
    }
}
