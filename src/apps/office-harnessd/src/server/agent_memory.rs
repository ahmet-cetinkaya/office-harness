// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Instant;

use access_application::commands::authenticate_agent_call::AgentGrant;
use agent_application::common::interfaces::Clock;
use kernel::AgentId;
use memory_domain::Scope;
use memory_presentation::{AgentCaller, Handled, KeptWrite, is_read, is_write};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_board::MAX_REFUSED_REASON_CHARS;
use super::agent_call::{MAX_REFUSAL_TEXT_CHARS, PERSON_ONLY, journal_refusal, truncated};
use super::server_state::ServerState;
use crate::bridges::{RefusalRecord, SystemClock};

/// The requests of the memory go to this path: the place of the agent, the
/// hold, and the limit of memory writes decide here (0100).
pub(super) const MEMORY_PREFIX: &str = "memory.";

const MORE_FOLLOW: &str = "; more refused memory requests follow and are not recorded";
const UNREADABLE: &str = "the memory cannot be read or written now";

/// Answers a `memory.*` request of an agent connection. Every refusal is
/// recorded, within the cap of 0100/FR-002. A write takes a rate slot before
/// it runs and gives it back when it kept nothing.
pub(super) async fn answer_memory_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: Request,
) -> Response {
    let (caller, id) = (grant.agent_id, request.id);
    let running = state.clone();
    spawn_blocking(move || answer(&running, caller, &request))
        .await
        .unwrap_or_else(|error| {
            state
                .log
                .error(&format!("a memory request failed: {error}"));
            Response::failure(id, ErrorCode::Internal, UNREADABLE)
        })
}

fn answer(state: &ServerState, caller: AgentId, request: &Request) -> Response {
    let kind = request.kind.as_str();
    if !is_read(kind) && !is_write(kind) {
        return refuse(state, caller, request, PERSON_ONLY.to_owned());
    }
    let standing = state
        .memory
        .reach
        .tree_now()
        .and_then(|tree| Ok((state.memory.reach.caller(caller, &tree)?, tree)));
    let (agent, tree) = match standing {
        Ok(standing) => standing,
        Err(error) => return unreadable(state, request, &error),
    };
    if is_read(kind) {
        if let Some(reason) = state.hold_service.read_refusal(caller, &tree.rows) {
            return refuse(state, caller, request, reason);
        }
        let handled = run(state, caller, request, &agent);
        if let Some(scope) = &handled.unflagged {
            state.memory.news.changed(scope);
        }
        return handled.response;
    }
    let slot = match state.hold_service.reserve_memory_write(caller, &tree.rows) {
        Ok(slot) => slot,
        Err(refusal) => return refuse(state, caller, request, refusal.reason),
    };
    let handled = run(state, caller, request, &agent);
    match &handled.kept {
        Some(kept) => state.memory.news.changed(&kept.scope),
        None => state.hold_service.release_memory_write(slot),
    }
    handled.response
}

/// Runs the request and records what it did, or why it did not. A write holds
/// the gate of the secrets to the end of its record, so that no secret is
/// saved between the replacement of the values and the write (0100/D4).
fn run(state: &ServerState, caller: AgentId, request: &Request, agent: &AgentCaller) -> Handled {
    let memory = &state.memory;
    let _held = is_write(&request.kind).then(|| memory.texts.hold());
    let mut handled = memory.handlers.handle(
        request,
        agent,
        &**memory.texts.redactor(),
        Clock::now(&SystemClock),
    );
    if let Some(kept) = &handled.kept {
        state
            .board_journal
            .memory_written(caller, kept.action, &detail_of(kept, agent));
    }
    if let Some(failure) = &handled.storage_failure {
        if failure.is_disk_failure {
            memory.alerts.report_disk_failure(&failure.message);
        }
        handled.response = unreadable(state, request, &failure.message);
    } else if let Response::Failure { message, .. } = &handled.response {
        record_refusal(state, caller, request, message);
    }
    handled
}

fn detail_of(kept: &KeptWrite, agent: &AgentCaller) -> String {
    let name = agent.scope_names.get(&kept.scope);
    record_detail(&kept.scope, name.map_or("", String::as_str), &kept.title)
}

/// "team Web: Port", as the action record shows a change of a memory.
pub(super) fn record_detail(scope: &Scope, scope_name: &str, title: &str) -> String {
    format!("{} {scope_name}: {title}", scope.kind.as_str())
}

fn refuse(state: &ServerState, caller: AgentId, request: &Request, reason: String) -> Response {
    record_refusal(state, caller, request, &reason);
    Response::failure(request.id, ErrorCode::Refused, reason)
}

fn record_refusal(state: &ServerState, caller: AgentId, request: &Request, reason: &str) {
    let recorded = format!(
        "{}: {}",
        truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS),
        truncated(reason, MAX_REFUSED_REASON_CHARS)
    );
    match state.memory.refusals.count(caller, Instant::now()) {
        RefusalRecord::Whole => journal_refusal(state, caller, &recorded),
        RefusalRecord::Last => {
            journal_refusal(state, caller, &format!("{recorded}{MORE_FOLLOW}"));
        }
        RefusalRecord::Left => {}
    }
}

/// The agent learns that it did not work; the cause goes into the log.
fn unreadable(state: &ServerState, request: &Request, error: &str) -> Response {
    state
        .log
        .error(&format!("a memory request failed: {error}"));
    Response::failure(request.id, ErrorCode::Internal, UNREADABLE)
}
