// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use access_application::commands::authenticate_agent_call::AgentGrant;
use agent_domain::entities::{DefinitionChange, DefinitionField};
use agent_presentation::contracts::DefinitionRequest;
use hierarchy_application::commands::hold::DefinitionSlot;
use hierarchy_domain::{TreeRow, check_descendant};
use kernel::{Actor, AgentId};
use serde_json::{Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_board::{caller_of, record_refused_change, refuse, role_refusal, unreadable};
use super::agent_call::{CHOICES_FIELD, DOCUMENT_FIELD};
use super::agent_call::{
    DEFINITION_UPDATE, KEEP_AWAKE_FIELD, KEEP_AWAKE_PERSON_ONLY, MAX_REFUSAL_TEXT_CHARS,
    journal_refusal, refuse_archived_target, refuse_outside_subtree, smuggled_field, target_of,
    truncated,
};
use super::agent_confirmations::{own_change_named, request_own_change};
use super::agent_requests::DefinitionAnswered;
use super::server_state::ServerState;

/// The fields that an agent may not change of an agent that holds secrets:
/// the next start would run another program, in another folder, with the
/// grants and the environment of that agent (0037/FR-008, plan OD-5).
const SECRET_HOLDER_FIELDS: [DefinitionField; 3] = [
    DefinitionField::Command,
    DefinitionField::WorkingFolder,
    DefinitionField::Project,
];

/// The wire name of the rule. The reason names neither a grant nor an
/// environment variable, so the asker learns nothing about which one it is.
const SECRET_HOLDER_RULE: &str = "secret_holder";
const SECRET_HOLDER_REASON: &str = "only the person changes this field of this agent";

/// What the notification and the answer of a kept persona change call the
/// field: the persona is not a `DefinitionField` (0068 D6).
const PERSONA_LABEL: &str = "persona";

const FIELD_SEPARATOR: &str = ", ";
/// Joins the per-field reasons into the top-level message of an answer.
const REASON_SEPARATOR: &str = "; ";

const MEMBER_REFUSAL: &str =
    "agent definitions are for CEO and team lead agents; this agent is a member";
const NO_ROLE_REFUSAL: &str =
    "agent definitions are for CEO and team lead agents; this agent has no role";
/// Why an open grant item for the target went stale (0074 B1).
const GRANT_VALUES_CHANGED: &str = "an agent changed the command, the folder, or the project";
pub(super) const SWITCH_OFF_REFUSAL: &str =
    "agents may not edit agent definitions; the person switched this off in the office settings";

/// Answers an `agent.update` of an agent connection (0037/FR-008): a CEO or a
/// team lead changes the definition of an agent of its own subtree under the
/// rules of the person, while the switch is on. The switch, an actor field,
/// the role, the subtree, the secret-holder rule, the holds, and the limit of
/// creates refuse the request with the reason, and every refusal is
/// recorded. A change takes a create slot before it runs and gives the slot
/// back when it kept nothing, so the limit counts kept changes only
/// (0007/FR-007). The secret values in the name and the command are already
/// replaced when the request arrives here (0026/FR-012).
pub(super) async fn answer_definition_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: Request,
) -> Response {
    let caller_id = grant.agent_id;
    let checked = match check_caller(state, caller_id, &request).await {
        Ok(checked) => checked,
        Err(response) => return response,
    };
    run_change(
        state,
        caller_id,
        &checked.asker_name,
        request,
        checked.target,
        &checked.rows,
    )
    .await
}

/// Answers an `agent.persona.set` of an agent connection (0068/FR-007): the
/// same gate as a definition change (the switch, the role, the own subtree,
/// the hold, the limit of creates), recorded with the agent as actor, and one
/// notification for the person that names no persona text. The secret
/// values in the persona are already replaced when the request arrives here
/// (0026/FR-012). No secret-holder rule applies: a persona is not read by a
/// start (0068 D6).
pub(super) async fn answer_persona_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: Request,
) -> Response {
    let caller_id = grant.agent_id;
    let checked = match check_caller(state, caller_id, &request).await {
        Ok(checked) => checked,
        Err(response) => return response,
    };
    run_persona_change(state, caller_id, &checked, request).await
}

