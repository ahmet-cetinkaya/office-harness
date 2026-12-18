// SPDX-License-Identifier: AGPL-3.0-or-later

//! The structure changes of a CEO agent (0074/FR-002, FR-003, FR-007): the
//! person's own requests for projects, teams, leads, and places, run under
//! the agent as actor after the role and subtree rules of the contract, the
//! holds, and the limit of structure changes. A kept change adds one record
//! entry and one notification that name the change with names only.

use std::sync::Arc;

use hierarchy_domain::{Role, TeamId, TreeRow, check_descendant};
use kernel::{Actor, AgentId};
use serde_json::Value;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_board::{record_refused_change, refuse, unreadable};
use super::agent_call::{
    MAX_REFUSAL_TEXT_CHARS, journal_refusal, refuse_outside_subtree, truncated,
};
use super::server_state::ServerState;

const PROJECT_CREATE: &str = "project.create";
const PROJECT_RENAME: &str = "project.rename";
const TEAM_CREATE: &str = "team.create";
const TEAM_RENAME: &str = "team.rename";
const TEAM_MOVE: &str = "team.move";
const TEAM_CHANGE_LEAD: &str = "team.change_lead";
const AGENT_MOVE: &str = "agent.move";

/// The person's requests that a CEO agent runs on its own word.
pub(super) const STRUCTURE_CHANGES: [&str; 7] = [
    PROJECT_CREATE,
    PROJECT_RENAME,
    TEAM_CREATE,
    TEAM_RENAME,
    TEAM_MOVE,
    TEAM_CHANGE_LEAD,
    AGENT_MOVE,
];

pub(super) const LEAD_REFUSAL: &str =
    "only a CEO agent changes projects, teams, leads, and places; this agent is a team lead";
const EXISTING_LEAD_REFUSAL: &str =
    "a new team takes a new lead; an existing agent becomes a lead through team.change_lead";
const LEAD_PROJECT_REFUSAL: &str = "the new lead takes the project of its team";
const NO_TEAM_REFUSAL: &str =
    "an agent keeps a team: a move to no team would take it out of the subtree";
const OWN_LEAD_REFUSAL: &str = "an agent cannot become a lead below itself";
const TEAM_NOT_FOUND: &str = "the team does not exist";

/// Why the route stops a change before it runs.
pub(super) enum Rejection {
    Refused(String),
    Invalid(String),
    NotFound(String),
    OutsideSubtree,
    Unreadable(String),
}

/// The agents whose holds the change passes; the first one is the target of
/// the limit slot. The names of the change go into its record and notice.
struct Checked {
    hold_targets: Vec<AgentId>,
    detail_names: DetailNames,
}

#[derive(Default)]
struct DetailNames {
    first: String,
    second: String,
}

/// Runs one structure change of `caller` after the checks of the contract.
pub(super) async fn answer_change(
    state: &ServerState,
    caller: AgentId,
    caller_role: Option<Role>,
    request: Request,
    rows: Vec<TreeRow>,
) -> Response {
    if caller_role != Some(Role::Ceo) {
        return refuse(state, caller, &request, LEAD_REFUSAL.to_owned());
    }
    let checked = match check(&request, caller, &rows) {
        Ok(checked) => checked,
        Err(rejection) => return rejected(state, caller, &request, rejection),
    };
    for extra in checked.hold_targets.iter().skip(1) {
        if let Some(reason) = state.hold_service.refusal(caller, *extra, &rows) {
            return refuse(state, caller, &request, reason);
        }
    }
    let target = checked.hold_targets.first().copied().unwrap_or(caller);
    let holds = Arc::clone(&state.hold_service);
    let rows_owned = rows.clone();
    let reserved =
        spawn_blocking(move || holds.reserve_structure_change(caller, target, &rows_owned)).await;
    let slot = match reserved {
        Ok(Ok(slot)) => slot,
        Ok(Err(refusal)) => return refuse(state, caller, &request, refusal.reason),
        Err(error) => return unreadable(state, caller, &request, &error.to_string()),
    };
    let kind = request.kind.clone();
    let response = run_as(state, caller, request).await;
    match &response {
        Response::Success { result, .. } => {
            let detail = change_detail(&kind, result, &checked.detail_names);
            state.board_journal.structure_changed(caller, &detail);
            let asker_name = name_of(&rows, caller);
            state.notifications.record_structure_changed(
                caller,
                &asker_name,
                format!("{asker_name} {detail}"),
            );
        }
        Response::Failure { message, .. } => {
            state.hold_service.release_structure_change(slot);
            record_refused_change(state, caller, &kind, message);
        }
    }
    response
}

/// Projects live in the agent module; teams and places in the hierarchy.
async fn run_as(state: &ServerState, caller: AgentId, request: Request) -> Response {
    let actor = Actor::Agent(caller);
    if request.kind.starts_with("project.") {
        state.agents.handle_as(request, actor).await.response
    } else {
        state.hierarchy.handle_as(request, actor).await
    }
}

fn check(request: &Request, caller: AgentId, rows: &[TreeRow]) -> Result<Checked, Rejection> {
    let caller_only = || Checked {
        hold_targets: vec![caller],
        detail_names: DetailNames::default(),
    };
    match request.kind.as_str() {
        PROJECT_CREATE | PROJECT_RENAME => Ok(caller_only()),
        TEAM_CREATE => check_team_create(&request.fields).map(|()| caller_only()),
        TEAM_RENAME | TEAM_MOVE => {
            let lead = team_lead_in_subtree(request, caller, rows)?;
            Ok(Checked {
                hold_targets: vec![lead],
                detail_names: names(rows, lead, None),
            })
        }
        TEAM_CHANGE_LEAD => check_change_lead(request, caller, rows),
        _ => check_agent_move(request, caller, rows),
    }
}

