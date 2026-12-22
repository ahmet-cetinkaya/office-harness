// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `board.attachment.*` requests of the person's windows. A file travels
//! in parts of at most 512 KiB, because a frame holds 1 MiB at most.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use board_application::common::models::AttachmentChange;
use board_application::services::{BeginUploadInput, DeleteAttachmentInput};
use board_domain::AttachmentId;
use serde_json::json;
use wire::Request;

use super::board_handlers::{BoardHandlers, Success, parse_card_id};
use super::handler_error::HandlerError;
use super::open_uploads::{OpenUpload, OpenUploads};
use super::requester::Requester;
use crate::contracts::{
    ATTACHMENT_BEGIN, ATTACHMENT_DELETE, ATTACHMENT_FINISH, ATTACHMENT_LIST, ATTACHMENT_PART,
    ATTACHMENT_PART_MAX_BYTES, ATTACHMENT_READ, AttachmentBeginFields, AttachmentDeleteFields,
    AttachmentFinishFields, AttachmentPartFields, AttachmentReadFields,
};
use crate::mappings::{
    activity_added_event, attachment_changed_event, attachment_json, attachment_removed_event,
};

const AGENT_ATTACHMENT_REFUSAL: &str = "an agent may not use the attachment requests yet";
const UPLOAD_NOT_OPEN: &str = "the upload is not open on this connection";
const BASE64_GROUP_BYTES: usize = 3;
const BASE64_GROUP_CHARACTERS: usize = 4;

/// True for the requests that this file answers.
pub(super) fn is_attachment_request(kind: &str) -> bool {
    matches!(
        kind,
        ATTACHMENT_LIST
            | ATTACHMENT_BEGIN
            | ATTACHMENT_PART
            | ATTACHMENT_FINISH
            | ATTACHMENT_READ
            | ATTACHMENT_DELETE
    )
}

impl BoardHandlers {
    pub(super) fn route_attachment(
        &self,
        request: &Request,
        requester: &Requester,
        uploads: &dyn OpenUploads,
    ) -> Result<Success, HandlerError> {
        if request.kind == ATTACHMENT_LIST {
            return self.list_attachments(request, requester);
        }
        if matches!(requester, Requester::Agent { .. }) {
            return Err(HandlerError::refused(AGENT_ATTACHMENT_REFUSAL));
        }
        match request.kind.as_str() {
            ATTACHMENT_BEGIN => self.begin_attachment(request, requester, uploads),
            ATTACHMENT_PART => self.attachment_part(request, requester, uploads),
            ATTACHMENT_FINISH => self.finish_attachment(request, requester, uploads),
            ATTACHMENT_READ => self.read_attachment(request, requester),
            _ => self.delete_attachment(request, requester),
        }
    }

