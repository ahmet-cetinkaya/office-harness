// SPDX-License-Identifier: AGPL-3.0-or-later

use board_application::services::{
    CreateCard, CreateCardInput, GetCard, ListBoard, MoveCard, MoveCardInput,
};
use board_domain::{CardId, CardStatus};
use serde_json::{Value, json};
use wire::{Event, Request, Response};

use super::handler_error::HandlerError;
use crate::contracts::{CREATE, CreateFields, GET, GetFields, LIST, MOVE, MoveFields};
use crate::mappings::{card_changed_event, card_json, card_summary_json};

/// The request types of this module all start with this prefix.
pub const REQUEST_PREFIX: &str = "board.";

/// The answer to one request, the events that every client gets because of
/// it, and the disk failure text when the disk is at fault.
#[derive(Debug)]
pub struct Handled {
    pub response: Response,
    pub events: Vec<Event>,
    pub disk_failure: Option<String>,
}

struct Success {
    result: Value,
    events: Vec<Event>,
}

impl Success {
    fn read(result: Value) -> Self {
        Self {
            result,
            events: Vec::new(),
        }
    }
}

/// The handlers of the `board.*` requests. They block, so the host runs them
/// on a blocking thread.
pub struct BoardHandlers {
    list: ListBoard,
    get: GetCard,
    create: CreateCard,
    move_card: MoveCard,
}

impl BoardHandlers {
    #[must_use]
    pub fn new(list: ListBoard, get: GetCard, create: CreateCard, move_card: MoveCard) -> Self {
        Self {
            list,
            get,
            create,
            move_card,
        }
    }

    #[must_use]
    pub fn handle(&self, request: &Request) -> Handled {
        let id = request.id;
        match self.route(request) {
            Ok(success) => Handled {
                response: Response::success(id, success.result),
                events: success.events,
                disk_failure: None,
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
            },
        }
    }

    fn route(&self, request: &Request) -> Result<Success, HandlerError> {
        match request.kind.as_str() {
            LIST => self.list(),
            GET => self.get(request),
            CREATE => self.create(request),
            MOVE => self.move_card(request),
            other => Err(HandlerError::not_found(format!(
                "no request of the type {other}"
            ))),
        }
    }

    fn list(&self) -> Result<Success, HandlerError> {
        let cards = self.list.run()?;
        Ok(Success::read(json!({
            "cards": cards.iter().map(card_summary_json).collect::<Vec<_>>(),
        })))
    }

    fn get(&self, request: &Request) -> Result<Success, HandlerError> {
        let fields = GetFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let card = self.get.run(parse_card_id(&fields.card_id)?)?;
        Ok(Success::read(json!({"card": card_json(&card)})))
    }

    fn create(&self, request: &Request) -> Result<Success, HandlerError> {
        let fields = CreateFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let created = self.create.run(&CreateCardInput {
            title: fields.title,
            note: fields.note,
            status: parse_status(&fields.status)?,
            request_key: fields.request_key,
        })?;
        let events = if created.repeated {
            Vec::new()
        } else {
            vec![card_changed_event(&created.card)]
        };
        Ok(Success {
            result: json!({
                "card": card_summary_json(&created.card),
                "repeated": created.repeated,
            }),
            events,
        })
    }

    fn move_card(&self, request: &Request) -> Result<Success, HandlerError> {
        let fields = MoveFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let moved = self.move_card.run(MoveCardInput {
            id: parse_card_id(&fields.card_id)?,
            status: parse_status(&fields.status)?,
            expected_version: fields.expected_version,
        })?;
        let events = if moved.changed {
            vec![card_changed_event(&moved.card)]
        } else {
            Vec::new()
        };
        Ok(Success {
            result: json!({
                "card": card_summary_json(&moved.card),
                "changed": moved.changed,
            }),
            events,
        })
    }
}

fn parse_card_id(text: &str) -> Result<CardId, HandlerError> {
    text.parse()
        .map_err(|_| HandlerError::invalid(format!("card_id is not a valid identifier: {text}")))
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
