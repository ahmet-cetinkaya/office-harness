// SPDX-License-Identifier: AGPL-3.0-or-later

//! `office.protection` and `protection.changed`: the state of the private
//! files that the Office token card shows (0080/FR-005, contract
//! `protection.md`), and `office.shared_service`: whether a shared `opencode`
//! service runs beside the sessions (0116/FR-001). Only the user's
//! connections answer the requests; the agent connection never routes to
//! them.

use std::sync::Arc;

use serde_json::{Map, Value, json};
use wire::{ErrorCode, Event, Request, Response};

use crate::bridges::{NotHiddenReason, ProtectionState, SessionConfinement, shared_service_runs};

const OFFICE_PROTECTION: &str = "office.protection";
const OFFICE_SHARED_SERVICE: &str = "office.shared_service";
const PROTECTION_CHANGED_EVENT: &str = "protection.changed";

const NOT_HIDDEN: &str = "not_hidden";
const NO_SESSION: &str = "no_session";
const HIDDEN_FILE_READS: &str = "hidden_file_reads";

/// The body of the answer and of the event: the state and its reason in
/// words, or `null`.
#[must_use]
pub fn protection_fields(state: &ProtectionState) -> Map<String, Value> {
    let (name, reason) = match state {
        ProtectionState::NotHidden(reason) => (NOT_HIDDEN, Some(reason.words())),
        ProtectionState::NoSession(reason) => {
            (NO_SESSION, reason.as_ref().map(NotHiddenReason::words))
        }
        ProtectionState::HiddenFileReads => (HIDDEN_FILE_READS, None),
    };
    let mut fields = Map::new();
    fields.insert("state".to_owned(), json!(name));
    fields.insert("reason".to_owned(), json!(reason));
    fields
}

/// `protection.changed`: the full state, which clients replace their copy
/// with.
#[must_use]
pub fn protection_changed_event(state: &ProtectionState) -> Event {
    Event::new(PROTECTION_CHANGED_EVENT, protection_fields(state))
}

/// Answers both requests from the running sessions.
#[derive(Clone)]
pub struct ProtectionGateway {
    confinement: Arc<SessionConfinement>,
}

impl ProtectionGateway {
    #[must_use]
    pub fn new(confinement: Arc<SessionConfinement>) -> Self {
        Self { confinement }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind == OFFICE_PROTECTION
    }

    /// Apart from `accepts`, because the look at the processes takes longer
    /// than an answer may hold up the connection.
    #[must_use]
    pub fn looks_for_a_service(kind: &str) -> bool {
        kind == OFFICE_SHARED_SERVICE
    }

    #[must_use]
    pub fn handle(&self, request: &Request) -> Response {
        refused_field(request).unwrap_or_else(|| {
            Response::success(
                request.id,
                Value::Object(protection_fields(&self.confinement.protection_state())),
            )
        })
    }

    pub async fn shared_service(&self, request: Request) -> Response {
        if let Some(refusal) = refused_field(&request) {
            return refusal;
        }
        let runs = self.runs_beside_a_shared_service().await;
        Response::success(request.id, json!({ "runs": runs }))
    }

    /// Whether a session runs and a shared service beside it. A look that
    /// fails counts as no service.
    async fn runs_beside_a_shared_service(&self) -> bool {
        !self.confinement.running().is_empty()
            && tokio::task::spawn_blocking(shared_service_runs)
                .await
                .unwrap_or(false)
    }
}

/// Neither request takes a field.
fn refused_field(request: &Request) -> Option<Response> {
    let field = request.fields.keys().next()?;
    Some(Response::failure(
        request.id,
        ErrorCode::Invalid,
        format!("{} takes no field; it got {field}", request.kind),
    ))
}

#[cfg(test)]
#[path = "protection_requests.tests.rs"]
mod tests;