    fn begin_attachment(
        &self,
        request: &Request,
        requester: &Requester,
        uploads: &dyn OpenUploads,
    ) -> Result<Success, HandlerError> {
        let fields = AttachmentBeginFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let pending = self
            .cases
            .begin_upload
            .run(&BeginUploadInput {
                card_id: parse_card_id(&fields.card_id)?,
                name: fields.name,
                size: fields.size,
                author: requester.comment_author(),
                required_assignee: None,
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let id = pending.id;
        let open = OpenUpload {
            pending,
            next_index: 0,
        };
        if let Err(full) = uploads.register(open) {
            // A part file that stays has no row; the sweep at the next start
            // removes it, so a failure here has nothing more to do.
            let _ = self.cases.files.discard_part(id);
            return Err(HandlerError::refused(format!(
                "at most {} uploads may be open on one connection",
                full.max
            )));
        }
        Ok(Success::read(json!({"upload_id": id.to_string()})))
    }

    fn attachment_part(
        &self,
        request: &Request,
        requester: &Requester,
        uploads: &dyn OpenUploads,
    ) -> Result<Success, HandlerError> {
        let fields = AttachmentPartFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let id = parse_attachment_id("upload_id", &fields.upload_id)?;
        let bytes = decode_part(&fields.data)?;
        let mut open = uploads.take(id).ok_or_else(upload_not_open)?;
        if fields.index != open.next_index {
            let message = format!(
                "part {} came, but part {} is next",
                fields.index, open.next_index
            );
            uploads.put_back(open);
            return Err(HandlerError::invalid(message));
        }
        match self.cases.write_upload_part.run(&open.pending, &bytes) {
            Ok(received) => {
                open.next_index += 1;
                uploads.put_back(open);
                Ok(Success::read(json!({"received": received})))
            }
            // The write removed the part file, so the upload cannot go on.
            Err(error) => {
                uploads.forget(id);
                Err(HandlerError::from_application(error, requester))
            }
        }
    }

    fn finish_attachment(
        &self,
        request: &Request,
        requester: &Requester,
        uploads: &dyn OpenUploads,
    ) -> Result<Success, HandlerError> {
        let fields =
            AttachmentFinishFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let id = parse_attachment_id("upload_id", &fields.upload_id)?;
        let open = uploads.take(id).ok_or_else(upload_not_open)?;
        // The finish ends the upload whatever it answers.
        uploads.forget(id);
        let change = self
            .cases
            .finish_upload
            .run(open.pending)
            .map_err(|error| HandlerError::from_application(error, requester))?;
        Ok(kept_attachment(&change))
    }

    fn read_attachment(
        &self,
        request: &Request,
        requester: &Requester,
    ) -> Result<Success, HandlerError> {
        let fields = AttachmentReadFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let id = parse_attachment_id("attachment_id", &fields.attachment_id)?;
        let part = self
            .cases
            .read_attachment
            .part(id, fields.offset, ATTACHMENT_PART_MAX_BYTES)
            .map_err(|error| HandlerError::from_application(error, requester))?;
        Ok(Success::read(json!({
            "data": STANDARD.encode(&part.bytes),
            "size": part.attachment.size,
            "end": part.is_end,
            "missing": part.is_missing,
        })))
    }

    fn delete_attachment(
        &self,
        request: &Request,
        requester: &Requester,
    ) -> Result<Success, HandlerError> {
        let fields =
            AttachmentDeleteFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let id = parse_attachment_id("attachment_id", &fields.attachment_id)?;
        let deleted = self
            .cases
            .delete_attachment
            .run(&DeleteAttachmentInput {
                id,
                remover: requester.changer(),
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let attachment = &deleted.change.attachment;
        let warnings = deleted
            .is_file_unremoved
            .then(|| format!("the attachment file {id} was not removed"))
            .into_iter()
            .collect();
        Ok(Success {
            result: json!({"attachment_id": id.to_string()}),
            events: vec![
                attachment_removed_event(attachment.card_id, id),
                activity_added_event(attachment.card_id, &deleted.change.entry),
            ],
            deleted_title: None,
            warnings,
        })
    }
}

/// The answer and the events of an attachment that was kept, whoever added
/// it.
pub(super) fn kept_attachment(change: &AttachmentChange) -> Success {
    let attachment = &change.attachment;
    Success {
        result: json!({"attachment": attachment_json(attachment, false)}),
        events: vec![
            attachment_changed_event(attachment),
            activity_added_event(attachment.card_id, &change.entry),
        ],
        deleted_title: None,
        warnings: Vec::new(),
    }
}

fn upload_not_open() -> HandlerError {
    HandlerError::not_found(UPLOAD_NOT_OPEN)
}

/// Reads an id in its standard text only, so an id has one spelling on the
/// wire.
pub(super) fn parse_attachment_id(field: &str, text: &str) -> Result<AttachmentId, HandlerError> {
    text.parse::<AttachmentId>()
        .ok()
        .filter(|id| id.to_string() == text)
        .ok_or_else(|| HandlerError::invalid(format!("{field} is not a valid identifier: {text}")))
}

/// The bytes of one part. The text is measured before it is decoded, so a
/// part that is far too large is never allocated.
fn decode_part(data: &str) -> Result<Vec<u8>, HandlerError> {
    let longest_text =
        ATTACHMENT_PART_MAX_BYTES.div_ceil(BASE64_GROUP_BYTES) * BASE64_GROUP_CHARACTERS;
    let too_large = || {
        HandlerError::invalid(format!(
            "data must hold at most {ATTACHMENT_PART_MAX_BYTES} bytes"
        ))
    };
    if data.len() > longest_text {
        return Err(too_large());
    }
    let bytes = STANDARD
        .decode(data)
        .map_err(|_| HandlerError::invalid("data must be base64 text"))?;
    if bytes.len() > ATTACHMENT_PART_MAX_BYTES {
        return Err(too_large());
    }
    Ok(bytes)
}
