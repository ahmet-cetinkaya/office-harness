// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::visible_text;
use memory_application::common::errors::MemoryApplicationError;
use memory_domain::{MemoryId, Scope};
use serde_json::{Value, json};
use wire::{ErrorCode, Request, Response};

use crate::contracts::{ReviewAgentsFields, ReviewEndFields, ReviewStartFields};

const AGENTS: &str = "memory.review.agents";
const START: &str = "memory.review.start";
const END: &str = "memory.review.end";
const AGENT_FIELD: &str = "agent_id";
const CANNOT_REVIEW: &str =
    "only a running or asleep agent that is no temp and that can read this memory can review it";

/// True for the requests of the person about a review (0101/FR-009).
#[must_use]
pub fn is_review(kind: &str) -> bool {
    matches!(kind, AGENTS | START | END)
}

/// An agent that can review a memory.
pub struct ReviewCandidate {
    pub agent_id: String,
    pub name: String,
    pub status: &'static str,
}

/// Why a review did not start.
pub enum ReviewRefusal {
    /// The agent cannot read the memory, is a temp, or does not run.
    AgentCannotReview,
    Memory(MemoryApplicationError),
    /// The queue of the agent took no request.
    NotQueued(String),
    /// The office could not be read; the log says why.
    Unreadable,
}

/// The queue and the agents, which the host owns.
pub trait ReviewHost: Send + Sync {
    /// `None` for a project or a team that is not there.
    ///
    /// # Errors
    /// `Unreadable`.
    fn candidates(&self, scope: &Scope) -> Result<Option<Vec<ReviewCandidate>>, ReviewRefusal>;

    /// # Errors
    /// Why no review started; nothing waits in a queue then.
    fn start(&self, scope: Scope, agent_id: &str) -> Result<MemoryId, ReviewRefusal>;

    /// Ends the review for the person; nothing when it ended already.
    fn end(&self, id: MemoryId);
}

/// Answers the requests of the person about a review.
#[must_use]
pub fn answer_review(host: &dyn ReviewHost, request: &Request) -> Response {
    let answered = match request.kind.as_str() {
        AGENTS => agents(host, request),
        START => start(host, request),
        _ => end(host, request),
    };
    match answered {
        Ok(answer) => Response::success(request.id, answer),
        Err((code, message, fields)) => {
            Response::failure_with_fields(request.id, code, message, fields)
        }
    }
}

type Failure = (ErrorCode, String, Option<Value>);

fn agents(host: &dyn ReviewHost, request: &Request) -> Result<Value, Failure> {
    let ReviewAgentsFields { scope } =
        ReviewAgentsFields::read(&request.fields).map_err(invalid)?;
    let candidates = host
        .candidates(&scope)
        .map_err(failure_of)?
        .ok_or_else(|| failure_of(ReviewRefusal::Memory(MemoryApplicationError::NotFound)))?;
    let agents: Value = candidates
        .iter()
        .map(
            |agent| json!({"agent_id": agent.agent_id, "name": visible_text(&agent.name), "status": agent.status}),
        )
        .collect();
    Ok(json!({"agents": agents}))
}

fn start(host: &dyn ReviewHost, request: &Request) -> Result<Value, Failure> {
    let ReviewStartFields { scope, agent_id } =
        ReviewStartFields::read(&request.fields).map_err(invalid)?;
    let id = host.start(scope, &agent_id).map_err(failure_of)?;
    Ok(json!({"review_id": id.to_string()}))
}

/// An id that names no review is that of one that ended.
fn end(host: &dyn ReviewHost, request: &Request) -> Result<Value, Failure> {
    let ReviewEndFields { review_id } = ReviewEndFields::read(&request.fields).map_err(invalid)?;
    if let Some(id) = review_id {
        host.end(id);
    }
    Ok(json!({}))
}

fn invalid(message: String) -> Failure {
    (ErrorCode::Invalid, message, None)
}

fn failure_of(refusal: ReviewRefusal) -> Failure {
    use MemoryApplicationError as Error;
    match refusal {
        ReviewRefusal::AgentCannotReview => {
            let fields =
                json!([{"field": AGENT_FIELD, "rule": "cannot_review", "message": CANNOT_REVIEW}]);
            (ErrorCode::Invalid, CANNOT_REVIEW.to_owned(), Some(fields))
        }
        ReviewRefusal::Memory(error) => {
            let code = match error {
                Error::NotFound => ErrorCode::NotFound,
                Error::ReviewOpen | Error::ScopeClosed(_) => ErrorCode::Conflict,
                _ => ErrorCode::Internal,
            };
            (code, error.to_string(), None)
        }
        ReviewRefusal::NotQueued(reason) => (ErrorCode::Refused, reason, None),
        ReviewRefusal::Unreadable => (
            ErrorCode::Internal,
            "the office could not be read".to_owned(),
            None,
        ),
    }
}
