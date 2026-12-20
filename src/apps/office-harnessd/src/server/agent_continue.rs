// SPDX-License-Identifier: AGPL-3.0-or-later

//! The continue requests of a CEO or a team lead agent (0074/FR-009): it
//! continues the last session of a stopped descendant through the person's
//! resume path, and reads the earlier sessions of a descendant as times and
//! task names, never terminal text. Both run after the switch, the
//! actor-field rule, and the role rule of the structure route, and an office
//! hold or a hold on the caller refuses both.

use kernel::{Actor, AgentId, visible_text};
use serde_json::{Map, Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use hierarchy_domain::TreeRow;

use super::agent_board::{refuse, unreadable};
use super::agent_call::{MAX_REFUSAL_TEXT_CHARS, guard_office_request, truncated};
use super::agent_structure_changes::{Rejection, agent_field, in_subtree, rejected};
use super::server_state::ServerState;

const AGENT_RESUME: &str = "agent.resume";
const SESSION_LIST: &str = "session.list";

/// The requests of this file on the agent connection.
pub(super) const CONTINUE_REQUESTS: [&str; 2] = [AGENT_RESUME, SESSION_LIST];

/// Answers a continue request of `caller` for the agent that `agent_id` names.
pub(super) async fn answer_continue(
    state: &ServerState,
    caller: AgentId,
    request: Request,
    rows: Vec<TreeRow>,
) -> Response {
    let target = match checked_target(&request, caller, &rows) {
        Ok(target) => target,
        Err(rejection) => return rejected(state, caller, &request, rejection),
    };
    if request.kind == SESSION_LIST {
        // A read, so the office hold and a hold on the caller refuse it as
        // they refuse the board and schedule reads.
        if let Some(reason) = state.hold_service.read_refusal(caller, &rows) {
            return refuse(state, caller, &request, reason);
        }
        return answer_session_list(state, caller, &request, target).await;
    }
    if let Err(response) = guard_office_request(state, caller, &request, target, rows).await {
        return response;
    }
    match state.resume.resume_for(target, Actor::Agent(caller)).await {
        Ok(result) => Response::success(request.id, result),
        Err((ErrorCode::Refused, reason)) => refuse(state, caller, &request, reason),
        Err((code, message)) => {
            let message = truncated(&message, MAX_REFUSAL_TEXT_CHARS);
            Response::failure(request.id, code, message)
        }
    }
}

/// The one `agent_id` of the request, a descendant of the caller.
fn checked_target(
    request: &Request,
    caller: AgentId,
    rows: &[TreeRow],
) -> Result<AgentId, Rejection> {
    if let Some(key) = request.fields.keys().find(|key| *key != "agent_id") {
        return Err(Rejection::Invalid(format!(
            "{} does not take the field {:?}",
            request.kind,
            truncated(key, MAX_REFUSAL_TEXT_CHARS)
        )));
    }
    let target = agent_field(request, "agent_id")?;
    in_subtree(rows, caller, target)?;
    Ok(target)
}

/// `session.list` of the person, cut down to the fields of the contract.
async fn answer_session_list(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    target: AgentId,
) -> Response {
    let reader = state.clone();
    let fields = Map::from_iter([("agent_id".to_owned(), json!(target.to_string()))]);
    let asked = Request {
        id: request.id,
        kind: SESSION_LIST.to_owned(),
        fields,
    };
    let answered = spawn_blocking(move || reader.agents.run(&asked)).await;
    match answered {
        Ok(Response::Success { result, .. }) => {
            let sessions: Vec<Value> = result.as_array().map_or_else(Vec::new, |lines| {
                lines
                    .iter()
                    .map(|line| session_entry(state, line))
                    .collect()
            });
            Response::success(request.id, json!({ "sessions": sessions }))
        }
        Ok(Response::Failure { message, .. }) => unreadable(state, caller, request, &message),
        Err(error) => unreadable(state, caller, request, &error.to_string()),
    }
}

fn session_entry(state: &ServerState, line: &Value) -> Value {
    let mut entry = json!({
        "started_at": line["started_at"],
        "ended_at": line["ended_at"],
        "task_id": line["task_id"],
        "task_name": shown(state, &line["task_name"]),
        "can_continue": line["can_continue"],
        "can_reopen": line["can_reopen"].as_bool().unwrap_or(false),
    });
    if line["reason"].is_string() {
        entry["reason"] = shown(state, &line["reason"]);
    }
    entry
}

/// A text of a session with stored secret values replaced and the
/// visible-text filter applied, as the structure read shows its texts.
fn shown(state: &ServerState, text: &Value) -> Value {
    text.as_str().map_or(Value::Null, |text| {
        Value::String(visible_text(&state.redactor.redact_text(text)))
    })
}
