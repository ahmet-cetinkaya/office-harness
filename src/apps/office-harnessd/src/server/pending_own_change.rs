// SPDX-License-Identifier: AGPL-3.0-or-later

//! The own change of a CEO or a team lead agent after the person accepted it
//! (0074 FR-004, D8, D11). A stopped agent takes the accepted values at once.
//! A running agent keeps them as a pending change, and the server applies
//! them under the status order before the next start, so no session starts
//! with the old command or folder. Every check of the accept runs again at
//! the apply, because the office can change in between.

use std::path::PathBuf;
use std::sync::Arc;

use agent_domain::entities::DefinitionChange;
use agent_domain::value_objects::PendingValue;
use kernel::AgentId;
use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_definitions::SWITCH_OFF_REFUSAL as DEFINITIONS_SWITCH_OFF_REFUSAL;
use super::agent_requests::{WaitingChange, refusal_text};
use super::agent_structure::SWITCH_OFF_REFUSAL as STRUCTURE_SWITCH_OFF_REFUSAL;
use super::server_state::ServerState;

const SECRET_HOLDER_REFUSAL: &str =
    "an agent that holds a secret does not change its own command or folder";
const UNREADABLE_FALLBACK: &str = "the office could not be read";

/// The person's read of the own change that waits for an agent to stop. The
/// user connection routes it here, because the answer passes the redactor.
const PENDING_CHANGE_REQUEST: &str = "agent.pending_change";

/// Whether the user connection routes `kind` to [`answer_pending_change`].
pub(super) fn is_pending_change_request(kind: &str) -> bool {
    kind == PENDING_CHANGE_REQUEST
}

/// Answers `agent.pending_change {agent_id}` with `{pending_command,
/// pending_folder}`, each null when none waits. Each value passes the
/// redactor before it leaves (SC-009).
pub(super) async fn answer_pending_change(state: &ServerState, request: Request) -> Response {
    let Some(agent) = request
        .fields
        .get("agent_id")
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)
    else {
        return Response::failure(request.id, ErrorCode::Invalid, "agent_id is not valid");
    };
    let reader = state.clone();
    let read = spawn_blocking(move || reader.agents.approved_settings(agent))
        .await
        .unwrap_or_else(|error| Err(error.to_string()));
    match read {
        Ok(settings) => {
            let settings = settings.unwrap_or_default();
            let shown = |pending: Option<PendingValue>| {
                pending.map(|pending| state.redactor.redact_text(&pending.value))
            };
            Response::success(
                request.id,
                json!({
                    "pending_command": shown(settings.pending_command),
                    "pending_folder": shown(settings.pending_folder),
                }),
            )
        }
        Err(message) => Response::failure(request.id, ErrorCode::Internal, message),
    }
}

/// The reason an own change of `agent` may not go on now, or `None`: both
/// switches, and the rule that keeps a secret holder's command and folder
/// with the person (0037/FR-008).
///
/// # Errors
/// The text of a failed read.
pub(super) fn own_change_refusal(
    state: &ServerState,
    agent: AgentId,
) -> Result<Option<String>, String> {
    if !state.definition_agent_settings.agents_edit_definitions() {
        return Ok(Some(DEFINITIONS_SWITCH_OFF_REFUSAL.to_owned()));
    }
    if !state.structure_agent_settings.agents_change_structure() {
        return Ok(Some(STRUCTURE_SWITCH_OFF_REFUSAL.to_owned()));
    }
    let holds =
        state.secrets.holds_grant(agent)? || state.agents.has_environment_additions(agent)?;
    Ok(holds.then(|| SECRET_HOLDER_REFUSAL.to_owned()))
}

/// As [`own_change_refusal`], for the accept, which runs on the async side.
pub(super) async fn own_change_refusal_async(
    state: &ServerState,
    agent: AgentId,
) -> Result<Option<String>, String> {
    let reader = state.clone();
    spawn_blocking(move || own_change_refusal(&reader, agent))
        .await
        .unwrap_or_else(|error| Err(error.to_string()))
}

/// The change of an accepted item: only the fields it named.
pub(super) fn change_of(command: Option<&str>, folder: Option<&str>) -> DefinitionChange {
    DefinitionChange {
        command: command.map(str::to_owned),
        working_folder: folder.map(PathBuf::from),
        ..DefinitionChange::default()
    }
}

/// Applies the own change that waits for `agent`, if any, before a start
/// from a stopped status.
/// A change that no longer passes is dropped with its reason in the record,
/// and the asker hears that it was refused.
pub(super) fn apply_pending_own_change(state: &ServerState, agent: AgentId) {
    // A start of an agent whose status keeps its definition (a new task of a
    // running agent, a wake of an asleep one) cannot take the values; the
    // change waits for a start from a stopped status.
    match state.agents.locks_definition(agent) {
        Ok(false) => {}
        Ok(true) => return,
        Err(error) => {
            return state
                .log
                .refusal(&format!("a pending change was not read: {error}"));
        }
    }
    let waiting = match waiting_change(state, agent) {
        Ok(Some(waiting)) => waiting,
        Ok(None) => return,
        Err(error) => {
            return state
                .log
                .refusal(&format!("a pending change was not read: {error}"));
        }
    };
    let item_id = [&waiting.command, &waiting.folder]
        .into_iter()
        .flatten()
        .find_map(|pending| pending.item_id.clone())
        .unwrap_or_default();
    if let Err(reason) = applied(state, agent, &waiting) {
        state.agents.note_pending_dropped(agent, &reason);
        state
            .needs_you
            .tell_own_change_dropped(agent, &item_id, &reason);
    }
}

/// Takes the waiting values, so that a second start finds none.
fn waiting_change(state: &ServerState, agent: AgentId) -> Result<Option<WaitingChange>, String> {
    let settings = state.agents.approved_settings(agent)?.unwrap_or_default();
    if settings.pending_command.is_none() && settings.pending_folder.is_none() {
        return Ok(None);
    }
    state.agents.take_pending(agent).map(Some)
}

fn applied(state: &ServerState, agent: AgentId, waiting: &WaitingChange) -> Result<(), String> {
    if let Some(reason) = own_change_refusal(state, agent)? {
        return Err(reason);
    }
    let tree = Arc::clone(&state.hierarchy_tree);
    let rows = tree
        .store_snapshot()
        .map_err(|error| format!("{UNREADABLE_FALLBACK}: {error}"))?;
    if let Some(reason) = state.hold_service.refusal(agent, agent, &rows) {
        return Err(reason);
    }
    let change = change_of(
        value_of(waiting.command.as_ref()),
        value_of(waiting.folder.as_ref()),
    );
    state
        .agents
        .save_approved(agent, &change)
        .map(|_| ())
        .map_err(|error| refusal_text(&error))
}

fn value_of(pending: Option<&PendingValue>) -> Option<&str> {
    pending.map(|pending| pending.value.as_str())
}