/// What the common checks of an agent's definition or persona request found.
struct Checked {
    target: AgentId,
    rows: Vec<TreeRow>,
    asker_name: String,
}

/// The checks that both requests share, in the order of 0037: the switch,
/// the fields, the caller's role, the target, an archived target, and the
/// own subtree. `Err` holds the answer of the refusal, already recorded.
async fn check_caller(
    state: &ServerState,
    caller_id: AgentId,
    request: &Request,
) -> Result<Checked, Response> {
    // Before the switch of the definitions and before any field is read: the
    // keep-awake switch is the person's whatever else the agent may change.
    if request.fields.contains_key(KEEP_AWAKE_FIELD) {
        return Err(refuse(
            state,
            caller_id,
            request,
            KEEP_AWAKE_PERSON_ONLY.to_owned(),
        ));
    }
    if !state.definition_agent_settings.agents_edit_definitions() {
        return Err(refuse(
            state,
            caller_id,
            request,
            SWITCH_OFF_REFUSAL.to_owned(),
        ));
    }
    if let Some(field) = smuggled_field(&request.fields) {
        let reason = format!(
            "the request carries the field {:?}, which the server does not take",
            truncated(&field, MAX_REFUSAL_TEXT_CHARS)
        );
        return Err(refuse(state, caller_id, request, reason));
    }
    let tree = Arc::clone(&state.hierarchy_tree);
    let rows = match spawn_blocking(move || tree.store_snapshot()).await {
        Ok(Ok(rows)) => rows,
        Ok(Err(error)) => return Err(unreadable(state, caller_id, request, &error.to_string())),
        Err(error) => return Err(unreadable(state, caller_id, request, &error.to_string())),
    };
    let caller = caller_of(&rows, caller_id);
    if let Some(reason) = role_refusal(caller.as_ref(), MEMBER_REFUSAL, NO_ROLE_REFUSAL) {
        return Err(refuse(state, caller_id, request, reason.to_owned()));
    }
    let target = match target_of(request, caller_id) {
        Ok(target) => target,
        Err(message) => return Err(invalid(state, caller_id, request, &message)),
    };
    // An archived agent is outside the active tree, so the subtree rule
    // below would name the wrong reason for it.
    if let Some(response) = refuse_archived_target(state, caller_id, request, target).await {
        return Err(response);
    }
    // An own command or folder is the one change of the agent itself that
    // the person may accept; a persona has no such change.
    if target == caller_id && request.kind == DEFINITION_UPDATE {
        let plain = without_attachments(request);
        if let Some(change) = own_change_named(&plain) {
            if let Some(refusal) = secret_holder_refusal(state, caller_id, &plain, target).await {
                return Err(refusal);
            }
            return Err(request_own_change(state, caller_id, request, &change, &rows).await);
        }
    }
    // The agent itself is no descendant of itself, so its own definition is
    // refused here too.
    if check_descendant(&rows, caller_id, target).is_err() {
        return Err(refuse_outside_subtree(state, caller_id, request));
    }
    Ok(Checked {
        target,
        rows,
        asker_name: caller.map_or_default(|caller| caller.name),
    })
}

/// The request without the fields of a confirmation item (0107), which the
/// definition rules do not take.
fn without_attachments(request: &Request) -> Request {
    let mut plain = request.clone();
    plain.fields.remove(DOCUMENT_FIELD);
    plain.fields.remove(CHOICES_FIELD);
    plain
}

