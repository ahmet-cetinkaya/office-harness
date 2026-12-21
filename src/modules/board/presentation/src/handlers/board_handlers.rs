// SPDX-License-Identifier: AGPL-3.0-or-later

use board_application::common::errors::BoardApplicationError;
use board_application::services::{
    ClearGoneLinks, CreateCard, CreateCardInput, DeleteCard, DeleteCardInput, GetCard, ListBoard,
    MoveCard, MoveCardInput, UpdateCard, UpdateCardInput,
};
use board_domain::{CardId, CardStatus};
use serde_json::{Value, json};
use wire::{Event, Request, Response};

use super::handler_error::HandlerError;
use super::requester::Requester;
use crate::contracts::{
    CREATE, CreateFields, DELETE, DeleteFields, GET, GetFields, LIST, MOVE, MoveFields, UPDATE,
    UpdateFields,
};
use crate::mappings::{
    card_changed_event, card_deleted_event, card_json, card_summary_for_window_json,
    card_summary_json,
};

/// The request types of this module all start with this prefix.
pub const REQUEST_PREFIX: &str = "board.";

/// The answer to one request, the events that every client gets because of
/// it, and the disk failure text when the disk is at fault. `kept` is true
/// when the request changed the board: a no-change answer, a repeated create,
/// a read, and every refusal keep nothing. `deleted_title` names the card of
/// a kept delete.
#[derive(Debug)]
pub struct Handled {
    pub response: Response,
    pub events: Vec<Event>,
    pub disk_failure: Option<String>,
    pub kept: bool,
    pub deleted_title: Option<String>,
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

struct Success {
    result: Value,
    events: Vec<Event>,
    deleted_title: Option<String>,
}

impl Success {
    fn read(result: Value) -> Self {
        Self {
            result,
            events: Vec::new(),
            deleted_title: None,
        }
    }

    fn changed(result: Value, event: Option<Event>) -> Self {
        Self {
            result,
            events: event.into_iter().collect(),
            deleted_title: None,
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
    pub clear: ClearGoneLinks,
}

/// The handlers of the `board.*` requests. They block, so the host runs them
/// on a blocking thread.
pub struct BoardHandlers {
    cases: BoardUseCases,
}

impl BoardHandlers {
    #[must_use]
    pub fn new(cases: BoardUseCases) -> Self {
        Self { cases }
    }

    #[must_use]
    pub fn handle(&self, request: &Request, requester: &Requester) -> Handled {
        let id = request.id;
        match self.route(request, requester) {
            Ok(success) => Handled {
                response: Response::success(id, success.result),
                kept: !success.events.is_empty(),
                events: success.events,
                disk_failure: None,
                deleted_title: success.deleted_title,
            },
            Err(error) => Handled {
                response: Response::failure_with_fields(
                    id,
                    error.code,
                    error.message,
                    error.fields,
                ),
                events: Vec::new(),
                disk_failure: error.disk_failure,
                kept: false,
                deleted_title: None,
            },
        }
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

    fn route(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let refused =
            |error: BoardApplicationError| HandlerError::from_application(error, requester);
        match request.kind.as_str() {
            LIST => self.list(requester).map_err(refused),
            GET => self.get(request, requester),
            CREATE => self.create(request, requester),
            UPDATE => self.update(request, requester),
            MOVE => self.move_card(request, requester),
            DELETE => self.delete(request, requester),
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
        let card = self
            .cases
            .get
            .run(parse_card_id(&fields.card_id)?)
            .map_err(|error| HandlerError::from_application(error, requester))?;
        Ok(Success::read(json!({"card": card_json(&card)})))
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
        let event = card_deleted_event(&removed, &requester.changer());
        Ok(Success {
            deleted_title: Some(removed.title.as_str().to_owned()),
            ..Success::changed(json!({"card_id": removed.id.to_string()}), Some(event))
        })
    }
}

/// Reads a card id in its standard text only, so an id has one spelling on
/// the wire.
fn parse_card_id(text: &str) -> Result<CardId, HandlerError> {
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
