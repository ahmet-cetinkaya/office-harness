// SPDX-License-Identifier: AGPL-3.0-or-later

use board_application::common::errors::BoardApplicationError;
use std::sync::Arc;

use board_application::common::interfaces::AttachmentFiles;
use board_application::services::{
    AddComment, AddCommentInput, BeginUpload, ClearGoneLinks, CreateCard, CreateCardInput,
    DeleteAttachment, DeleteCard, DeleteCardInput, DeleteComment, DeleteCommentInput, EditComment,
    EditCommentInput, FinishUpload, GetCard, ListBoard, MoveCard, MoveCardInput, ReadAttachment,
    RecordAttachmentCopy, UpdateCard, UpdateCardInput, WriteUploadPart,
};
use board_domain::{CardId, CardStatus, CommentId};
use serde_json::{Value, json};
use wire::{Event, Request, Response};

use super::attachment_handlers::is_attachment_request;
use super::handler_error::HandlerError;
use super::open_uploads::OpenUploads;
use super::requester::Requester;
use crate::contracts::{
    COMMENT_ADD, COMMENT_DELETE, COMMENT_EDIT, CREATE, CommentAddFields, CommentDeleteFields,
    CommentEditFields, CreateFields, DELETE, DeleteFields, GET, GetFields, LIST, MINE, MOVE,
    MoveFields, UPDATE, UpdateFields,
};
use crate::mappings::{
    activity_added_event, activity_json, attachment_json, card_changed_event, card_deleted_event,
    card_json, card_summary_for_window_json, card_summary_json, comment_changed_event,
    comment_deleted_event, comment_json,
};

const AGENT_COMMENT_CHANGE_REFUSAL: &str = "an agent may not edit or delete a comment";
const WINDOW_MINE_REFUSAL: &str = "board.mine answers the cards of an agent";

/// The request types of this module all start with this prefix.
pub const REQUEST_PREFIX: &str = "board.";

/// The answer to one request, the events that every client gets because of
/// it, and the disk failure text when the disk is at fault. `kept` is true
/// when the request changed the board: a no-change answer, a repeated create,
/// a read, and every refusal keep nothing. `deleted_title` names the card of
/// a kept delete. `warnings` are the failures that did not stop the change,
/// for the host to log.
#[derive(Debug)]
pub struct Handled {
    pub response: Response,
    pub events: Vec<Event>,
    pub disk_failure: Option<String>,
    pub kept: bool,
    pub deleted_title: Option<String>,
    pub warnings: Vec<String>,
}

/// What a clear of gone links did: one event per cleared card, the disk
/// failure text when the disk is at fault, and the text of any failure, so
/// that a clear that could not run is never silent.
#[derive(Debug)]
pub struct Cleared {
    pub events: Vec<Event>,
    pub disk_failure: Option<String>,
    pub failure: Option<String>,
}

/// The answer of a request that ran: the success or the failure as `Handled`.
pub(super) fn into_handled(id: u32, outcome: Result<Success, HandlerError>) -> Handled {
    match outcome {
        Ok(success) => Handled {
            response: Response::success(id, success.result),
            kept: !success.events.is_empty(),
            events: success.events,
            disk_failure: None,
            deleted_title: success.deleted_title,
            warnings: success.warnings,
        },
        Err(error) => Handled {
            response: Response::failure_with_fields(id, error.code, error.message, error.fields),
            events: Vec::new(),
            disk_failure: error.disk_failure,
            kept: false,
            deleted_title: None,
            warnings: Vec::new(),
        },
    }
}

pub(super) struct Success {
    pub(super) result: Value,
    pub(super) events: Vec<Event>,
    pub(super) deleted_title: Option<String>,
    pub(super) warnings: Vec<String>,
}

impl Success {
    pub(super) fn read(result: Value) -> Self {
        Self {
            result,
            events: Vec::new(),
            deleted_title: None,
            warnings: Vec::new(),
        }
    }

    fn changed(result: Value, event: Option<Event>) -> Self {
        Self {
            result,
            events: event.into_iter().collect(),
            deleted_title: None,
            warnings: Vec::new(),
        }
    }
}

/// The use cases that the handlers run.
pub struct BoardUseCases {
    pub list: ListBoard,
    pub get: GetCard,
    pub create: CreateCard,
    pub update: UpdateCard,
    pub move_card: MoveCard,
    pub delete: DeleteCard,
    pub add_comment: AddComment,
    pub edit_comment: EditComment,
    pub delete_comment: DeleteComment,
    pub clear: ClearGoneLinks,
    pub read_attachment: ReadAttachment,
    pub begin_upload: BeginUpload,
    pub write_upload_part: WriteUploadPart,
    pub finish_upload: FinishUpload,
    pub delete_attachment: DeleteAttachment,
    pub record_copy: RecordAttachmentCopy,
    /// The files, for the part file of an upload that the connection cannot
    /// hold.
    pub files: Arc<dyn AttachmentFiles>,
}

/// The handlers of the `board.*` requests. They block, so the host runs them
/// on a blocking thread.
pub struct BoardHandlers {
    pub(super) cases: BoardUseCases,
}