/// The refusal of an `agent.create` that holds a persona while the switch is
/// off, recorded with the reason of the definition path (0068/FR-007), or
/// `None` for any other request and for a create with no persona.
pub(super) fn refuse_persona_while_switch_off(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Option<Response> {
    let holds_persona = request
        .fields
        .get("persona")
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty());
    if request.kind != "agent.create"
        || !holds_persona
        || state.definition_agent_settings.agents_edit_definitions()
    {
        return None;
    }
    Some(refuse(
        state,
        caller,
        request,
        SWITCH_OFF_REFUSAL.to_owned(),
    ))
}

async fn run_change(
    state: &ServerState,
    caller: AgentId,
    asker_name: &str,
    request: Request,
    target: AgentId,
    rows: &[TreeRow],
) -> Response {
    let slot = match reserve_slot(state, caller, &request, target, rows).await {
        Ok(slot) => slot,
        Err(response) => return response,
    };
    let kind = request.kind.clone();
    let _definitions = state.definition_turn.lock().await;
    // The accept of a grant takes the same turn, so no grant can land
    // between this check and the change.
    if let Some(refusal) = secret_holder_refusal(state, caller, &request, target).await {
        state.hold_service.release_definition_change(slot);
        return refusal;
    }
    let DefinitionAnswered {
        response, changed, ..
    } = state.agents.handle_as(request, Actor::Agent(caller)).await;
    if changed.is_empty() {
        state.hold_service.release_definition_change(slot);
    }
    match response {
        Response::Success { id, result } => {
            let name = result
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !changed.is_empty() {
                notify(state, asker_name, target, name, &changed);
            }
            if changed.iter().any(|field| *field != DefinitionField::Name) {
                state
                    .needs_you
                    .stale_grant_confirmations(target, GRANT_VALUES_CHANGED);
            }
            Response::success(id, change_answer(target, name, &labels(&changed)))
        }
        Response::Failure { ref message, .. } => {
            record_refused_change(state, caller, &kind, message);
            response
        }
    }
}

/// Takes the create slot of a change, or the answer of the hold or the limit
/// that refused it.
async fn reserve_slot(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    target: AgentId,
    rows: &[TreeRow],
) -> Result<DefinitionSlot, Response> {
    let holds = Arc::clone(&state.hold_service);
    let rows_owned = rows.to_vec();
    let reserved =
        spawn_blocking(move || holds.reserve_definition_change(caller, target, &rows_owned)).await;
    match reserved {
        Ok(Ok(slot)) => Ok(slot),
        Ok(Err(refusal)) => Err(refuse(state, caller, request, refusal.reason)),
        Err(error) => Err(unreadable(state, caller, request, &error.to_string())),
    }
}

/// Runs a persona change as the caller. The use case says whether it changed
/// the persona; only then does the change keep its create slot and tell the
/// person, and it records the change with the caller as actor (0068 D13).
async fn run_persona_change(
    state: &ServerState,
    caller: AgentId,
    checked: &Checked,
    request: Request,
) -> Response {
    let target = checked.target;
    let slot = match reserve_slot(state, caller, &request, target, &checked.rows).await {
        Ok(slot) => slot,
        Err(response) => return response,
    };
    let kind = request.kind.clone();
    let DefinitionAnswered {
        response,
        is_persona_changed,
        ..
    } = state.agents.handle_as(request, Actor::Agent(caller)).await;
    let Response::Success { id, result } = response else {
        state.hold_service.release_definition_change(slot);
        if let Response::Failure { ref message, .. } = response {
            record_refused_change(state, caller, &kind, message);
        }
        return response;
    };
    let name = result
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if is_persona_changed {
        notify_fields(state, &checked.asker_name, target, name, PERSONA_LABEL);
    } else {
        state.hold_service.release_definition_change(slot);
    }
    let changed: &[&str] = if is_persona_changed {
        &[PERSONA_LABEL]
    } else {
        &[]
    };
    Response::success(id, change_answer(target, name, changed))
}

