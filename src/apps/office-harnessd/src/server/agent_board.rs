// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use access_application::commands::authenticate_agent_call::AgentGrant;
use board_presentation::Requester;
use hierarchy_domain::{Role, TreeRow};
use kernel::AgentId;
use serde_json::Value;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_call::{
    MAX_REFUSAL_TEXT_CHARS, NOT_ALLOWED, journal_refusal, smuggled_field, truncated,
};
use super::archive_guard::archived_reason;
use super::board_requests::AfterDelete;
use super::server_state::ServerState;

/// The requests of the board that a CEO or a team lead agent may send (0030).
/// `board.list` and `board.get` read; the rest change the board.
const READS: [&str; 2] = ["board.list", "board.get"];
const CHANGES: [&str; 4] = ["board.create", "board.update", "board.move", "board.delete"];

const MEMBER_REFUSAL: &str = "the board is for CEO and team lead agents; this agent is a member";
const NO_ROLE_REFUSAL: &str = "the board is for CEO and team lead agents; this agent has no role";

/// Who an agent is at one board request, read from the tree at that request:
/// the role decides the access, and the name goes onto the card as its changer.
pub(super) struct Caller {
    pub(super) name: String,
    pub(super) role: Option<Role>,
}

pub(super) fn caller_of(rows: &[TreeRow], agent: AgentId) -> Option<Caller> {
    rows.iter()
        .find(|row| row.agent_id == agent)
        .map(|row| Caller {
            name: row.name.clone(),
            role: row.role,
        })
}

/// The reason a caller may not use an agent path, or `None` for a CEO or a
/// team lead: `member_refusal` for a member, `no_role_refusal` for an agent
/// that is not in the tree.
pub(super) fn role_refusal<'text>(
    caller: Option<&Caller>,
    member_refusal: &'text str,
    no_role_refusal: &'text str,
) -> Option<&'text str> {
    match caller.and_then(|caller| caller.role) {
        Some(Role::Ceo | Role::Lead) => None,
        Some(Role::Member) => Some(member_refusal),
        None => Some(no_role_refusal),
    }
}

/// Answers a `board.*` request of an agent connection (0030): a CEO or a team
/// lead reads and changes the board under the rules of the person; a member,
/// an agent with no role, a hold, and the limit of board changes refuse the
/// request with the reason, and every refusal is recorded. A change takes a
/// rate slot before it runs and gives the slot back when it kept nothing, so
/// the limit counts kept changes only (0007/FR-007). A kept delete is also
/// recorded with the card's title.
pub(super) async fn answer_board_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: Request,
) -> Response {
    let caller_id = grant.agent_id;
    let is_read = READS.contains(&request.kind.as_str());
    if !is_read && !CHANGES.contains(&request.kind.as_str()) {
        state.log.refusal(&format!(
            "agent {caller_id} asked for {:?}, which an agent may not",
            truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS)
        ));
        return refuse(state, caller_id, &request, NOT_ALLOWED.to_owned());
    }
    if let Some(field) = smuggled_field(&request.fields) {
        let reason = format!(
            "the request carries the field {:?}, which the server does not take",
            truncated(&field, MAX_REFUSAL_TEXT_CHARS)
        );
        return refuse(state, caller_id, &request, reason);
    }
    let tree = Arc::clone(&state.hierarchy_tree);
    let rows = match spawn_blocking(move || tree.store_snapshot()).await {
        Ok(Ok(rows)) => rows,
        Ok(Err(error)) => return unreadable(state, caller_id, &request, &error.to_string()),
        Err(error) => return unreadable(state, caller_id, &request, &error.to_string()),
    };
    let caller = caller_of(&rows, caller_id);
    if let Some(reason) = role_refusal(caller.as_ref(), MEMBER_REFUSAL, NO_ROLE_REFUSAL) {
        return refuse(state, caller_id, &request, reason.to_owned());
    }
    let requester = Requester::Agent {
        name: caller.map_or_default(|caller| caller.name),
    };
    if let Some(refusal) = archived_assignee_refusal(state, caller_id, &request).await {
        return refusal;
    }
    if is_read {
        run_read(state, caller_id, request, requester, &rows).await
    } else {
        run_change(state, caller_id, request, requester, &rows).await
    }
}

/// The refusal of a card that an agent assigns to an archived agent
/// (0044/FR-004). The card keeps a link that the person or an archive left,
/// so only a request that sets the assignee is checked. A read that fails
/// refuses the request: an archived agent must not take a card on a guess.
async fn archived_assignee_refusal(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Option<Response> {
    let assignee = request
        .fields
        .get("assignee_id")
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)?;
    let guard = state.archive_guard.clone();
    match spawn_blocking(move || guard.is_archived(assignee)).await {
        Ok(Ok(false)) => None,
        Ok(Ok(true)) => Some(refuse(state, caller, request, archived_reason(assignee))),
        Ok(Err(error)) => Some(unreadable(state, caller, request, &error)),
        Err(error) => Some(unreadable(state, caller, request, &error.to_string())),
    }
}

async fn run_read(
    state: &ServerState,
    caller: AgentId,
    request: Request,
    requester: Requester,
    rows: &[TreeRow],
) -> Response {
    if let Some(reason) = state.hold_service.read_refusal(caller, rows) {
        return refuse(state, caller, &request, reason);
    }
    state.board.handle_as(request, requester).await
}

async fn run_change(
    state: &ServerState,
    caller: AgentId,
    request: Request,
    requester: Requester,
    rows: &[TreeRow],
) -> Response {
    let holds = Arc::clone(&state.hold_service);
    let rows_owned = rows.to_vec();
    let reserved = spawn_blocking(move || holds.reserve_board_change(caller, &rows_owned)).await;
    let slot = match reserved {
        Ok(Ok(slot)) => slot,
        Ok(Err(refusal)) => return refuse(state, caller, &request, refusal.reason),
        Err(error) => return unreadable(state, caller, &request, &error.to_string()),
    };
    // The record of a delete is written on the thread that deletes, so a
    // dropped connection cannot separate the two.
    let journal = Arc::clone(&state.board_journal);
    let record: AfterDelete = Box::new(move |title| journal.card_deleted(caller, title));
    let answered = state
        .board
        .handle_reporting(request, requester, Some(record))
        .await;
    if !answered.kept {
        state.hold_service.release_board_change(slot);
    }
    answered.response
}

/// Records the refusal with the caller as actor and answers `refused` with
/// the reason, in the words of every other agent refusal.
pub(super) fn refuse(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    reason: String,
) -> Response {
    let recorded = format!(
        "{}: {reason}",
        truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS)
    );
    journal_refusal(state, caller, &recorded);
    Response::failure(request.id, ErrorCode::Refused, reason)
}

/// The rules name their reasons in a sentence, so the record keeps more of
/// them than of a client's text.
pub(super) const MAX_REFUSED_REASON_CHARS: usize = 200;

/// Records a change that the service behind a path refused, in the words of
/// every other refusal of an agent.
pub(super) fn record_refused_change(
    state: &ServerState,
    caller: AgentId,
    kind: &str,
    reason: &str,
) {
    let recorded = format!(
        "{}: {}",
        truncated(kind, MAX_REFUSAL_TEXT_CHARS),
        truncated(reason, MAX_REFUSED_REASON_CHARS)
    );
    journal_refusal(state, caller, &recorded);
}

pub(super) fn unreadable(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    error: &str,
) -> Response {
    let message = format!("the request could not be checked: {error}");
    journal_refusal(state, caller, &truncated(&message, MAX_REFUSAL_TEXT_CHARS));
    Response::failure(request.id, ErrorCode::Internal, message)
}
