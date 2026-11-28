// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Map, Value};
use wire::Request;

use super::Fields;

pub const LIST: &str = "board.list";
pub const GET: &str = "board.get";
pub const CREATE: &str = "board.create";
pub const MOVE: &str = "board.move";

/// The fields each request takes, and no others. A card is named by
/// `card_id`, because `id` is the request's own.
fn known_fields(kind: &str) -> &'static [&'static str] {
    match kind {
        GET => &["card_id"],
        CREATE => &["title", "note", "status", "request_key"],
        MOVE => &["card_id", "status", "expected_version"],
        _ => &[],
    }
}

/// Refuses a field that the request does not take, so a misspelt
/// `expected_version` never moves a card without the check.
///
/// # Errors
/// `<field> is not a field of <request>`.
pub fn refuse_unknown_fields(request: &Request) -> Result<(), String> {
    let known = known_fields(&request.kind);
    match request
        .fields
        .keys()
        .find(|field| !known.contains(&field.as_str()))
    {
        Some(field) => Err(format!("{field} is not a field of {}", request.kind)),
        None => Ok(()),
    }
}

/// `board.get`.
#[derive(Debug)]
pub struct GetFields {
    pub card_id: String,
}

impl GetFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            card_id: Fields(body).required_text("card_id")?,
        })
    }
}

/// `board.create`.
#[derive(Debug)]
pub struct CreateFields {
    pub title: String,
    pub note: String,
    pub status: String,
    pub request_key: String,
}

impl CreateFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            title: fields.required_text("title")?,
            note: fields.required_text("note")?,
            status: fields.required_text("status")?,
            request_key: fields.required_text("request_key")?,
        })
    }
}

/// `board.move`.
#[derive(Debug)]
pub struct MoveFields {
    pub card_id: String,
    pub status: String,
    pub expected_version: i64,
}

impl MoveFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            card_id: fields.required_text("card_id")?,
            status: fields.required_text("status")?,
            expected_version: fields.required_whole_number("expected_version")?,
        })
    }
}
