// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::services::{FileReference, ReferenceSide, ReferenceSource};
use kernel::AgentId;
use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::waiting_requests::reason_json;
use crate::bridges::{AcceptedReferences, ReferencesBridge, ReferencesFailure, ReferencesRequest};

const REFERENCES_REQUEST: &str = "agent.references.send";
const AGENT_ID_FIELD: &str = "agent_id";
const MESSAGE_FIELD: &str = "message";
const REFERENCES_FIELD: &str = "references";
/// The most references that one send carries; the tray of the desktop holds
/// the same number.
const REFERENCES_LIMIT: usize = 50;

/// Runs the person's `agent.references.send` request (0091/D10, D13). The
/// kind is not in `ALLOWED_REQUESTS`, so the agent connection never reaches
/// it (0091/PB-5). The use cases block, so the call runs on a blocking
/// thread.
#[derive(Clone)]
pub struct ReferencesGateway {
    bridge: Arc<ReferencesBridge>,
}

impl ReferencesGateway {
    #[must_use]
    pub fn new(bridge: ReferencesBridge) -> Self {
        Self {
            bridge: Arc::new(bridge),
        }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind == REFERENCES_REQUEST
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

fn run(bridge: &ReferencesBridge, request: &Request) -> Response {
    let send = match send_of(request) {
        Ok(send) => send,
        Err(message) => return Response::failure(request.id, ErrorCode::Invalid, message),
    };
    match bridge.send(&send) {
        Ok(accepted) => Response::success(request.id, accepted_json(&accepted)),
        Err(ReferencesFailure::Invalid(reason)) => {
            Response::failure(request.id, ErrorCode::Invalid, reason)
        }
        Err(ReferencesFailure::Refused(reason)) => {
            Response::failure(request.id, ErrorCode::Refused, reason)
        }
        Err(ReferencesFailure::Internal(reason)) => {
            Response::failure(request.id, ErrorCode::Internal, reason)
        }
    }
}

fn send_of(request: &Request) -> Result<ReferencesRequest, String> {
    let agent_id = request
        .fields
        .get(AGENT_ID_FIELD)
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)
        .ok_or_else(|| format!("{AGENT_ID_FIELD} is not an agent id"))?;
    let listed = request
        .fields
        .get(REFERENCES_FIELD)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{REFERENCES_FIELD} must be a list"))?;
    if listed.len() > REFERENCES_LIMIT {
        return Err(format!("The tray holds {REFERENCES_LIMIT} references"));
    }
    let references = listed
        .iter()
        .enumerate()
        .map(|(index, reference)| {
            reference_of(reference).map_err(|problem| format!("Reference {}: {problem}", index + 1))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ReferencesRequest {
        agent_id,
        message: nullable_text(request.fields.get(MESSAGE_FIELD), MESSAGE_FIELD)?,
        references,
    })
}

fn reference_of(reference: &Value) -> Result<FileReference, String> {
    Ok(FileReference {
        path: text_of(reference, "path")?,
        side: side_of(&text_of(reference, "side")?)?,
        source: source_of(&text_of(reference, "source")?)?,
        first: line_of(reference, "first")?,
        last: line_of(reference, "last")?,
        note: nullable_text(reference.get("note"), "note")?,
        commit: nullable_text(reference.get("commit"), "commit")?,
    })
}

fn text_of(object: &Value, field: &str) -> Result<String, String> {
    object
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{field} must be text"))
}

fn nullable_text(value: Option<&Value>, field: &str) -> Result<Option<String>, String> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{field} must be text or null")),
    }
}

fn line_of(object: &Value, field: &str) -> Result<u32, String> {
    object
        .get(field)
        .and_then(Value::as_u64)
        .and_then(|number| u32::try_from(number).ok())
        .ok_or_else(|| format!("{field} must be a line number"))
}

fn side_of(word: &str) -> Result<ReferenceSide, String> {
    match word {
        "new" => Ok(ReferenceSide::New),
        "old" => Ok(ReferenceSide::Old),
        _ => Err("side must be new or old".to_owned()),
    }
}

fn source_of(word: &str) -> Result<ReferenceSource, String> {
    match word {
        "file" => Ok(ReferenceSource::File),
        "since_last_commit" => Ok(ReferenceSource::SinceLastCommit),
        "against_base" => Ok(ReferenceSource::AgainstBase),
        _ => Err("source must be file, since_last_commit, or against_base".to_owned()),
    }
}

fn accepted_json(accepted: &AcceptedReferences) -> Value {
    json!({
        "entry_id": accepted.entry_id.as_uuid_text(),
        "position": accepted.shown.place,
        "reason": reason_json(&accepted.shown.reason),
        "waits_for_wake": accepted.shown.waits_for_wake,
    })
}
