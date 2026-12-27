// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use crate::bootstrap::MemoryServices;
use crate::bridges::DeleteTarget;

const REQUEST_PREFIX: &str = "memory.";
const QUESTION_OPEN: &str = "memory.delete_question.open";
const QUESTION_CLOSE: &str = "memory.delete_question.close";

/// The person's `memory.*` requests. The agent connection never routes here;
/// the requests of agents go through `agent_memory` (0100).
#[derive(Clone)]
pub struct MemoryGateway {
    memory: MemoryServices,
}

impl MemoryGateway {
    #[must_use]
    pub fn new(memory: MemoryServices) -> Self {
        Self { memory }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind.starts_with(REQUEST_PREFIX)
    }

    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || gateway.run(&request))
            .await
            .unwrap_or_else(|error| {
                let message = format!("the request task failed: {error}");
                Response::failure(id, ErrorCode::Internal, message)
            })
    }

    fn run(&self, request: &Request) -> Response {
        let answered = match request.kind.as_str() {
            QUESTION_OPEN => self.open_question(request),
            QUESTION_CLOSE => self.close_question(request),
            _ => return self.answer_person(request),
        };
        match answered {
            Ok(result) => Response::success(request.id, result),
            Err((code, message)) => Response::failure(request.id, code, message),
        }
    }

    fn answer_person(&self, request: &Request) -> Response {
        let handled = self.memory.person_handlers.handle(request);
        if let Some(failure) = &handled.storage_failure
            && failure.is_disk_failure
        {
            self.memory.alerts.report_disk_failure(&failure.message);
        }
        if let Some(scope) = &handled.changed {
            self.memory.news.changed(scope);
        }
        handled.response
    }

    /// Keeps the agents out of the memory that a delete would take, while the
    /// person reads the number.
    fn open_question(&self, request: &Request) -> Result<Value, (ErrorCode, String)> {
        let target = DeleteTarget::named_in(&request.fields).ok_or_else(|| {
            let message = "name one of team_id, project_id, and agent_id";
            (ErrorCode::Invalid, message.to_owned())
        })?;
        let scopes = self
            .memory
            .scopes
            .scopes_of(&target)
            .map_err(|error| (ErrorCode::Internal, error))?;
        let question = self
            .memory
            .scopes
            .deletes()
            .ask(scopes)
            .map_err(|error| (ErrorCode::Internal, error.to_string()))?;
        Ok(json!({
            "question_id": question.id.to_string(),
            "entry_count": question.entry_count,
        }))
    }

    /// Closing a question that is over already is no error.
    fn close_question(&self, request: &Request) -> Result<Value, (ErrorCode, String)> {
        let id = request
            .fields
            .get("question_id")
            .and_then(Value::as_str)
            .and_then(|id| id.parse().ok())
            .ok_or_else(|| (ErrorCode::Invalid, "question_id is not valid".to_owned()))?;
        self.memory.scopes.deletes().end_question(id);
        Ok(json!({}))
    }
}
