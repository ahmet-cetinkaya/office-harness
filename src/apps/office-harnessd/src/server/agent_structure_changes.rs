// SPDX-License-Identifier: AGPL-3.0-or-later

//! The structure changes of a CEO agent (0074/FR-002, FR-003, FR-007): the
//! person's own requests for projects, teams, leads, and places, run under
//! the agent as actor after the role and subtree rules of the contract, the
//! holds, and the limit of structure changes. A kept change adds one record
//! entry and one notification that name the change with names only.

use std::collections::HashMap;
use std::sync::Arc;

use hierarchy_application::commands::hold::StructureSlot;
use hierarchy_domain::{Role, TeamId, TreeRow, check_descendant, lead_in_team};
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
    /// The name of the changed team while it has no lead to name it by.
    team: Option<String>,
}

/// A team that the caller may change.
pub(super) struct TeamReach {
    pub(super) team: TeamId,
    /// The lead, or the caller for a team without one (0098): only a CEO
    /// reaches this, and its own holds then apply.
    pub(super) hold_target: AgentId,
    pub(super) name_without_lead: Option<String>,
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
    let without_lead = match teams_without_lead(state).await {
        Ok(teams) => teams,
        Err(error) => return unreadable(state, caller, &request, &error),
    };
    let checked = match check(&request, caller, &rows, &without_lead) {
        Ok(checked) => checked,
        Err(rejection) => return rejected(state, caller, &request, rejection),
    };
    for extra in checked.hold_targets.iter().skip(1) {
        if let Some(reason) = state.hold_service.refusal(caller, *extra, &rows) {
            return refuse(state, caller, &request, reason);
        }
    }
    let target = checked.hold_targets.first().copied().unwrap_or(caller);
    let slot = match reserve_change(state, caller, target, &request, &rows).await {
        Ok(slot) => slot,
        Err(response) => return response,
    };
    let kind = request.kind.clone();
    let response = run_as(state, caller, request).await;
    match &response {
        Response::Success { result, .. } => {
            let detail = change_detail(&kind, result, &checked.detail_names);
            tell_change(state, caller, &rows, &detail);
        }
        Response::Failure { message, .. } => {
            state.hold_service.release_structure_change(slot);
            record_refused_change(state, caller, &kind, message);
        }
    }
    response
}

/// Takes a slot of the structure limit for one change by `caller`, after the
/// holds of `target`.
///
/// # Errors
/// The answer to give: the hold or the limit refused, or the task failed.
async fn reserve_change(
    state: &ServerState,
    caller: AgentId,
    target: AgentId,
    request: &Request,
    rows: &[TreeRow],
) -> Result<StructureSlot, Response> {
    let holds = Arc::clone(&state.hold_service);
    let rows = rows.to_vec();
    let reserved =
        spawn_blocking(move || holds.reserve_structure_change(caller, target, &rows)).await;
    match reserved {
        Ok(Ok(slot)) => Ok(slot),
        Ok(Err(refusal)) => Err(refuse(state, caller, request, refusal.reason)),
        Err(error) => Err(unreadable(state, caller, request, &error.to_string())),
    }
}

/// Records a kept change and tells the person of it once.
fn tell_change(state: &ServerState, caller: AgentId, rows: &[TreeRow], detail: &str) {
    state.board_journal.structure_changed(caller, detail);
    let asker_name = name_of(rows, caller);
    state.notifications.record_structure_changed(
        caller,
        &asker_name,
        format!("{asker_name} {detail}"),
    );
}

/// A create of a lead that takes over the members of a team without one
/// (0098): for the limit and the person it is a change of lead (0074/FR-007).
pub(super) struct LeadArrival {
    slot: StructureSlot,
    team_name: String,
}

impl LeadArrival {
    /// # Errors
    /// As `reserve_change`.
    pub(super) async fn reserve(
        state: &ServerState,
        caller: AgentId,
        request: &Request,
        team_name: String,
        rows: &[TreeRow],
    ) -> Result<Self, Response> {
        let slot = reserve_change(state, caller, caller, request, rows).await?;
        Ok(Self { slot, team_name })
    }

    /// Tells the change once the lead is made, and gives the slot back when
    /// it is not.
    pub(super) fn settle(
        self,
        state: &ServerState,
        caller: AgentId,
        rows: &[TreeRow],
        response: &Response,
    ) {
        let Response::Success { result, .. } = response else {
            return self.cancel(state);
        };
        let names = DetailNames {
            first: result["name"].as_str().unwrap_or_default().to_owned(),
            team: Some(self.team_name),
            ..DetailNames::default()
        };
        tell_change(
            state,
            caller,
            rows,
            &change_detail(TEAM_CHANGE_LEAD, result, &names),
        );
    }