impl BoardHandlers {
    #[must_use]
    pub fn new(cases: BoardUseCases) -> Self {
        Self { cases }
    }

    /// Answers a request. `uploads` are the uploads that the connection of
    /// the request has open; only the attachment requests use them.
    #[must_use]
    pub fn handle(
        &self,
        request: &Request,
        requester: &Requester,
        uploads: &dyn OpenUploads,
    ) -> Handled {
        into_handled(request.id, self.route(request, requester, uploads))
    }

    /// Clears the links to an agent or a project that the office no longer
    /// has, and says which cards changed. The host runs it after a delete of
    /// an agent or a project and at start.
    #[must_use]
    pub fn clear_gone_links(&self) -> Cleared {
        match self.cases.clear.run() {
            Ok(cards) => Cleared {
                events: cards.iter().map(card_changed_event).collect(),
                disk_failure: None,
                failure: None,
            },
            Err(error) => Cleared {
                events: Vec::new(),
                failure: Some(error.to_string()),
                disk_failure: HandlerError::from_application(error, &Requester::Window)
                    .disk_failure,
            },
        }
    }

    /// The assignee of a card, for the access check of the host. `None` when
    /// the id is not a card id, the card is not there, or it has no assignee,
    /// so a caller learns nothing about a card that it may not read.
    ///
    /// # Errors
    /// The text of a storage failure.
    pub fn assignee_of(&self, card_id: &str) -> Result<Option<String>, String> {
        let Ok(id) = parse_card_id(card_id) else {
            return Ok(None);
        };
        match self.cases.get.run(id) {
            Ok(card) => Ok(card.assignee_id),
            Err(BoardApplicationError::NotFound) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    fn route(
        &self,
        request: &Request,
        requester: &Requester,
        uploads: &dyn OpenUploads,
    ) -> Result<Success, HandlerError> {
        if is_attachment_request(&request.kind) {
            return self.route_attachment(request, requester, uploads);
        }
        let refused =
            |error: BoardApplicationError| HandlerError::from_application(error, requester);
        match request.kind.as_str() {
            LIST => self.list(requester).map_err(refused),
            GET => self.get(request, requester),
            CREATE => self.create(request, requester),
            UPDATE => self.update(request, requester),
            MOVE => self.move_card(request, requester),
            DELETE => self.delete(request, requester),
            MINE => self.mine(requester),
            COMMENT_ADD => self.add_comment(request, requester),
            COMMENT_EDIT => self.edit_comment(request, requester),
            COMMENT_DELETE => self.delete_comment(request, requester),
            other => Err(HandlerError::not_found(format!(
                "no request of the type {other}"
            ))),
        }
    }

    fn list(&self, requester: &Requester) -> Result<Success, BoardApplicationError> {
        let cards = self.cases.list.run()?;
        let card_json = match requester {
            Requester::Window => card_summary_for_window_json,
            Requester::Agent { .. } => card_summary_json,
        };
        Ok(Success::read(json!({
            "cards": cards.iter().map(card_json).collect::<Vec<_>>(),
        })))
    }

    fn get(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = GetFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let page = self
            .cases
            .get
            .page(parse_card_id(&fields.card_id)?)
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let mut result = json!({
            "card": card_json(&page.card),
            "comments": page.comments.iter().map(comment_json).collect::<Vec<_>>(),
        });
        if matches!(requester, Requester::Window) {
            result["activity"] = json!(
                page.activity
                    .entries
                    .iter()
                    .map(activity_json)
                    .collect::<Vec<_>>()
            );
            result["activity_trimmed"] = json!(page.activity.trimmed);
            result["attachments"] = json!(
                self.cases
                    .read_attachment
                    .list(page.card.id)
                    .map_err(|error| HandlerError::from_application(error, requester))?
                    .iter()
                    .map(|stored| attachment_json(&stored.attachment, stored.is_missing))
                    .collect::<Vec<_>>()
            );
        }
        Ok(Success::read(result))
    }

    /// The cards that the agent holds, in the shape of the agent's list.
    fn mine(&self, requester: &Requester) -> Result<Success, HandlerError> {
        let Requester::Agent { id, .. } = requester else {
            return Err(HandlerError::invalid(WINDOW_MINE_REFUSAL));
        };
        let cards = self
            .cases
            .list
            .run()
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let own = cards
            .iter()
            .filter(|card| card.assignee_id.as_deref() == Some(id.as_str()))
            .map(card_summary_json)
            .collect::<Vec<_>>();
        Ok(Success::read(json!({"cards": own})))
    }

    fn create(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = CreateFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let created = self
            .cases
            .create
            .run(&CreateCardInput {
                title: fields.title,
                note: fields.note,
                status: parse_status(&fields.status)?,
                project_id: fields.project_id,
                assignee_id: fields.assignee_id,
                changer: requester.changer(),
                request_key: fields.request_key,
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let event = (!created.repeated).then(|| card_changed_event(&created.card));
        Ok(Success::changed(
            json!({
                "card": card_summary_json(&created.card),
                "repeated": created.repeated,
            }),
            event,
        ))
    }

    fn update(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = UpdateFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let status = fields.status.as_deref().map(parse_status).transpose()?;
        let updated = self
            .cases
            .update
            .run(UpdateCardInput {
                id: parse_card_id(&fields.card_id)?,
                expected_version: fields.expected_version,
                title: fields.title,
                note: fields.note,
                status,
                project_id: fields.project_id,
                assignee_id: fields.assignee_id,
                changer: requester.changer(),
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let event = updated.changed.then(|| card_changed_event(&updated.card));
        Ok(Success::changed(
            json!({
                "card": card_summary_json(&updated.card),
                "changed": updated.changed,
            }),
            event,
        ))
    }

    fn move_card(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = MoveFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let moved = self
            .cases
            .move_card
            .run(&MoveCardInput {
                id: parse_card_id(&fields.card_id)?,
                status: parse_status(&fields.status)?,
                expected_version: fields.expected_version,
                changer: requester.changer(),
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let event = moved.changed.then(|| card_changed_event(&moved.card));
        Ok(Success::changed(
            json!({
                "card": card_summary_json(&moved.card),
                "changed": moved.changed,
            }),
            event,
        ))
    }

    fn delete(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = DeleteFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let removed = self
            .cases
            .delete
            .run(DeleteCardInput {
                id: parse_card_id(&fields.card_id)?,
                expected_version: fields.expected_version,
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let card = removed.card;
        let event = card_deleted_event(&card, &requester.changer());
        Ok(Success {
            deleted_title: Some(card.title.as_str().to_owned()),
            warnings: removed
                .unremoved_files
                .iter()
                .map(|id| format!("the attachment file {id} of a deleted card was not removed"))
                .collect(),
            ..Success::changed(json!({"card_id": card.id.to_string()}), Some(event))
        })
    }
}

impl BoardHandlers {
    fn add_comment(
        &self,
        request: &Request,
        requester: &Requester,
    ) -> Result<Success, HandlerError> {
        let fields = CommentAddFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let added = self
            .cases
            .add_comment
            .run(&AddCommentInput {
                card_id: parse_card_id(&fields.card_id)?,
                text: fields.text,
                author: requester.comment_author(),
                mention_ids: Vec::new(),
                required_assignee: requester.required_assignee(),
                request_key: fields.request_key,
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let event = (!added.repeated).then(|| comment_changed_event(&added.comment));
        Ok(Success::changed(
            json!({
                "comment": comment_json(&added.comment),
                "repeated": added.repeated,
            }),
            event,
        ))
    }

    fn edit_comment(
        &self,
        request: &Request,
        requester: &Requester,
    ) -> Result<Success, HandlerError> {
        refuse_agent_comment_change(requester)?;
        let fields = CommentEditFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let comment = self
            .cases
            .edit_comment
            .run(&EditCommentInput {
                id: parse_comment_id(&fields.comment_id)?,
                text: fields.text,
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        Ok(Success::changed(
            json!({"comment": comment_json(&comment)}),
            Some(comment_changed_event(&comment)),
        ))
    }

    fn delete_comment(
        &self,
        request: &Request,
        requester: &Requester,
    ) -> Result<Success, HandlerError> {
        refuse_agent_comment_change(requester)?;
        let fields = CommentDeleteFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let removed = self
            .cases
            .delete_comment
            .run(&DeleteCommentInput {
                id: parse_comment_id(&fields.comment_id)?,
                remover: requester.changer(),
            })
            .map_err(|error| HandlerError::from_application(error, requester))?;
        let comment = &removed.comment;
        Ok(Success {
            result: json!({"comment_id": comment.id.to_string()}),
            events: vec![
                comment_deleted_event(comment.card_id, comment.id),
                activity_added_event(comment.card_id, &removed.activity),
            ],
            deleted_title: None,
            warnings: Vec::new(),
        })
    }
}

fn refuse_agent_comment_change(requester: &Requester) -> Result<(), HandlerError> {
    match requester {
        Requester::Window => Ok(()),
        Requester::Agent { .. } => Err(HandlerError::refused(AGENT_COMMENT_CHANGE_REFUSAL)),
    }
}

fn parse_comment_id(text: &str) -> Result<CommentId, HandlerError> {
    text.parse::<CommentId>()
        .ok()
        .filter(|id| id.to_string() == text)
        .ok_or_else(|| {
            HandlerError::invalid(format!("comment_id is not a valid identifier: {text}"))
        })
}

/// Reads a card id in its standard text only, so an id has one spelling on
/// the wire.
pub(super) fn parse_card_id(text: &str) -> Result<CardId, HandlerError> {
    text.parse::<CardId>()
        .ok()
        .filter(|id| id.to_string() == text)
        .ok_or_else(|| HandlerError::invalid(format!("card_id is not a valid identifier: {text}")))
}

fn parse_status(text: &str) -> Result<CardStatus, HandlerError> {
    text.parse().map_err(|_| {
        HandlerError::invalid(format!(
            "status must be todo, doing, blocked, or done: {text}"
        ))
    })
}

#[cfg(test)]
#[path = "board_handlers.tests.rs"]
mod tests;
