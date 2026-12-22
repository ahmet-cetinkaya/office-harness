// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Map, Value};
use wire::Request;

use super::Fields;

pub const LIST: &str = "board.list";
pub const GET: &str = "board.get";
pub const CREATE: &str = "board.create";
pub const UPDATE: &str = "board.update";
pub const MOVE: &str = "board.move";
pub const DELETE: &str = "board.delete";
pub const MINE: &str = "board.mine";
pub const COMMENT_ADD: &str = "board.comment.add";
pub const COMMENT_EDIT: &str = "board.comment.edit";
pub const COMMENT_DELETE: &str = "board.comment.delete";
pub const ATTACHMENT_BEGIN: &str = "board.attachment.begin";
pub const ATTACHMENT_PART: &str = "board.attachment.part";
pub const ATTACHMENT_FINISH: &str = "board.attachment.finish";
pub const ATTACHMENT_READ: &str = "board.attachment.read";
pub const ATTACHMENT_DELETE: &str = "board.attachment.delete";
pub const ATTACHMENT_LIST: &str = "board.attachment.list";
pub const ATTACHMENT_ADD: &str = "board.attachment.add";
pub const ATTACHMENT_GET: &str = "board.attachment.get";

/// The most bytes that one part of an upload or one answer of a read holds.
/// Its base64 text, with the rest of the frame, stays under `MAX_FRAME_BYTES`
/// (1 MiB).
pub const ATTACHMENT_PART_MAX_BYTES: usize = 512 * 1024;

/// The fields each request takes, and no others. A card is named by
/// `card_id`, because `id` is the request's own.
fn known_fields(kind: &str) -> &'static [&'static str] {
    match kind {
        GET | ATTACHMENT_LIST => &["card_id"],
        CREATE => &[
            "title",
            "note",
            "status",
            "request_key",
            "project_id",
            "assignee_id",
        ],
        UPDATE => &[
            "card_id",
            "expected_version",
            "title",
            "note",
            "status",
            "project_id",
            "assignee_id",
        ],
        MOVE => &["card_id", "status", "expected_version"],
        DELETE => &["card_id", "expected_version"],
        COMMENT_ADD => &["card_id", "text", "request_key"],
        COMMENT_EDIT => &["comment_id", "text"],
        COMMENT_DELETE => &["comment_id"],
        ATTACHMENT_BEGIN => &["card_id", "name", "size"],
        ATTACHMENT_PART => &["upload_id", "index", "data"],
        ATTACHMENT_FINISH => &["upload_id"],
        ATTACHMENT_READ => &["attachment_id", "offset"],
        ATTACHMENT_DELETE | ATTACHMENT_GET => &["attachment_id"],
        ATTACHMENT_ADD => &["card_id", "path"],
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
    pub project_id: Option<String>,
    pub assignee_id: Option<String>,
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
            project_id: fields.optional_link("project_id")?.flatten(),
            assignee_id: fields.optional_link("assignee_id")?.flatten(),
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

/// `board.update`: the fields that the save changes. A field that is absent
/// is not changed; a link that is `null` is cleared.
#[derive(Debug)]
pub struct UpdateFields {
    pub card_id: String,
    pub expected_version: i64,
    pub title: Option<String>,
    pub note: Option<String>,
    pub status: Option<String>,
    pub project_id: Option<Option<String>>,
    pub assignee_id: Option<Option<String>>,
}

impl UpdateFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            card_id: fields.required_text("card_id")?,
            expected_version: fields.required_whole_number("expected_version")?,
            title: fields.optional_text("title")?,
            note: fields.optional_text("note")?,
            status: fields.optional_text("status")?,
            project_id: fields.optional_link("project_id")?,
            assignee_id: fields.optional_link("assignee_id")?,
        })
    }
}

/// `board.delete`.
#[derive(Debug)]
pub struct DeleteFields {
    pub card_id: String,
    pub expected_version: i64,
}

impl DeleteFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            card_id: fields.required_text("card_id")?,
            expected_version: fields.required_whole_number("expected_version")?,
        })
    }
}

/// `board.comment.add`.
#[derive(Debug)]
pub struct CommentAddFields {
    pub card_id: String,
    pub text: String,
    pub request_key: Option<String>,
}

impl CommentAddFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            card_id: fields.required_text("card_id")?,
            text: fields.required_text("text")?,
            request_key: fields.optional_text("request_key")?,
        })
    }
}

/// `board.comment.edit`.
#[derive(Debug)]
pub struct CommentEditFields {
    pub comment_id: String,
    pub text: String,
}

impl CommentEditFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            comment_id: fields.required_text("comment_id")?,
            text: fields.required_text("text")?,
        })
    }
}

/// `board.comment.delete`.
#[derive(Debug)]
pub struct CommentDeleteFields {
    pub comment_id: String,
}

impl CommentDeleteFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            comment_id: Fields(body).required_text("comment_id")?,
        })
    }
}

/// `board.attachment.begin`.
#[derive(Debug)]
pub struct AttachmentBeginFields {
    pub card_id: String,
    pub name: String,
    pub size: u64,
}

impl AttachmentBeginFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            card_id: fields.required_text("card_id")?,
            name: fields.required_text("name")?,
            size: fields.required_count("size")?,
        })
    }
}

/// `board.attachment.part`.
#[derive(Debug)]
pub struct AttachmentPartFields {
    pub upload_id: String,
    pub index: u64,
    pub data: String,
}

impl AttachmentPartFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            upload_id: fields.required_text("upload_id")?,
            index: fields.required_count("index")?,
            data: fields.required_text("data")?,
        })
    }
}

/// `board.attachment.finish`.
#[derive(Debug)]
pub struct AttachmentFinishFields {
    pub upload_id: String,
}

impl AttachmentFinishFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            upload_id: Fields(body).required_text("upload_id")?,
        })
    }
}

/// `board.attachment.read`.
#[derive(Debug)]
pub struct AttachmentReadFields {
    pub attachment_id: String,
    pub offset: u64,
}

impl AttachmentReadFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            attachment_id: fields.required_text("attachment_id")?,
            offset: fields.required_count("offset")?,
        })
    }
}

/// `board.attachment.delete`.
#[derive(Debug)]
pub struct AttachmentDeleteFields {
    pub attachment_id: String,
}

impl AttachmentDeleteFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            attachment_id: Fields(body).required_text("attachment_id")?,
        })
    }
}

/// `board.attachment.list`.
#[derive(Debug)]
pub struct AttachmentListFields {
    pub card_id: String,
}

impl AttachmentListFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            card_id: Fields(body).required_text("card_id")?,
        })
    }
}

/// `board.attachment.add` of an agent: the path is relative to its working
/// folder, or absolute inside it.
#[derive(Debug)]
pub struct AttachmentAddFields {
    pub card_id: String,
    pub path: String,
}

impl AttachmentAddFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            card_id: fields.required_text("card_id")?,
            path: fields.required_text("path")?,
        })
    }
}

/// `board.attachment.get` of an agent.
#[derive(Debug)]
pub struct AttachmentGetFields {
    pub attachment_id: String,
}

impl AttachmentGetFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            attachment_id: Fields(body).required_text("attachment_id")?,
        })
    }
}
