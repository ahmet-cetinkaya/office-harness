// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Map, Value};

use super::Fields;

const LIST_REQUEST: &str = "needs_you.list";
const DISMISS_REQUEST: &str = "needs_you.dismiss";
const READ_DOCUMENT_REQUEST: &str = "needs_you.document.read";

/// `needs_you.list`: takes no field.
#[derive(Debug)]
pub struct ListNeedsYouRequest;

impl ListNeedsYouRequest {
    /// # Errors
    /// The text names the field that the request does not take.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Fields(body).refuse_other_than(LIST_REQUEST, &[])?;
        Ok(Self)
    }
}

/// `needs_you.dismiss`.
#[derive(Debug)]
pub struct DismissNeedsYouRequest {
    pub agent_id: String,
    /// The latest event of the item as the person saw it (0107).
    pub event_id: Option<String>,
}

impl DismissNeedsYouRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        fields.refuse_other_than(DISMISS_REQUEST, &["agent_id", "event_id"])?;
        Ok(Self {
            agent_id: fields.required_text("agent_id")?,
            event_id: fields.optional_text("event_id")?,
        })
    }
}

/// `needs_you.document.read`: one part of a kept document (0107 protocol).
#[derive(Debug)]
pub struct ReadDocumentRequest {
    pub document_id: String,
    /// Bytes from the start of the shown content.
    pub offset: u64,
}

impl ReadDocumentRequest {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Fields(body).refuse_other_than(READ_DOCUMENT_REQUEST, &["document_id", "offset"])?;
        Ok(Self {
            document_id: Fields(body).required_text("document_id")?,
            offset: body
                .get("offset")
                .and_then(Value::as_u64)
                .ok_or_else(|| "offset is not a whole number of 0 or more".to_owned())?,
        })
    }
}

#[cfg(test)]
#[path = "needs_you_requests.tests.rs"]
mod tests;
