// SPDX-License-Identifier: AGPL-3.0-or-later

//! The sleep and wake requests of a CEO or a team lead agent (0088/FR-007 to
//! FR-009): it puts an idle descendant to sleep and wakes an asleep one under
//! the rules of its other lifecycle requests. The role, subtree, and hold
//! checks all run before any effect.

use std::sync::Arc;

use access_application::commands::authenticate_agent_call::AgentGrant;
use agent_application::common::actor_scope::ActorScope;
use hierarchy_domain::TreeRow;
use kernel::{Actor, AgentId};
use serde_json::{Map, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_board::{
    Caller, MAX_REFUSED_REASON_CHARS, caller_of, record_refused_change, refuse, role_refusal,
    unreadable,
};
use super::agent_call::{
    MAX_REFUSAL_TEXT_CHARS, guard_office_request, refuse_archived_target, smuggled_field,
    smuggled_reason, truncated,
};
use super::agent_structure_changes::{Rejection, agent_field, in_subtree, rejected};
use super::server_state::ServerState;

const AGENT_SLEEP: &str = "agent.sleep";
const AGENT_WAKE: &str = "agent.wake";
const AGENT_ID_FIELD: &str = "agent_id";
const ASKED_BY_FIELD: &str = "asked_by";
const ASLEEP_STATUS: &str = "asleep";
const MEMBER_REFUSAL: &str =
    "putting to sleep and waking are for CEO and team lead agents; this agent is a member";
const NO_ROLE_REFUSAL: &str =
    "putting to sleep and waking are for CEO and team lead agents; this agent has no role";
const BEING_WOKEN_REFUSAL: &str = "the agent is being woken";
const ON_ITSELF_REFUSAL: &str = "an agent does not act on itself";

/// Whether the agent connection routes `kind` to this file: exact types,
/// never a prefix.
pub(super) fn is_sleep_wake_request(kind: &str) -> bool {
    kind == AGENT_SLEEP || kind == AGENT_WAKE
}

/// Answers a sleep or a wake request of `grant`'s agent. Every check refuses
/// with a reason and a record entry before the use case runs.
pub(super) async fn answer_sleep_wake_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: Request,
) -> Response {
    let caller = grant.agent_id;
    if let Some(refusal) = refuse_fields(state, caller, &request) {
        return refusal;
    }
    let tree = Arc::clone(&state.hierarchy_tree);
    let rows = match spawn_blocking(move || tree.store_snapshot()).await {
        Ok(Ok(rows)) => rows,
        Ok(Err(error)) => return unreadable(state, caller, &request, &error.to_string()),
        Err(error) => return unreadable(state, caller, &request, &error.to_string()),
    };
    let asker = caller_of(&rows, caller);
    if let Some(reason) = role_refusal(asker.as_ref(), MEMBER_REFUSAL, NO_ROLE_REFUSAL) {
        return refuse(state, caller, &request, reason.to_owned());
    }
    let target = match checked_target(state, caller, &request, &rows).await {
        Ok(target) => target,
        Err(response) => return response,
    };
    if let Err(response) = guard_office_request(state, caller, &request, target, rows).await {
        return response;
    }
    if request.kind == AGENT_SLEEP {
        if state.resume.is_being_woken(target) {
            return refuse(state, caller, &request, BEING_WOKEN_REFUSAL.to_owned());
        }
        let asker_name = asker.map_or_default(|asker: Caller| asker.name);
        return put_to_sleep(state, caller, &asker_name, &request, target).await;
    }
    wake(state, caller, &request, target).await
}

/// The smuggled field and any field but `agent_id` refuse the request first.
fn refuse_fields(state: &ServerState, caller: AgentId, request: &Request) -> Option<Response> {
    if let Some(field) = smuggled_field(&request.fields) {
        return Some(refuse(state, caller, request, smuggled_reason(&field)));
    }
    let other = request.fields.keys().find(|key| *key != AGENT_ID_FIELD)?;
    let rejection = Rejection::Invalid(format!(
        "{} does not take the field {:?}",
        request.kind,
        truncated(other, MAX_REFUSAL_TEXT_CHARS)
    ));
    Some(rejected(state, caller, request, rejection))
}

/// The one `agent_id` of the request: not the caller, not archived, and in the
/// caller's subtree.
async fn checked_target(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rows: &[TreeRow],
) -> Result<AgentId, Response> {
    let target = agent_field(request, AGENT_ID_FIELD)
        .map_err(|rejection| rejected(state, caller, request, rejection))?;
    if target == caller {
        return Err(refuse(state, caller, request, ON_ITSELF_REFUSAL.to_owned()));
    }
    if let Some(response) = refuse_archived_target(state, caller, request, target).await {
        return Err(response);
    }
    in_subtree(rows, caller, target)
        .map_err(|rejection| rejected(state, caller, request, rejection))?;
    Ok(target)
}

/// Runs `agent.sleep` through the agent gateway under the asking agent as
/// actor. A kept-awake CEO is never in the subtree of an agent, and the gate
/// of the use case refuses it by its condition all the same.
async fn put_to_sleep(
    state: &ServerState,
    caller: AgentId,
    asker_name: &str,
    request: &Request,
    target: AgentId,
) -> Response {
    let fields = Map::from_iter([
        (AGENT_ID_FIELD.to_owned(), json!(target.to_string())),
        (ASKED_BY_FIELD.to_owned(), json!(asker_name)),
    ]);
    let forwarded = Request {
        id: request.id,
        kind: AGENT_SLEEP.to_owned(),
        fields,
    };
    let gateway = state.agents.clone();
    let answered = spawn_blocking(move || {
        let _scope = ActorScope::enter(Actor::Agent(caller));
        gateway.run(&forwarded)
    })
    .await;
    match answered {
        Ok(Response::Success { .. }) => Response::success(
            request.id,
            json!({ AGENT_ID_FIELD: target.to_string(), "status": ASLEEP_STATUS }),
        ),
        Ok(Response::Failure { code, message, .. }) => {
            let message = truncated(&message, MAX_REFUSED_REASON_CHARS);
            record_refused_change(state, caller, &request.kind, &message);
            Response::failure(request.id, code, message)
        }
        Err(error) => unreadable(state, caller, request, &error.to_string()),
    }
}

/// Wakes the target as the person's wake does and answers once the wake ended.
async fn wake(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    target: AgentId,
) -> Response {
    match state.resume.wake_for(target, caller).await {
        Ok(result) => Response::success(
            request.id,
            json!({
                AGENT_ID_FIELD: target.to_string(),
                "result": result.name(),
                "text": result.text(),
            }),
        ),
        Err((ErrorCode::Refused, reason)) => refuse(state, caller, request, reason),
        Err((code, message)) => {
            let message = truncated(&message, MAX_REFUSED_REASON_CHARS);
            record_refused_change(state, caller, &request.kind, &message);
            Response::failure(request.id, code, message)
        }
    }
}
