// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use access_application::commands::authenticate_agent_call::AgentGrant;
use hierarchy_domain::TreeRow;
use kernel::AgentId;
use schedule_application::common::models::Requester;
use serde_json::Value;
use tokio::task::spawn_blocking;
use wire::{Request, Response};

use super::agent_board::{caller_of, record_refused_change, refuse, role_refusal, unreadable};
use super::agent_call::{
    MAX_REFUSAL_TEXT_CHARS, refuse_archived_target, smuggled_field, truncated,
};
use super::schedule_requests::Admission;
use super::server_state::ServerState;

/// The requests of the schedules that a CEO or a team lead agent may send
/// (0035). `schedule.list` reads; the rest change a schedule. Run now and
/// every other request stay the person's.
const READ: &str = "schedule.list";
const SAVE: &str = "schedule.save";
const NEW_TEMP_TARGET: &str = "new_temp";
const CHANGES: [&str; 3] = [SAVE, "schedule.switch", "schedule.delete"];

const MEMBER_REFUSAL: &str = "schedules are for CEO and team lead agents; this agent is a member";
const NO_ROLE_REFUSAL: &str = "schedules are for CEO and team lead agents; this agent has no role";
const SWITCH_OFF_REFUSAL: &str =
    "agents may not manage schedules; the person switched this off in the office settings";

/// True for the `schedule.*` requests that an agent connection may send.
pub(super) fn is_agent_schedule_request(kind: &str) -> bool {
    kind == READ || CHANGES.contains(&kind)
}

/// Answers a `schedule.*` request of an agent connection (0035): a CEO or a
/// team lead reads and changes the schedules in its subtree under the rules of
/// the person; a member, an agent with no role, the agent switch, a hold, and
/// the limit of schedule changes refuse the request with the reason, and every
/// refusal is recorded. The agent switch is read inside the schedule lock,
/// with the change. A change takes a rate slot before it runs and gives the
/// slot back when it kept nothing, so the limit counts kept changes only
/// (0007/FR-007). The subtree, the version, and the caps are checked by the
/// schedule service on one read of the tree.
pub(super) async fn answer_schedule_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: Request,
) -> Response {
    let caller_id = grant.agent_id;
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
    if let Some(followed) = followed_agent(&request)
        && let Some(response) = refuse_archived_target(state, caller_id, &request, followed).await
    {
        return response;
    }
    let requester = Requester::Agent {
        id: caller_id,
        name: caller.map_or_default(|caller| caller.name),
    };
    if request.kind == READ {
        run_read(state, caller_id, request, requester, &rows).await
    } else {
        run_change(state, caller_id, request, requester, &rows).await
    }
}

/// The agent that a save follows: the target, or the parent of a new temp. An
/// archived one answers with the archive, where the reach rule that follows
/// would only say that it is out of reach (0044/FR-004).
fn followed_agent(request: &Request) -> Option<AgentId> {
    if request.kind != SAVE {
        return None;
    }
    let field = match request.fields.get("target_kind").and_then(Value::as_str) {
        Some(NEW_TEMP_TARGET) => "parent_agent_id",
        _ => "target_agent_id",
    };
    request
        .fields
        .get(field)
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)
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
    let kind = request.kind.clone();
    let answered = state
        .schedules
        .handle_as(request, requester, Some(switch_check(state)))
        .await;
    if let Response::Failure { message, .. } = &answered.response {
        record_refused_change(state, caller, &kind, message);
    }
    answered.response
}

/// The check of the agent switch, for the gateway to run once it holds the
/// schedule lock, so a sweep that switches schedules off on the same lock
/// cannot run between the check and the change.
fn switch_check(state: &ServerState) -> Admission {
    let settings = Arc::clone(&state.schedule_agent_settings);
    Box::new(move || (!settings.agents_manage_schedules()).then(|| SWITCH_OFF_REFUSAL.to_owned()))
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
    let reserved = spawn_blocking(move || holds.reserve_schedule_change(caller, &rows_owned)).await;
    let slot = match reserved {
        Ok(Ok(slot)) => slot,
        Ok(Err(refusal)) => return refuse(state, caller, &request, refusal.reason),
        Err(error) => return unreadable(state, caller, &request, &error.to_string()),
    };
    let kind = request.kind.clone();
    let answered = state
        .schedules
        .handle_as(request, requester, Some(switch_check(state)))
        .await;
    if !answered.kept {
        state.hold_service.release_schedule_change(slot);
    }
    if let Response::Failure { message, .. } = &answered.response {
        record_refused_change(state, caller, &kind, message);
    }
    answered.response
}
