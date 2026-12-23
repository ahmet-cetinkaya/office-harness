// SPDX-License-Identifier: AGPL-3.0-or-later

//! The office structure requests of an agent connection (0074): a CEO or a
//! team lead reads the office structure, and a CEO changes it. Every request passes the structure
//! switch, the actor-field rule, and the role rule first, and every refusal
//! is recorded with the caller as actor.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use access_application::commands::authenticate_agent_call::AgentGrant;
use hierarchy_application::queries::tree::Tree;
use hierarchy_domain::{Role, TreeRow, is_descendant_of};
use kernel::{AgentId, TextRedactor, visible_text};
use serde_json::{Map, Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_board::{caller_of, refuse, role_refusal, unreadable};
use super::agent_call::{
    MAX_REFUSAL_TEXT_CHARS, journal_refusal, smuggled_field, smuggled_reason, truncated,
};
use super::agent_confirmations::{
    CONFIRMED_REQUESTS, PLACE_ARCHIVES, answer_confirmed, refuse_place_archive,
};
use super::agent_continue::{CONTINUE_REQUESTS, answer_continue};
use super::agent_structure_changes::{STRUCTURE_CHANGES, answer_change};
use super::server_state::ServerState;

const STRUCTURE_READ: &str = "structure.read";

/// The reason of every structure request while the switch is off (FR-006).
pub(super) const SWITCH_OFF_REFUSAL: &str =
    "the person switched off agent changes of the office structure";
const MEMBER_REFUSAL: &str =
    "the office structure is for CEO and team lead agents; this agent is a member";
const NO_ROLE_REFUSAL: &str =
    "the office structure is for CEO and team lead agents; this agent has no role";

/// Whether the agent connection routes `kind` to this file: exact types,
/// never a prefix, so a new type of the person stays refused on the agent
/// connection until it is named here.
pub(super) fn is_structure_request(kind: &str) -> bool {
    kind == STRUCTURE_READ
        || STRUCTURE_CHANGES.contains(&kind)
        || CONFIRMED_REQUESTS.contains(&kind)
        || PLACE_ARCHIVES.contains(&kind)
        || CONTINUE_REQUESTS.contains(&kind)
}

/// Answers a structure request of an agent connection: the switch, an actor
/// field, and the role refuse it with the reason before anything is read.
pub(super) async fn answer_structure_request(
    state: &ServerState,
    grant: &AgentGrant,
    request: Request,
) -> Response {
    let caller = grant.agent_id;
    if !state.structure_agent_settings.agents_change_structure() {
        return refuse(state, caller, &request, SWITCH_OFF_REFUSAL.to_owned());
    }
    if let Some(field) = smuggled_field(&request.fields) {
        return refuse(state, caller, &request, smuggled_reason(&field));
    }
    let tree = Arc::clone(&state.hierarchy_tree);
    let rows = match spawn_blocking(move || tree.store_snapshot()).await {
        Ok(Ok(rows)) => rows,
        Ok(Err(error)) => return unreadable(state, caller, &request, &error.to_string()),
        Err(error) => return unreadable(state, caller, &request, &error.to_string()),
    };
    let caller_row = caller_of(&rows, caller);
    if let Some(reason) = role_refusal(caller_row.as_ref(), MEMBER_REFUSAL, NO_ROLE_REFUSAL) {
        return refuse(state, caller, &request, reason.to_owned());
    }
    if request.kind == STRUCTURE_READ {
        return answer_read(state, caller, &request, rows).await;
    }
    if PLACE_ARCHIVES.contains(&request.kind.as_str()) {
        return refuse_place_archive(state, caller, &request);
    }
    if CONTINUE_REQUESTS.contains(&request.kind.as_str()) {
        return answer_continue(state, caller, request, rows).await;
    }
    let caller_role = caller_row.and_then(|row| row.role);
    if CONFIRMED_REQUESTS.contains(&request.kind.as_str()) {
        return answer_confirmed(state, caller, caller_role, request, rows).await;
    }
    answer_change(state, caller, caller_role, request, rows).await
}

/// Answers `structure.read` (FR-001). It takes no field, passes no hold and
/// no limit, and an answered read writes no record entry, as `agent.subtree`.
async fn answer_read(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rows: Vec<TreeRow>,
) -> Response {
    if let Some(key) = request.fields.keys().next() {
        let message = format!(
            "{STRUCTURE_READ} does not take the field {:?}",
            truncated(key, MAX_REFUSAL_TEXT_CHARS)
        );
        journal_refusal(state, caller, &message);
        return Response::failure(request.id, ErrorCode::Invalid, message);
    }
    if let Some(reason) = state.hold_service.read_refusal(caller, &rows) {
        return refuse(state, caller, request, reason);
    }
    let reader = state.clone();
    let read = spawn_blocking(move || OfficeView::read(&reader, caller, rows)).await;
    match read {
        Ok(Ok(view)) => Response::success(request.id, view.answer(&*state.redactor)),
        Ok(Err(error)) => unreadable(state, caller, request, &error),
        Err(error) => unreadable(state, caller, request, &error.to_string()),
    }
}

/// What the caller may see of the office, read once for one answer.
struct OfficeView {
    caller_role: Option<Role>,
    caller_team: Option<String>,
    rows: Vec<TreeRow>,
    subtree: HashSet<AgentId>,
    secret_holders: HashSet<AgentId>,
    tree: Tree,
    projects: Vec<Value>,
    agents: Vec<Value>,
}

impl OfficeView {
    fn read(state: &ServerState, caller: AgentId, rows: Vec<TreeRow>) -> Result<Self, String> {
        let tree = state
            .hierarchy_tree
            .fetch()
            .map_err(|error| error.to_string())?;
        let projects = listed(state, "project.list")?;
        let agents = listed(state, "agent.list")?;
        let subtree: HashSet<AgentId> = rows
            .iter()
            .map(|row| row.agent_id)
            .filter(|agent| *agent == caller || is_descendant_of(&rows, *agent, caller))
            .collect();
        let mut secret_holders = HashSet::new();
        for agent in &subtree {
            if state.secrets.holds_grant(*agent)?
                || state.agents.has_environment_additions(*agent)?
            {
                secret_holders.insert(*agent);
            }
        }
        let caller_row = rows.iter().find(|row| row.agent_id == caller);
        Ok(Self {
            caller_role: caller_row.and_then(|row| row.role),
            caller_team: caller_row
                .and_then(|row| row.team_id)
                .map(|team| team.as_uuid_text()),
            rows,
            subtree,
            secret_holders,
            tree,
            projects,
            agents,
        })
    }

    fn is_lead(&self) -> bool {
        self.caller_role == Some(Role::Lead)
    }

    fn answer(&self, redactor: &dyn TextRedactor) -> Value {
        let teams = self.teams();
        let project_ids: HashSet<&str> = teams
            .iter()
            .filter_map(|team| team["project_id"].as_str())
            .collect();
        let projects: Vec<Value> = self
            .projects
            .iter()
            .filter(|project| {
                !self.is_lead()
                    || project["id"]
                        .as_str()
                        .is_some_and(|id| project_ids.contains(id))
            })
            .map(|project| self.project_answer(project, redactor))
            .collect();
        json!({
            "projects": projects,
            "teams": teams,
            "agents": self.agents_answer(redactor),
        })
    }

    /// A CEO also reads the folder, which it names when it asks for another
    /// one (0097).
    fn project_answer(&self, project: &Value, redactor: &dyn TextRedactor) -> Value {
        let mut answer = json!({"id": project["id"], "name": project["name"]});
        if !self.is_lead() {
            answer["folder"] = shown_text(&project["folder"], redactor);
        }
        answer
    }

    /// Every team without a lead or with an active one; a lead sees its own team
    /// only.
    fn teams(&self) -> Vec<Value> {
        let active: HashSet<AgentId> = self.rows.iter().map(|row| row.agent_id).collect();
        self.tree
            .teams
            .iter()
            .filter(|team| {
                team.lead
                    .as_ref()
                    .is_none_or(|lead| active.contains(&lead.agent_id))
            })
            .map(|team| {
                json!({
                    "id": team.team.id().as_uuid_text(),
                    "name": team.team.name().display(),
                    "project_id": team.team.project_id().map(|id| id.as_uuid_text()),
                    "lead_agent_id": team.lead.as_ref().map(|lead| lead.agent_id.as_uuid_text()),
                })
            })
            .filter(|team| !self.is_lead() || team["id"].as_str() == self.caller_team.as_deref())
            .collect()
    }

    /// Every active agent for a CEO, the own subtree for a lead; the state
    /// and definition fields only for the caller's own subtree.
    fn agents_answer(&self, redactor: &dyn TextRedactor) -> Vec<Value> {
        let places: HashMap<String, &TreeRow> = self
            .rows
            .iter()
            .map(|row| (row.agent_id.to_string(), row))
            .collect();
        self.agents
            .iter()
            .filter_map(|agent| {
                let id = agent["id"].as_str()?;
                let row = places.get(id).copied();
                let in_subtree = row.is_some_and(|row| self.subtree.contains(&row.agent_id));
                if self.is_lead() && !in_subtree {
                    return None;
                }
                let mut entry = place_entry(agent, row);
                if let Some(row) = row.filter(|_| in_subtree) {
                    let is_secret_holder = self.secret_holders.contains(&row.agent_id);
                    add_own_fields(&mut entry, agent, is_secret_holder, redactor);
                }
                Some(Value::Object(entry))
            })
            .collect()
    }
}

fn place_entry(agent: &Value, row: Option<&TreeRow>) -> Map<String, Value> {
    let mut entry = Map::new();
    entry.insert("id".to_owned(), agent["id"].clone());
    entry.insert("name".to_owned(), agent["name"].clone());
    entry.insert(
        "role".to_owned(),
        json!(row.and_then(|row| row.role).map(Role::as_str)),
    );
    entry.insert(
        "team_id".to_owned(),
        json!(
            row.and_then(|row| row.team_id)
                .map(|team| team.as_uuid_text())
        ),
    );
    entry.insert(
        "parent_agent_id".to_owned(),
        json!(
            row.and_then(|row| row.parent_agent_id)
                .map(|parent| parent.to_string())
        ),
    );
    entry
}

/// The fields only the caller's own subtree shows. A secret holder's command
/// and folder are left out, as 0037 keeps its definition from agents (DV-2);
/// the others pass the secret redactor and the visible-text filter.
fn add_own_fields(
    entry: &mut Map<String, Value>,
    agent: &Value,
    is_secret_holder: bool,
    redactor: &dyn TextRedactor,
) {
    entry.insert("status".to_owned(), agent["status"].clone());
    entry.insert("project_id".to_owned(), agent["project_id"].clone());
    if is_secret_holder {
        return;
    }
    for field in ["command", "working_folder"] {
        entry.insert(field.to_owned(), shown_text(&agent[field], redactor));
    }
}

/// A text of the office as an agent reads it: with no secret value and in
/// visible form.
fn shown_text(value: &Value, redactor: &dyn TextRedactor) -> Value {
    value.as_str().map_or(Value::Null, |text| {
        Value::String(visible_text(&redactor.redact_text(text)))
    })
}

/// The array answer of a person's list request, read under no actor.
pub(super) fn listed(state: &ServerState, kind: &str) -> Result<Vec<Value>, String> {
    let request = Request {
        id: 0,
        kind: kind.to_owned(),
        fields: Map::new(),
    };
    match state.agents.run(&request) {
        Response::Success { result, .. } => result
            .as_array()
            .cloned()
            .ok_or_else(|| format!("{kind} answered no list")),
        Response::Failure { message, .. } => Err(message),
    }
}