    pub(super) fn cancel(self, state: &ServerState) {
        state.hold_service.release_structure_change(self.slot);
    }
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

/// The names of the teams that have no lead, by their ids.
pub(super) async fn teams_without_lead(
    state: &ServerState,
) -> Result<HashMap<TeamId, String>, String> {
    let tree = Arc::clone(&state.hierarchy_tree);
    let tree = spawn_blocking(move || tree.fetch())
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    Ok(tree
        .teams
        .into_iter()
        .filter(|entry| entry.lead.is_none())
        .map(|entry| (entry.team.id(), entry.team.name().display().to_owned()))
        .collect())
}

fn check(
    request: &Request,
    caller: AgentId,
    rows: &[TreeRow],
    without_lead: &HashMap<TeamId, String>,
) -> Result<Checked, Rejection> {
    let caller_only = || Checked {
        hold_targets: vec![caller],
        detail_names: DetailNames::default(),
    };
    match request.kind.as_str() {
        PROJECT_CREATE | PROJECT_RENAME => Ok(caller_only()),
        TEAM_CREATE => check_team_create(&request.fields).map(|()| caller_only()),
        TEAM_RENAME | TEAM_MOVE => {
            let reach = team_in_reach(request, caller, rows, without_lead)?;
            Ok(Checked {
                hold_targets: vec![reach.hold_target],
                detail_names: DetailNames {
                    team: reach.name_without_lead,
                    ..names(rows, reach.hold_target, None)
                },
            })
        }
        TEAM_CHANGE_LEAD => check_change_lead(request, caller, rows, without_lead),
        _ => check_agent_move(request, caller, rows, without_lead),
    }
}

fn check_team_create(fields: &serde_json::Map<String, Value>) -> Result<(), Rejection> {
    if fields.contains_key("lead_agent_id") {
        return Err(Rejection::Refused(EXISTING_LEAD_REFUSAL.to_owned()));
    }
    let Some(lead) = fields.get("lead").filter(|lead| !lead.is_null()) else {
        return Ok(());
    };
    let Some(lead) = lead.as_object() else {
        return Err(Rejection::Invalid("lead is not an object".to_owned()));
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
    without_lead: &HashMap<TeamId, String>,
) -> Result<Checked, Rejection> {
    let reach = team_in_reach(request, caller, rows, without_lead)?;
    let new_lead = agent_field(request, "new_lead_id")?;
    if new_lead == caller {
        return Err(Rejection::Refused(OWN_LEAD_REFUSAL.to_owned()));
    }
    in_subtree(rows, caller, new_lead)?;
    let has_old_lead = reach.name_without_lead.is_none();
    if has_old_lead
        && !request
            .fields
            .get("old_lead_stays")
            .is_some_and(Value::is_boolean)
    {
        return Err(Rejection::Invalid("old_lead_stays is missing".to_owned()));
    }
    Ok(Checked {
        hold_targets: vec![reach.hold_target, new_lead],
        detail_names: DetailNames {
            team: reach.name_without_lead,
            ..names(rows, new_lead, Some(reach.hold_target))
        },
    })
}

fn check_agent_move(
    request: &Request,
    caller: AgentId,
    rows: &[TreeRow],
    without_lead: &HashMap<TeamId, String>,
) -> Result<Checked, Rejection> {
    let agent = agent_field(request, "agent_id")?;
    in_subtree(rows, caller, agent)?;
    if request.fields.get("team_id").is_none_or(Value::is_null) {
        return Err(Rejection::Refused(NO_TEAM_REFUSAL.to_owned()));
    }
    let reach = team_in_reach(request, caller, rows, without_lead)?;
    Ok(Checked {
        hold_targets: vec![agent, reach.hold_target],
        detail_names: DetailNames {
            team: reach.name_without_lead,
            ..names(rows, agent, Some(reach.hold_target))
        },
    })
}

/// The team that `team_id` names, when the caller may change it: its lead is
/// in the caller's subtree, or it has no lead (0098). Only the routes of a CEO
/// call this.
pub(super) fn team_in_reach(
    request: &Request,
    caller: AgentId,
    rows: &[TreeRow],
    without_lead: &HashMap<TeamId, String>,
) -> Result<TeamReach, Rejection> {
    let team = request
        .fields
        .get("team_id")
        .and_then(Value::as_str)
        .and_then(TeamId::from_uuid_text)
        .ok_or_else(|| Rejection::Invalid("team_id is not valid".to_owned()))?;
    if let Some(lead) = lead_in_team(rows, team) {
        in_subtree(rows, caller, lead)?;
        return Ok(TeamReach {
            team,
            hold_target: lead,
            name_without_lead: None,
        });
    }
    let name = without_lead
        .get(&team)
        .ok_or_else(|| Rejection::NotFound(TEAM_NOT_FOUND.to_owned()))?;
    Ok(TeamReach {
        team,
        hold_target: caller,
        name_without_lead: Some(name.clone()),
    })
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
        .map_or_default(|row| row.name.clone())
}

fn names(rows: &[TreeRow], first: AgentId, second: Option<AgentId>) -> DetailNames {
    DetailNames {
        first: name_of(rows, first),
        second: second.map_or_default(|agent| name_of(rows, agent)),
        team: None,
    }
}

/// The change in words, from names only and never a command or a folder.
fn change_detail(kind: &str, result: &Value, names: &DetailNames) -> String {
    let result_name = result["name"].as_str().unwrap_or_default();
    let team_of = |lead: &str| {
        names.team.as_ref().map_or_else(
            || format!("the team of {lead}"),
            |team| format!("the team {team}"),
        )
    };
    match kind {
        PROJECT_CREATE => format!("created the project {result_name}"),
        PROJECT_RENAME => format!("renamed a project to {result_name}"),
        TEAM_CREATE => format!("created the team {result_name}"),
        TEAM_RENAME => format!("renamed {} to {result_name}", team_of(&names.first)),
        TEAM_MOVE => format!("moved {} to another project", team_of(&names.first)),
        TEAM_CHANGE_LEAD => format!(
            "made {} the lead of {}",
            names.first,
            team_of(&names.second)
        ),
        _ => format!("moved {} to {}", names.first, team_of(&names.second)),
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
