// SPDX-License-Identifier: AGPL-3.0-or-later

//! The attachment requests of an agent (0090/D13): the list, a file that the
//! host opened from the agent's working folder, and a copy into a file that
//! the host makes there. The host does every file-system step; these
//! handlers only move bytes between that file and the board.

use std::io::{Read, Write};

use board_application::common::errors::BoardApplicationError;
use board_application::services::{AttachmentCopyInput, BeginUploadInput, PendingUpload};
use board_domain::AttachmentId;
use serde_json::json;
use wire::Request;

use super::attachment_handlers::{kept_attachment, parse_attachment_id};
use super::board_handlers::{BoardHandlers, Handled, Success, into_handled, parse_card_id};
use super::handler_error::HandlerError;
use super::requester::Requester;
use crate::contracts::{
    ATTACHMENT_PART_MAX_BYTES, AttachmentAddFields, AttachmentGetFields, AttachmentListFields,
};
use crate::mappings::{activity_added_event, attachment_json};

const COPY_NOT_WRITTEN: &str = "the copy could not be written";
const ATTACHMENT_FILE_MISSING: &str = "the file of the attachment is missing from the office";
const FILE_NOT_READ: &str = "the file could not be read";

/// A file that the host opened for an agent: the name to keep (already
/// cleaned of secrets), the size that the open handle reports, and the handle.
pub struct AgentFile {
    pub name: String,
    pub size: u64,
    pub reader: Box<dyn Read + Send>,
}

/// A file made for a copy, in the working folder of the agent.
pub trait CopyFile: Write {
    /// The path that the agent opens.
    fn path(&self) -> String;

    /// Removes the file that this copy made, after a failure.
    fn discard(self: Box<Self>);
}

/// The place where a copy goes. It refuses, with a reason that holds no path,
/// a copy that would overwrite, a link anywhere on the way, and a part that
/// is not a folder.
pub trait CopyFolder {
    /// # Errors
    /// The reason that the copy was refused.
    fn create_copy(&self, file_name: &str) -> Result<Box<dyn CopyFile>, String>;
}

impl BoardHandlers {
    pub(super) fn list_attachments(
        &self,
        request: &Request,
        requester: &Requester,
    ) -> Result<Success, HandlerError> {
        let fields = AttachmentListFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let card_id = parse_card_id(&fields.card_id)?;
        let refused = |error| HandlerError::from_application(error, requester);
        self.cases.get.run(card_id).map_err(refused)?;
        let attachments = self.cases.read_attachment.list(card_id).map_err(refused)?;
        Ok(Success::read(json!({
            "attachments": attachments
                .iter()
                .map(|stored| attachment_json(&stored.attachment, stored.is_missing))
                .collect::<Vec<_>>(),
        })))
    }

