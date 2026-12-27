// SPDX-License-Identifier: AGPL-3.0-or-later

//! The person's answer to a confirmation item (0074/FR-005, D7):
//! `needs_you.confirm`. An accept claims the open item, so a second accept
//! or a replacing request runs nothing, checks the asker, the target, the
//! switch, and the holds again, and runs exactly the stored action as the
//! person's own request with the stored expected sets.

use std::sync::Arc;

use agent_application::commands::update_definition::DefinitionError;
use agent_domain::value_objects::OwnChange;
use hierarchy_domain::{Role, TeamId, TreeRow, check_descendant, document_seen_part, lead_in_team};
use kernel::AgentId;
use notification_application::commands::documents::SeenCopy;
use notification_domain::{
    ConfirmationAction, ConfirmationItem, ConfirmationState, ConfirmationTargetKind,
};
use serde_json::{Map, Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_confirmations::{
    PROJECT_SET_FOLDER, current_fingerprint, folder_users, request_detail,
};
use super::agent_requests::{AgentGateway, refusal_text};
use super::agent_structure::SWITCH_OFF_REFUSAL;
use super::agent_structure_changes::teams_without_lead;
use super::pending_own_change::{change_of, own_change_refusal_async};
use super::server_state::ServerState;
use crate::bridges::EXPECTED_ENTRIES_FIELD;

const CONFIRM_REQUEST: &str = "needs_you.confirm";

const ITEM_CHANGED: &str = "the item changed";
const ITEM_GONE: &str = "the item is gone";
const ASKER_GONE: &str = "the asking agent no longer exists or is archived";
const ASKER_ROLE_LOST: &str = "the asking agent no longer has the role for this request";
const TARGET_OUTSIDE: &str = "the target is no longer in the subtree of the asking agent";
const TARGET_GONE: &str = "the target no longer exists";
const FOLDER_CHANGED: &str = "the folder of the project changed";
const FOLDER_USERS_CHANGED: &str = "the agents that start in the folder changed";
const VALUES_CHANGED: &str = "the command, the folder, or the project of the agent changed";

/// A target or an asker that went, or a set that changed, since the request:
/// the item shows stale (FR-005).
fn stale(reason: &str) -> Outcome {
    Outcome::ended(ConfirmationState::Stale, reason)
}

/// Whether the user connection routes `kind` here, ahead of the
/// notification gateway that answers the rest of `needs_you.`.
pub(super) fn is_confirm_request(kind: &str) -> bool {
    kind == CONFIRM_REQUEST
}

/// How one decision ended, for the item, the record, and the answer.
struct Outcome {
    state: ConfirmationState,
    reason: Option<String>,
}

impl Outcome {
    fn ended(state: ConfirmationState, reason: impl Into<String>) -> Self {
        Self {
            state,
            reason: Some(reason.into()),
        }
    }
}

/// Answers `needs_you.confirm {item_id, accept}`.
pub(super) async fn answer_confirm(state: &ServerState, request: Request) -> Response {
    let (item_id, accept) = match decision_of(&request) {
        Ok(decision) => decision,
        Err(message) => return Response::failure(request.id, ErrorCode::Invalid, message),
    };
    let needs_you = state.needs_you.clone();
    let taken = spawn_blocking(move || {
        let taken = if accept {
            needs_you.claim_confirmation(&item_id)
        } else {
            needs_you.decline_confirmation(&item_id)
        }?;
        match taken {
            Some(item) => Ok(Ok(item)),
            None if needs_you.has_newer_confirmation(&item_id)? => Ok(Err(ITEM_CHANGED)),
            None => Ok(Err(ITEM_GONE)),
        }
    })
    .await
    .unwrap_or_else(|error| Err(error.to_string()));
    let item = match taken {
        Ok(Ok(item)) => item,
        Ok(Err(refusal)) => return Response::failure(request.id, ErrorCode::Conflict, refusal),
        Err(message) => return Response::failure(request.id, ErrorCode::Internal, message),
    };
    let outcome = if accept {
        let outcome = accepted(state, &item).await;
        state
            .needs_you
            .finish_confirmation(&item, outcome.state, outcome.reason.as_deref());
        outcome
    } else {
        Outcome {
            state: ConfirmationState::Declined,
            reason: None,
        }
    };
    record_decision(state, &item, &outcome);
    Response::success(request.id, answer_of(&outcome))
}

fn decision_of(request: &Request) -> Result<(String, bool), String> {
    let item_id = request
        .fields
        .get("item_id")
        .and_then(Value::as_str)
        .ok_or("item_id is not a text")?
        .to_owned();
    let accept = request
        .fields
        .get("accept")
        .and_then(Value::as_bool)
        .ok_or("accept is not a boolean")?;
    Ok((item_id, accept))
}

/// Checks the claimed item again and runs its action as the person's.
async fn accepted(state: &ServerState, item: &ConfirmationItem) -> Outcome {
    let takes_turn = matches!(
        item.action,
        ConfirmationAction::GrantSecret | ConfirmationAction::OwnChange
    );
    let _definitions = if takes_turn {
        Some(state.definition_turn.lock().await)
    } else {
        None
    };
    if let Err(outcome) = checked_again(state, item).await {
        return outcome;
    }
    if item.action == ConfirmationAction::OwnChange {
        return own_change_accepted(state, item).await;
    }
    let response = if item.action == ConfirmationAction::ChangeProjectFolder {
        match project_folder_request(state, item).await {
            Ok(request) => state.agents.handle(request).await,
            Err(outcome) => return outcome,
        }
    } else {
        run_as_person(state, item).await
    };
    match response {
        Response::Success { .. } => approve_granted_values(state, item).await,
        Response::Failure {
            code: ErrorCode::Conflict | ErrorCode::NotFound,
            message,
            ..
        } => stale(&message),
        Response::Failure { message, .. } => Outcome::ended(ConfirmationState::Refused, message),
    }
}

/// The checks of the data model at the accept: the switch, the asker and
/// its role, the target in its subtree, the holds, and for a grant the
/// values the item showed.
async fn checked_again(state: &ServerState, item: &ConfirmationItem) -> Result<(), Outcome> {
    let refused = |reason: &str| Outcome::ended(ConfirmationState::Refused, reason);
    if !state.structure_agent_settings.agents_change_structure() {
        return Err(refused(SWITCH_OFF_REFUSAL));
    }
    let tree = Arc::clone(&state.hierarchy_tree);
    let rows = spawn_blocking(move || tree.store_snapshot())
        .await
        .map_err(|error| refused(&error.to_string()))?
        .map_err(|error| refused(&error.to_string()))?;
    let asker = item.asker_id;
    let Some(asker_row) = rows.iter().find(|row| row.agent_id == asker) else {
        return Err(stale(ASKER_GONE));
    };
    if !has_role_for(asker_row.role, item.action) {
        return Err(refused(ASKER_ROLE_LOST));
    }
    let target = target_in_subtree(state, item, &rows).await?;
    // An archived agent or a project has no hold of its own; the office and
    // the asker's holds still apply to it (FR-005).
    let hold_target = target.unwrap_or(asker);
    if let Some(reason) = state.hold_service.refusal(asker, hold_target, &rows) {
        return Err(Outcome::ended(ConfirmationState::Refused, reason));
    }
    if item.action == ConfirmationAction::OwnChange {
        check_own_change_rules(state, asker).await?;
    }
    if matches!(
        item.action,
        ConfirmationAction::GrantSecret | ConfirmationAction::OwnChange
    ) {
        check_fingerprint(state, item, target).await?;
    }
    Ok(())
}

fn has_role_for(role: Option<Role>, action: ConfirmationAction) -> bool {
    match action {
        ConfirmationAction::DeleteTeam
        | ConfirmationAction::DeleteProject
        | ConfirmationAction::ChangeProjectFolder => role == Some(Role::Ceo),
        _ => matches!(role, Some(Role::Ceo | Role::Lead)),
    }
}

/// The active agent target whose holds the accept passes, after the subtree
/// rule of the request was checked again.
async fn target_in_subtree(
    state: &ServerState,
    item: &ConfirmationItem,
    rows: &[TreeRow],
) -> Result<Option<AgentId>, Outcome> {
    let refused = |reason: &str| Outcome::ended(ConfirmationState::Refused, reason);
    let asker = item.asker_id;
    match item.action {
        ConfirmationAction::ArchiveAgent | ConfirmationAction::GrantSecret => {
            let target = agent_target(item).ok_or_else(|| stale(TARGET_GONE))?;
            check_descendant(rows, asker, target).map_err(|_| stale(TARGET_OUTSIDE))?;
            Ok(Some(target))
        }
        ConfirmationAction::RestoreAgent | ConfirmationAction::DeleteAgent => {
            let target = agent_target(item).ok_or_else(|| stale(TARGET_GONE))?;
            let guard = state.archive_guard.clone();
            let in_subtree = spawn_blocking(move || guard.is_archived_in_subtree(asker, target))
                .await
                .map_err(|error| refused(&error.to_string()))?
                .map_err(|error| refused(&error))?;
            if in_subtree {
                Ok(None)
            } else {
                Err(stale(TARGET_OUTSIDE))
            }
        }
        ConfirmationAction::DeleteTeam => {
            let team = TeamId::from_uuid_text(&item.target_id).ok_or_else(|| stale(TARGET_GONE))?;
            if let Some(lead) = lead_in_team(rows, team) {
                check_descendant(rows, asker, lead).map_err(|_| stale(TARGET_OUTSIDE))?;
                return Ok(Some(lead));
            }
            // A team without a lead has no target of its own (0098); the
            // holds of the CEO that asked apply.
            let without_lead = teams_without_lead(state)
                .await
                .map_err(|error| refused(&error))?;
            without_lead
                .contains_key(&team)
                .then_some(None)
                .ok_or_else(|| stale(TARGET_GONE))
        }
        ConfirmationAction::OwnChange => Ok(Some(asker)),
        ConfirmationAction::DeleteProject | ConfirmationAction::ChangeProjectFolder => Ok(None),
    }
}

fn agent_target(item: &ConfirmationItem) -> Option<AgentId> {
    (item.target_kind == ConfirmationTargetKind::Agent)
        .then(|| AgentId::from_uuid_text(&item.target_id))
        .flatten()
}

/// The switches and the secret-holder rule of an own change, which the
/// request checked and the office can change before the accept.
async fn check_own_change_rules(state: &ServerState, asker: AgentId) -> Result<(), Outcome> {
    let refusal = own_change_refusal_async(state, asker)
        .await
        .map_err(|error| Outcome::ended(ConfirmationState::Refused, error))?;
    match refusal {
        Some(reason) => Err(Outcome::ended(ConfirmationState::Refused, reason)),
        None => Ok(()),
    }
}

/// An accepted own change goes in at once when the asker's status lets the
/// definition change, else it waits as a pending change until the asker
/// stops (D8). Both fields go in together or neither does.
async fn own_change_accepted(state: &ServerState, item: &ConfirmationItem) -> Outcome {
    let agents = state.agents.clone();
    let stored = item.clone();
    spawn_blocking(move || store_own_change(&agents, &stored))
        .await
        .unwrap_or_else(|error| Outcome::ended(ConfirmationState::Refused, error.to_string()))
}

fn store_own_change(agents: &AgentGateway, item: &ConfirmationItem) -> Outcome {
    let asker = item.asker_id;
    let command = item.raw_new_command.as_deref();
    let folder = item.raw_new_folder.as_deref();
    let is_locked = match agents.locks_definition(asker) {
        Ok(is_locked) => is_locked,
        Err(error) => return Outcome::ended(ConfirmationState::Refused, error),
    };
    if !is_locked {
        match agents.save_approved(asker, &change_of(command, folder)) {
            Ok(_) => return accepted_outcome(),
            // The asker started after the read above, so the change waits.
            Err(DefinitionError::Refused(_)) if agents.locks_definition(asker) == Ok(true) => {}
            Err(error) => {
                return Outcome::ended(ConfirmationState::Refused, refusal_text(&error));
            }
        }
    }
    match agents.set_pending(asker, OwnChange { command, folder }, &item.id) {
        Ok(()) => accepted_outcome(),
        Err(error) => Outcome::ended(ConfirmationState::Refused, error),
    }
}

fn accepted_outcome() -> Outcome {
    Outcome {
        state: ConfirmationState::Accepted,
        reason: None,
    }
}

/// A grant runs only for the command, folder, and project it showed (B1).
async fn check_fingerprint(
    state: &ServerState,
    item: &ConfirmationItem,
    target: Option<AgentId>,
) -> Result<(), Outcome> {
    let Some(target) = target else {
        return Err(stale(TARGET_GONE));
    };
    let reader = state.clone();
    let current = spawn_blocking(move || current_fingerprint(&reader, target))
        .await
        .unwrap_or_else(|error| Err(error.to_string()))
        .map_err(|error| Outcome::ended(ConfirmationState::Refused, error))?;
    if current.is_some() && current == item.target_fingerprint {
        Ok(())
    } else {
        Err(stale(VALUES_CHANGED))
    }
}

/// The person's own request of the stored action, with the stored sets.
async fn run_as_person(state: &ServerState, item: &ConfirmationItem) -> Response {
    let (kind, fields) = person_request(item);
    let request = Request {
        id: 0,
        kind: kind.to_owned(),
        fields,
    };
    match item.action {
        ConfirmationAction::ArchiveAgent
        | ConfirmationAction::RestoreAgent
        | ConfirmationAction::DeleteTeam => state.hierarchy.handle(request).await,
        ConfirmationAction::DeleteAgent | ConfirmationAction::DeleteProject => {
            state.agents.handle(request).await
        }
        ConfirmationAction::GrantSecret => state.secrets.handle(request).await,
        ConfirmationAction::OwnChange | ConfirmationAction::ChangeProjectFolder => {
            Response::failure(
                0,
                ErrorCode::Refused,
                "this action is not confirmed through this path",
            )
        }
    }
}

/// The person's change of the folder that the item shows. The folder and the
/// agents that start in it must still be the shown ones (0074/FR-005). The
/// request names the folder of now, so a change after this check is refused.
async fn project_folder_request(
    state: &ServerState,
    item: &ConfirmationItem,
) -> Result<Request, Outcome> {
    let refused = |reason: String| Outcome::ended(ConfirmationState::Refused, reason);
    let reader = state.clone();
    let project_id = item.target_id.clone();
    let users = spawn_blocking(move || folder_users(&reader, &project_id))
        .await
        .map_err(|error| refused(error.to_string()))?
        .map_err(refused)?
        .ok_or_else(|| stale(TARGET_GONE))?;
    if item.target_fingerprint.as_deref() != Some(users.fingerprint().as_str()) {
        return Err(stale(FOLDER_CHANGED));
    }
    if users.agent_ids != item.expected_agent_ids || users.temp_ids != item.expected_temp_ids {
        return Err(stale(FOLDER_USERS_CHANGED));
    }
    let fields = json!({
        "project_id": item.target_id,
        "folder": item.raw_new_folder,
        "expected_folder": users.folder,
    });
    Ok(Request {
        id: 0,
        kind: PROJECT_SET_FOLDER.to_owned(),
        fields: fields.as_object().cloned().unwrap_or_default(),
    })
}

fn person_request(item: &ConfirmationItem) -> (&'static str, Map<String, Value>) {
    let target = &item.target_id;
    let (kind, fields) = match item.action {
        ConfirmationAction::ArchiveAgent => (
            "agent.archive",
            json!({
                "agent_id": target,
                "expected_agent_ids": item.expected_agent_ids,
                "expected_temp_ids": item.expected_temp_ids,
                "expected_team_ids": item.expected_team_ids,
            }),
        ),
        ConfirmationAction::RestoreAgent => (
            "agent.restore",
            json!({
                "agent_id": target,
                "expected_agent_ids": item.expected_agent_ids,
                "expected_team_id": item.expected_team_id,
            }),
        ),
        ConfirmationAction::DeleteAgent => (
            "agent.delete",
            json!({
                "agent_id": target,
                "include_descendants": true,
                "descendant_count": item.expected_agent_ids.len(),
                (EXPECTED_ENTRIES_FIELD): item.expected_memory_entries,
            }),
        ),
        ConfirmationAction::DeleteTeam => (
            "team.delete",
            json!({
                "team_id": target,
                "confirm": true,
                "expected_agent_ids": item.expected_agent_ids,
                (EXPECTED_ENTRIES_FIELD): item.expected_memory_entries,
            }),
        ),
        ConfirmationAction::DeleteProject => (
            "project.delete",
            json!({
                "project_id": target,
                (EXPECTED_ENTRIES_FIELD): item.expected_memory_entries,
            }),
        ),
        ConfirmationAction::GrantSecret => (
            "secret.grant",
            json!({ "name": item.secret_name, "agent_id": target }),
        ),
        ConfirmationAction::OwnChange => ("agent.update", json!({})),
        ConfirmationAction::ChangeProjectFolder => (PROJECT_SET_FOLDER, json!({})),
    };
    (kind, fields.as_object().cloned().unwrap_or_default())
}

/// An accepted grant saves the shown command and folder as approved by the
/// person (FR-010).
async fn approve_granted_values(state: &ServerState, item: &ConfirmationItem) -> Outcome {
    let accepted = Outcome {
        state: ConfirmationState::Accepted,
        reason: None,
    };
    let Some(target) =
        agent_target(item).filter(|_| item.action == ConfirmationAction::GrantSecret)
    else {
        return accepted;
    };
    let agents = state.agents.clone();
    let approved = spawn_blocking(move || agents.approve_current(target))
        .await
        .unwrap_or_else(|error| Err(error.to_string()));
    if let Err(error) = approved {
        state
            .log
            .refusal(&format!("the granted values were not approved: {error}"));
    }
    accepted
}

/// One `confirmation_decided` entry that names the asker, with names only.
fn record_decision(state: &ServerState, item: &ConfirmationItem, outcome: &Outcome) {
    let seen = item
        .document
        .as_ref()
        .map(|document| state.needs_you.seen_copy(document));
    let detail = format!(
        "{}{}: {} {}",
        document_seen_part(seen.as_ref().map(SeenCopy::mark)),
        outcome.state.as_str(),
        item.asker_name,
        request_detail(item)
    );
    state
        .board_journal
        .confirmation_decided(item.asker_id, &detail);
}

fn answer_of(outcome: &Outcome) -> Value {
    let mut answer = Map::new();
    answer.insert("state".to_owned(), json!(outcome.state.as_str()));
    if let Some(reason) = &outcome.reason {
        answer.insert("reason".to_owned(), json!(reason));
    }
    Value::Object(answer)
}