fn check_team_create(fields: &serde_json::Map<String, Value>) -> Result<(), Rejection> {
    if fields.contains_key("lead_agent_id") {
        return Err(Rejection::Refused(EXISTING_LEAD_REFUSAL.to_owned()));
    }
    let Some(lead) = fields.get("lead").and_then(Value::as_object) else {
        return Err(Rejection::Invalid("lead is missing".to_owned()));
    };
    if lead.contains_key("project_id") {
        return Err(Rejection::Refused(LEAD_PROJECT_REFUSAL.to_owned()));
    }
    Ok(())
}

fn check_change_lead(
    request: &Request,
    caller: AgentId,
    rows: &[TreeRow],
) -> Result<Checked, Rejection> {
    let old_lead = team_lead_in_subtree(request, caller, rows)?;
    let new_lead = agent_field(request, "new_lead_id")?;
    if new_lead == caller {
        return Err(Rejection::Refused(OWN_LEAD_REFUSAL.to_owned()));
    }
    in_subtree(rows, caller, new_lead)?;
    if !request
        .fields
        .get("old_lead_stays")
        .is_some_and(Value::is_boolean)
    {
        return Err(Rejection::Invalid("old_lead_stays is missing".to_owned()));
    }
    Ok(Checked {
        hold_targets: vec![old_lead, new_lead],
        detail_names: names(rows, new_lead, Some(old_lead)),
    })
}

fn check_agent_move(
    request: &Request,
    caller: AgentId,
    rows: &[TreeRow],
) -> Result<Checked, Rejection> {
    let agent = agent_field(request, "agent_id")?;
    in_subtree(rows, caller, agent)?;
    if request.fields.get("team_id").is_none_or(Value::is_null) {
        return Err(Rejection::Refused(NO_TEAM_REFUSAL.to_owned()));
    }
    let lead = team_lead_in_subtree(request, caller, rows)?;
    Ok(Checked {
        hold_targets: vec![agent, lead],
        detail_names: names(rows, agent, Some(lead)),
    })
}

/// The lead of the team that `team_id` names, which must be in the caller's
/// subtree.
pub(super) fn team_lead_in_subtree(
    request: &Request,
    caller: AgentId,
    rows: &[TreeRow],
) -> Result<AgentId, Rejection> {
    let team = request
        .fields
        .get("team_id")
        .and_then(Value::as_str)
        .and_then(TeamId::from_uuid_text)
        .ok_or_else(|| Rejection::Invalid("team_id is not valid".to_owned()))?;
    let lead = rows
        .iter()
        .find(|row| row.team_id == Some(team) && row.role == Some(Role::Lead))
        .map(|row| row.agent_id)
        .ok_or_else(|| Rejection::NotFound(TEAM_NOT_FOUND.to_owned()))?;
    in_subtree(rows, caller, lead)?;
    Ok(lead)
}

pub(super) fn in_subtree(
    rows: &[TreeRow],
    caller: AgentId,
    agent: AgentId,
) -> Result<(), Rejection> {
    check_descendant(rows, caller, agent).map_err(|_| Rejection::OutsideSubtree)
}

pub(super) fn agent_field(request: &Request, key: &str) -> Result<AgentId, Rejection> {
    request
        .fields
        .get(key)
        .and_then(Value::as_str)
        .and_then(AgentId::from_uuid_text)
        .ok_or_else(|| Rejection::Invalid(format!("{key} is not valid")))
}

pub(super) fn name_of(rows: &[TreeRow], agent: AgentId) -> String {
    rows.iter()
        .find(|row| row.agent_id == agent)
        .map(|row| row.name.clone())
        .unwrap_or_default()
}

fn names(rows: &[TreeRow], first: AgentId, second: Option<AgentId>) -> DetailNames {
    DetailNames {
        first: name_of(rows, first),
        second: second.map(|agent| name_of(rows, agent)).unwrap_or_default(),
    }
}

/// The change in words, from names only and never a command or a folder.
fn change_detail(kind: &str, result: &Value, names: &DetailNames) -> String {
    let result_name = result["name"].as_str().unwrap_or_default();
    match kind {
        PROJECT_CREATE => format!("created the project {result_name}"),
        PROJECT_RENAME => format!("renamed a project to {result_name}"),
        TEAM_CREATE => format!("created the team {result_name}"),
        TEAM_RENAME => format!("renamed the team of {} to {result_name}", names.first),
        TEAM_MOVE => format!("moved the team of {} to another project", names.first),
        TEAM_CHANGE_LEAD => format!(
            "made {} the lead of the team of {}",
            names.first, names.second
        ),
        _ => format!("moved {} to the team of {}", names.first, names.second),
    }
}

pub(super) fn rejected(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rejection: Rejection,
) -> Response {
    let (code, message) = match rejection {
        Rejection::Refused(reason) => return refuse(state, caller, request, reason),
        Rejection::OutsideSubtree => return refuse_outside_subtree(state, caller, request),
        Rejection::Unreadable(message) => return unreadable(state, caller, request, &message),
        Rejection::Invalid(message) => (ErrorCode::Invalid, message),
        Rejection::NotFound(message) => (ErrorCode::NotFound, message),
    };
    journal_refusal(
        state,
        caller,
        &format!(
            "{}: {message}",
            truncated(&request.kind, MAX_REFUSAL_TEXT_CHARS)
        ),
    );
    Response::failure(request.id, code, message)
}