    /// The assignee of the card that holds the attachment, for the access
    /// check of the host. `None` when the id is not an attachment id, the
    /// attachment is not there, or its card has no assignee.
    ///
    /// # Errors
    /// The text of a storage failure.
    pub fn assignee_of_attachment(&self, attachment_id: &str) -> Result<Option<String>, String> {
        let Ok(id) = parse_attachment_id("attachment_id", attachment_id) else {
            return Ok(None);
        };
        match self.cases.read_attachment.find(id) {
            Ok(Some(attachment)) => self.assignee_of(&attachment.card_id.to_string()),
            Ok(None) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    /// Keeps the file of an agent as an attachment of the card, in one
    /// upload: the name, the type, the size, and the counts are checked
    /// before a byte moves, and the start of the bytes at the end.
    #[must_use]
    pub fn add_agent_file(
        &self,
        request: &Request,
        requester: &Requester,
        file: AgentFile,
    ) -> Handled {
        into_handled(request.id, self.keep_agent_file(request, requester, file))
    }

    /// Copies an attachment into a file of the host's folder and keeps the
    /// entry that says so. A copy that cannot be finished is removed.
    #[must_use]
    pub fn copy_agent_attachment(
        &self,
        request: &Request,
        requester: &Requester,
        folder: &dyn CopyFolder,
    ) -> Handled {
        into_handled(request.id, self.copy_into(request, requester, folder))
    }

    fn keep_agent_file(
        &self,
        request: &Request,
        requester: &Requester,
        file: AgentFile,
    ) -> Result<Success, HandlerError> {
        let fields = AttachmentAddFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let pending = self
            .cases
            .begin_upload
            .run(&BeginUploadInput {
                card_id: parse_card_id(&fields.card_id)?,
                name: file.name,
                size: file.size,
                author: requester.comment_author(),
                required_assignee: requester.required_assignee(),
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        self.write_parts(&pending, file.reader, requester)?;
        let change = self
            .cases
            .finish_upload
            .run(pending)
            .map_err(|error| HandlerError::from_application(error, requester))?;
        Ok(kept_attachment(&change))
    }

    /// Writes the announced size from the reader in parts. A file that ends
    /// early stops the loop, and the finish refuses the short size.
    fn write_parts(
        &self,
        pending: &PendingUpload,
        mut reader: Box<dyn Read + Send>,
        requester: &Requester,
    ) -> Result<(), HandlerError> {
        let mut remaining = pending.size;
        while remaining > 0 {
            let wanted = remaining.min(ATTACHMENT_PART_MAX_BYTES as u64);
            let mut part = Vec::new();
            if reader.by_ref().take(wanted).read_to_end(&mut part).is_err() {
                // The part file stays until the sweep at the next start if
                // this removal fails too; it has no row.
                let _ = self.cases.files.discard_part(pending.id);
                return Err(HandlerError::refused(FILE_NOT_READ));
            }
            if part.is_empty() {
                return Ok(());
            }
            remaining -= part.len() as u64;
            self.cases
                .write_upload_part
                .run(pending, &part)
                .map_err(|error| HandlerError::from_application(error, requester))?;
        }
        Ok(())
    }

    fn copy_into(
        &self,
        request: &Request,
        requester: &Requester,
        folder: &dyn CopyFolder,
    ) -> Result<Success, HandlerError> {
        let fields = AttachmentGetFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let id = parse_attachment_id("attachment_id", &fields.attachment_id)?;
        let gone =
            || HandlerError::from_application(BoardApplicationError::AttachmentGone, requester);
        let attachment = self
            .cases
            .read_attachment
            .find(id)
            .map_err(|error| HandlerError::from_application(error, requester))?
            .ok_or_else(gone)?;
        let copy_name = attachment.name.copy_file_name(id);
        self.cases
            .record_copy
            .check(id, requester.required_assignee().as_deref())
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let mut copy = folder
            .create_copy(&copy_name)
            .map_err(HandlerError::refused)?;
        if let Err(error) = self.stream_into(id, &mut *copy, requester) {
            copy.discard();
            return Err(error);
        }
        let recorded = self.cases.record_copy.run(&AttachmentCopyInput {
            id,
            copier: requester.changer(),
            copy_name,
            required_assignee: requester.required_assignee(),
        });
        match recorded {
            Ok(change) => Ok(Success {
                result: json!({
                    "path": copy.path(),
                    "attachment": attachment_json(&change.attachment, false),
                }),
                events: vec![activity_added_event(
                    change.attachment.card_id,
                    &change.entry,
                )],
                deleted_title: None,
                warnings: Vec::new(),
            }),
            Err(error) => {
                copy.discard();
                Err(HandlerError::from_application(error, requester))
            }
        }
    }

    fn stream_into(
        &self,
        id: AttachmentId,
        copy: &mut dyn CopyFile,
        requester: &Requester,
    ) -> Result<(), HandlerError> {
        let mut offset = 0_u64;
        loop {
            let part = self
                .cases
                .read_attachment
                .part(id, offset, ATTACHMENT_PART_MAX_BYTES)
                .map_err(|error| HandlerError::from_application(error, requester))?;
            if part.is_missing {
                return Err(HandlerError::not_found(ATTACHMENT_FILE_MISSING));
            }
            copy.write_all(&part.bytes)
                .map_err(|_| HandlerError::refused(COPY_NOT_WRITTEN))?;
            offset += part.bytes.len() as u64;
            if part.is_end {
                return copy
                    .flush()
                    .map_err(|_| HandlerError::refused(COPY_NOT_WRITTEN));
            }
        }
    }
}
