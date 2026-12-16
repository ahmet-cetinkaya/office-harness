// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::AgentId;
use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::waiting_requests::reason_json;
use crate::bridges::{AcceptedAnswer, AnswerBridge, AnswerFailure, AnswerRequest};

const ANSWER_REQUEST: &str = "needs_you.answer";
const AGENT_ID_FIELD: &str = "agent_id";
const TEXT_FIELD: &str = "text";
const REPORT_ID_FIELD: &str = "report_id";
const EVENT_ID_FIELD: &str = "event_id";
const ACCEPTED_RESULT: &str = "accepted";

/// Runs the person's `needs_you.answer` request (0055/D10), ahead of the
/// notification gateway that answers the rest of `needs_you.`. The use cases
/// block, so the call runs on a blocking thread.
#[derive(Clone)]
pub struct AnswerGateway {
    bridge: Arc<AnswerBridge>,
}

impl AnswerGateway {
    #[must_use]
    pub fn new(bridge: AnswerBridge) -> Self {
        Self {
            bridge: Arc::new(bridge),
        }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind == ANSWER_REQUEST
    }

    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        let bridge = Arc::clone(&self.bridge);
        spawn_blocking(move || run(&bridge, &request))
            .await
            .unwrap_or_else(|error| {
                Response::failure(
                    id,
                    ErrorCode::Internal,
                    format!("the request task failed: {error}"),
                )
            })
    }
}

fn run(bridge: &AnswerBridge, request: &Request) -> Response {
    let answer_request = match answer_request_of(request) {
        Ok(answer_request) => answer_request,
        Err(message) => return Response::failure(request.id, ErrorCode::Invalid, message),
    };
    match bridge.answer(&answer_request) {
        Ok(accepted) => Response::success(request.id, accepted_json(&accepted)),
        Err(AnswerFailure::Refused(reason)) => {
            Response::failure(request.id, ErrorCode::Refused, reason)
        }
        Err(AnswerFailure::Internal(reason)) => {
            Response::failure(request.id, ErrorCode::Internal, reason)
        }
    }
}

fn answer_request_of(request: &Request) -> Result<AnswerRequest, String> {
    let agent_id = text_field(request, AGENT_ID_FIELD)?;
    Ok(AnswerRequest {
        agent_id: AgentId::from_uuid_text(agent_id)
            .ok_or_else(|| format!("{AGENT_ID_FIELD} is not an agent id"))?,
        text: text_field(request, TEXT_FIELD)?.to_owned(),
        report_id: nullable_text_field(request, REPORT_ID_FIELD)?,
        event_id: text_field(request, EVENT_ID_FIELD)?.to_owned(),
    })
}

fn text_field<'a>(request: &'a Request, field: &str) -> Result<&'a str, String> {
    request
        .fields
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{field} must be text"))
}

fn nullable_text_field(request: &Request, field: &str) -> Result<Option<String>, String> {
    match request.fields.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{field} must be text or null")),
    }
}

fn accepted_json(accepted: &AcceptedAnswer) -> Value {
    json!({
        "result": ACCEPTED_RESULT,
        "place": accepted.place,
        "wait_reason": reason_json(&accepted.reason),
        "waits_for_wake": accepted.waits_for_wake,
    })
}
