// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::interfaces::Clock;
use backup_domain::nameless_text;
use jiff::tz::TimeZone;
use kernel::Timestamp;
use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::OfficeScope;
use memory_domain::Scope;
use memory_presentation::{
    ExportFacts, MeaningRequest, PersonHost, StorageFailure, answer_review, is_export,
    is_person_change, is_review, is_undo, scope_in,
};
use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_memory::record_detail;
use super::meaning_requests::MeaningGateway;
use super::schedule_requests::ScheduleGateway;
use crate::bootstrap::{MemoryServices, ServerLog};
use crate::bridges::{BoardJournal, DeleteTarget, SystemClock, reviewed_scope_of};

const REQUEST_PREFIX: &str = "memory.";
const WEEKLY_REVIEW_SET: &str = "memory.weekly_review.set";
const QUESTION_OPEN: &str = "memory.delete_question.open";
const QUESTION_CLOSE: &str = "memory.delete_question.close";

/// The person's `memory.*` requests. The agent connection never routes here;
/// the requests of agents go through `agent_memory` (0100).
#[derive(Clone)]
pub struct MemoryGateway {
    memory: MemoryServices,
    schedules: ScheduleGateway,
    journal: Arc<BoardJournal>,
    log: ServerLog,
}

impl PersonHost for MemoryGateway {
    fn has_scope(&self, scope: &Scope) -> bool {
        self.scope_name(scope).is_some()
    }

    fn office(&self) -> Result<Vec<OfficeScope>, MemoryApplicationError> {
        self.memory
            .reach
            .office()
            .map_err(|message| MemoryApplicationError::Storage {
                message,
                is_disk_failure: false,
            })
    }

    fn weekly_review(&self, scope: &Scope) -> Value {
        self.schedules.weekly_review_json(&reviewed_scope_of(scope))
    }
}

impl MemoryGateway {
    #[must_use]
    pub fn new(
        memory: MemoryServices,
        schedules: ScheduleGateway,
        journal: Arc<BoardJournal>,
        log: ServerLog,
    ) -> Self {
        Self {
            memory,
            schedules,
            journal,
            log,
        }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind.starts_with(REQUEST_PREFIX)
    }

    pub async fn handle(&self, request: Request) -> Response {
        if MeaningRequest::accepts(&request.kind) {
            let meaning = MeaningGateway::new(Arc::clone(&self.memory.meaning));
            return meaning.handle(&request, &self.journal).await;
        }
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
            WEEKLY_REVIEW_SET => return self.set_weekly_review(request),
            kind if is_review(kind) => return answer_review(&*self.memory.reviews, request),
            QUESTION_CLOSE => self.close_question(request),
            kind if is_person_change(kind) || is_undo(kind) => return self.change(request),
            kind if is_export(kind) => return self.export(request),
            _ => return self.answer_person(request),
        };
        match answered {
            Ok(result) => Response::success(request.id, result),
            Err((code, message)) => Response::failure(request.id, code, message),
        }
    }

    /// The rest of the fields is the schedules' to read.
    fn set_weekly_review(&self, request: &Request) -> Response {
        match scope_in(&request.fields) {
            Ok(scope) if self.scope_name(&scope).is_none() => {
                let gone = MemoryApplicationError::NotFound.to_string();
                Response::failure(request.id, ErrorCode::NotFound, gone)
            }
            Ok(scope) => self
                .schedules
                .set_weekly_review(request, &reviewed_scope_of(&scope)),
            Err(message) => Response::failure(request.id, ErrorCode::Invalid, message),
        }
    }

    fn answer_person(&self, request: &Request) -> Response {
        let handled = self.memory.person_handlers.handle(request, self);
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
        let redactor = &**memory.texts.redactor();
        let now = Clock::now(&SystemClock);
        let handled = if is_undo(&request.kind) {
            memory.undo_handlers.handle(request, redactor, now)
        } else {
            let scope_exists = |scope: &Scope| self.scope_name(scope).is_some();
            memory
                .change_handlers
                .handle(request, redactor, &scope_exists, now)
        };
        if let Some(kept) = &handled.kept {
            let name = self.name_or_log(memory.reach.recorded_name(&kept.scope));
            let name = name.unwrap_or_default();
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

    /// The files of an export, which the window writes (0101 D5). The gate is
    /// held as for the export of the office, so a store that opened since the
    /// start gives its values first.
    fn export(&self, request: &Request) -> Response {
        let held = self.memory.texts.hold();
        let without_secrets = |text: &str| nameless_text(held.replaced(text));
        let zone = TimeZone::system();
        let day_of = |time: Timestamp| day_in(&zone, time);
        let facts = ExportFacts {
            now: Clock::now(&SystemClock),
            day_of: &day_of,
            without_secrets: &without_secrets,
        };
        let handled =
            self.memory
                .person_handlers
                .export(request, |scope| self.scope_name(scope), &facts);
        drop(held);
        self.report(handled.storage_failure.as_ref());
        handled.response
    }

    /// `None` also when the office cannot be read; the log says why.
    fn scope_name(&self, scope: &Scope) -> Option<String> {
        self.name_or_log(self.memory.reach.scope_name(scope))
    }

    fn name_or_log(&self, name: Result<Option<String>, String>) -> Option<String> {
        name.unwrap_or_else(|error| {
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

/// The day of a time where the person is, as "2026-12-27".
fn day_in(zone: &TimeZone, time: Timestamp) -> String {
    jiff::Timestamp::from_millisecond(time.as_unix_millis())
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(zone.clone())
        .date()
        .to_string()
}