/// What an agent learns of a kept change: the target, its name, and the
/// fields that changed, and nothing else of the target. The full record has
/// the command, the folder, and the task, which a lead may not read from an
/// agent that holds secrets.
fn change_answer(target: AgentId, name: &str, changed: &[&str]) -> Value {
    json!({
        "agent_id": target.to_string(),
        "name": name,
        "changed": changed,
    })
}

fn labels(fields: &[DefinitionField]) -> Vec<&'static str> {
    fields.iter().map(|field| field.label()).collect()
}

/// Tells the person, once for this change. It names the asker, the target,
/// and the fields, never a value.
fn notify(
    state: &ServerState,
    asker_name: &str,
    target: AgentId,
    target_name: &str,
    changed: &[DefinitionField],
) {
    notify_fields(
        state,
        asker_name,
        target,
        target_name,
        &labels(changed).join(FIELD_SEPARATOR),
    );
}

fn notify_fields(
    state: &ServerState,
    asker_name: &str,
    target: AgentId,
    target_name: &str,
    fields: &str,
) {
    state.notifications.record_definition_changed(
        target,
        target_name,
        format!("{asker_name} changed {fields}"),
    );
}

/// The refusal of a request that names the command, the folder, or the
/// project of a target that holds a secret grant or an additions environment
/// variable, or `None` when it passes. The host decides, once per request,
/// because the agent module cannot see grants. A name alone passes.
async fn secret_holder_refusal(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    target: AgentId,
) -> Option<Response> {
    let named = protected_fields_named(request);
    if named.is_empty() {
        return None;
    }
    let secrets = state.secrets.clone();
    let agents = state.agents.clone();
    let holds = spawn_blocking(move || {
        Ok::<bool, String>(
            secrets.holds_grant(target)? || agents.has_environment_additions(target)?,
        )
    })
    .await;
    match holds {
        Ok(Ok(false)) => None,
        Ok(Ok(true)) => Some(secret_holder_answer(state, caller, request, &named)),
        Ok(Err(error)) => Some(unreadable(state, caller, request, &error)),
        Err(error) => Some(unreadable(state, caller, request, &error.to_string())),
    }
}

/// The protected fields that the parsed request asks to change. A request
/// that does not parse names none here: the handler refuses it later, and
/// nothing is changed.
fn protected_fields_named(request: &Request) -> Vec<DefinitionField> {
    let Ok(change) = DefinitionRequest::read(&request.fields).and_then(|body| body.change()) else {
        return Vec::new();
    };
    SECRET_HOLDER_FIELDS
        .into_iter()
        .filter(|field| is_named(&change, *field))
        .collect()
}

fn is_named(change: &DefinitionChange, field: DefinitionField) -> bool {
    match field {
        DefinitionField::Name => change.name.is_some(),
        DefinitionField::Command => change.command.is_some(),
        DefinitionField::WorkingFolder => change.working_folder.is_some(),
        DefinitionField::Project => change.project_id.is_some(),
    }
}

/// One failing field per named field, all with the same rule and reason, and
/// the refusal in the record of the caller.
fn secret_holder_answer(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    named: &[DefinitionField],
) -> Response {
    let message = named
        .iter()
        .map(|field| format!("{}: {SECRET_HOLDER_REASON}", field.as_str()))
        .collect::<Vec<_>>()
        .join(REASON_SEPARATOR);
    let fields: Vec<Value> = named
        .iter()
        .map(|field| {
            json!({
                "field": field.as_str(),
                "rule": SECRET_HOLDER_RULE,
                "message": SECRET_HOLDER_REASON,
            })
        })
        .collect();
    record_refused_change(state, caller, &request.kind, &message);
    Response::failure_with_fields(
        request.id,
        ErrorCode::Invalid,
        message,
        Some(Value::Array(fields)),
    )
}

fn invalid(state: &ServerState, caller: AgentId, request: &Request, message: &str) -> Response {
    let message = truncated(message, MAX_REFUSAL_TEXT_CHARS);
    journal_refusal(state, caller, &message);
    Response::failure(request.id, ErrorCode::Invalid, message)
}
