// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::Clock;
use memory_domain::Scope;
use memory_presentation::{StorageFailure, is_person_change};
use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_memory::record_detail;
use crate::bootstrap::{MemoryServices, ServerLog};
use crate::bridges::{BoardJournal, DeleteTarget, SystemClock};

const REQUEST_PREFIX: &str = "memory.";
const QUESTION_OPEN: &str = "memory.delete_question.open";
const QUESTION_CLOSE: &str = "memory.delete_question.close";

/// The person's `memory.*` requests. The agent connection never routes here;
/// the requests of agents go through `agent_memory` (0100).
#[derive(Clone)]
pub struct MemoryGateway {
    memory: MemoryServices,
    journal: Arc<BoardJournal>,
    log: ServerLog,
}

impl MemoryGateway {
    #[must_use]
    pub fn new(memory: MemoryServices, journal: Arc<BoardJournal>, log: ServerLog) -> Self {
        Self {
            memory,
            journal,
            log,
        }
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
            kind if is_person_change(kind) => return self.change(request),
            _ => return self.answer_person(request),
        };
        match answered {
            Ok(result) => Response::success(request.id, result),
            Err((code, message)) => Response::failure(request.id, code, message),
        }
    }

    fn answer_person(&self, request: &Request) -> Response {
        let handled = self.memory.person_handlers.handle(request);
        self.report(handled.storage_failure.as_ref());
        if let Some(scope) = &handled.changed {
            self.memory.news.changed(scope);
        }
        handled.response
    }

    /// Runs a change of the person and records it. The gate of the secrets is
    /// held to the end of the record, as for a write of an agent (0100/D4).
    fn change(&self, request: &Request) -> Response {
        let memory = &self.memory;
        let held = memory.texts.hold();
        let handled = memory.change_handlers.handle(
            request,
            &**memory.texts.redactor(),
            &|scope| self.scope_name(scope).is_some(),
            Clock::now(&SystemClock),
        );
        if let Some(kept) = &handled.kept {
            let name = self.scope_name(&kept.scope).unwrap_or_default();
            let detail = record_detail(&kept.scope, &name, &kept.title);
            self.journal.memory_changed_by_person(kept.action, &detail);
        }
        drop(held);
        self.report(handled.storage_failure.as_ref());
        if let Some(kept) = &handled.kept {
            memory.news.changed(&kept.scope);
        }
        handled.response
    }

    /// `None` also when the office cannot be read; the log says why.
    fn scope_name(&self, scope: &Scope) -> Option<String> {
        self.memory.reach.scope_name(scope).unwrap_or_else(|error| {
            self.log
                .error(&format!("the name of a memory cannot be read: {error}"));
            None
        })
    }

    fn report(&self, failure: Option<&StorageFailure>) {
        if let Some(failure) = failure.filter(|failure| failure.is_disk_failure) {
            self.memory.alerts.report_disk_failure(&failure.message);
        }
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
