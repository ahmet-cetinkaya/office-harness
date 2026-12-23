// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_application::commands::create_team::{CreateTeamRequest, CreateTeamWithLeadRequest};
use hierarchy_application::commands::rename_team::{RenameTeamRequest, TeamRenameRefusal};
use hierarchy_application::commands::subtree::SubtreeRequest;
use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_application::common::ports::AgentSeed;
use hierarchy_application::queries::tree::TreeAgent;
use hierarchy_application::{
    ArchiveError, ArchiveService, CreateTeamHandler, PlaceAgentHandler, PlaceChangeService,
    RenameTeamHandler, RestoreError, RestoreService, SubtreeHandler, TreeQuery,
};
use kernel::AgentId;
use serde_json::{Value, json};
use wire::{Event, Request, Response};

use super::archive_requests::{
    AGENT_ARCHIVE, AGENT_RESTORE, agent_texts, archive_json, archive_set_json, read_archive,
    read_restore, restore_json,
};
use super::place_change_requests::{
    AGENT_MOVE, TEAM_CHANGE_LEAD, TEAM_DELETE, TEAM_MOVE, outcome_json, read_place_change,
};

/// The request prefixes this module answers.
pub const REQUEST_PREFIXES: [&str; 2] = ["team.", "hierarchy."];

/// The requests of the `agent.` family that this module answers, because
/// they change the tree (0040 contract).
pub const AGENT_REQUESTS: [&str; 3] = [AGENT_MOVE, AGENT_ARCHIVE, AGENT_RESTORE];

/// The tree event every client gets after a change (D6).
pub const TREE_EVENT: &str = "hierarchy.changed";

/// The causes of `hierarchy.changed` (0002 contract).
pub const CAUSE_TEAM_CREATED: &str = "team.created";
pub const CAUSE_TEAM_DELETED: &str = "team.deleted";
pub const CAUSE_TEAM_RENAMED: &str = "team.renamed";
pub const CAUSE_AGENT_MOVED: &str = "agent.moved";
pub const CAUSE_TEAM_MOVED: &str = "team.moved";
pub const CAUSE_LEAD_CHANGED: &str = "lead.changed";
pub const CAUSE_AGENT_PLACED: &str = "agent.placed";
pub const CAUSE_AGENT_UNPLACED: &str = "agent.unplaced";
pub const CAUSE_SUBTREE_STOPPED: &str = "subtree.stopped";
pub const CAUSE_SUBTREE_DELETED: &str = "subtree.deleted";
pub const CAUSE_AGENT_ARCHIVED: &str = "agent.archived";
pub const CAUSE_AGENT_RESTORED: &str = "agent.restored";

/// The use cases the hierarchy handlers call.
pub struct HierarchyUseCases {
    pub tree: Arc<TreeQuery>,
    pub create_team: CreateTeamHandler,
    pub place_change: PlaceChangeService,
    pub rename_team: RenameTeamHandler,
    pub place_agent: PlaceAgentHandler,
    pub subtree: SubtreeHandler,
    pub archive: ArchiveService,
    pub restore: RestoreService,
}

/// The answer to one request, with the events that every client gets.
#[derive(Debug)]
pub struct Handled {
    pub response: Response,
    pub events: Vec<Event>,
}

/// The handlers of the team and hierarchy requests. They block, so the host
/// runs them on a blocking thread.
pub struct HierarchyHandlers {
    use_cases: HierarchyUseCases,
}

impl HierarchyHandlers {
    #[must_use]
    pub fn new(use_cases: HierarchyUseCases) -> Self {
        Self { use_cases }
    }

    #[must_use]
    pub fn handle(&self, request: &Request) -> Handled {
        let id = request.id;
        match self.route(request) {
            Ok(success) => Handled {
                response: Response::success(id, success.result),
                events: success.events,
            },
            Err(error) => Handled {
                response: Response::failure_with_fields(
                    id,
                    error.code,
                    error.message,
                    error.fields,
                ),
                events: Vec::new(),
            },
        }
    }

    fn route(&self, request: &Request) -> Result<Success, HandlerError> {
        match request.kind.as_str() {
            "hierarchy.tree" => self.tree(),
            "team.create" => self.create_team(request),
            TEAM_DELETE => self.change_place(request, CAUSE_TEAM_DELETED),
            TEAM_MOVE => self.change_place(request, CAUSE_TEAM_MOVED),
            TEAM_CHANGE_LEAD => self.change_place(request, CAUSE_LEAD_CHANGED),
            AGENT_MOVE => self.change_place(request, CAUSE_AGENT_MOVED),
            AGENT_ARCHIVE => self.archive(request),
            AGENT_RESTORE => self.restore(request),
            "team.rename" => self.rename_team(request),
            "hierarchy.descendants" => self.descendants(request),
            other => Err(HandlerError::not_found(format!(
                "no request of the type {other}"
            ))),
        }
    }

    fn tree(&self) -> Result<Success, HandlerError> {
        let tree = self
            .use_cases
            .tree
            .fetch()
            .map_err(|error| handler_error(&error))?;
        Ok(Success::result(tree_json(&tree)))
    }

    /// The contract's `lead` object creates the lead; `lead_agent_id` picks
    /// an agent that exists. With neither, the team has no lead (0098).
    fn create_team(&self, request: &Request) -> Result<Success, HandlerError> {
        let name = read_string(&request.fields, "name").ok_or_else(missing("name"))?;
        let project_id = read_id(&request.fields, "project_id");
        let create_team = &self.use_cases.create_team;
        let team = match (
            request.fields.get("lead").filter(|lead| !lead.is_null()),
            request.fields.get("lead_agent_id"),
        ) {
            (Some(lead), None) => create_team.handle_with_new_lead(CreateTeamWithLeadRequest {
                name,
                project_id,
                lead: lead_seed(lead, project_id)?,
            }),
            (None, Some(_)) => {
                let lead_agent_id =
                    read_agent_id(&request.fields, "lead_agent_id").ok_or_else(|| {
                        HandlerError::invalid("lead_agent_id is not a valid identifier".to_owned())
                    })?;
                create_team.handle(&CreateTeamRequest {
                    name,
                    project_id,
                    lead_agent_id,
                })
            }
            (None, None) => {
                let has_project = request
                    .fields
                    .get("project_id")
                    .is_some_and(|project| !project.is_null());
                if has_project && project_id.is_none() {
                    return Err(HandlerError::invalid(
                        "project_id is not a valid identifier".to_owned(),
                    ));
                }
                create_team.handle_without_lead(&name, project_id)
            }
            _ => {
                return Err(HandlerError::invalid(
                    "give either lead or lead_agent_id".to_owned(),
                ));
            }
        }
        .map_err(|error| handler_error(&error))?;
        Ok(Success::result(team_json(&team)).with_event(tree_event(CAUSE_TEAM_CREATED)))
    }

    fn change_place(&self, request: &Request, cause: &str) -> Result<Success, HandlerError> {
        let change =
            read_place_change(&request.kind, &request.fields).map_err(HandlerError::invalid)?;
        let outcome = self
            .use_cases
            .place_change
            .handle(change)
            .map_err(|error| handler_error(&error))?;
        Ok(Success::result(outcome_json(&outcome)).with_event(tree_event(cause)))
    }

    fn archive(&self, request: &Request) -> Result<Success, HandlerError> {
        let archive = read_archive(&request.fields).map_err(HandlerError::invalid)?;
        let outcome = self
            .use_cases
            .archive
            .handle(&archive)
            .map_err(|error| archive_refusal(&error))?;
        Ok(Success::result(archive_json(&outcome)).with_event(tree_event(CAUSE_AGENT_ARCHIVED)))
    }

    fn restore(&self, request: &Request) -> Result<Success, HandlerError> {
        let restore = read_restore(&request.fields).map_err(HandlerError::invalid)?;
        let outcome = self
            .use_cases
            .restore
            .handle(&restore)
            .map_err(|error| restore_refusal(&error))?;
        Ok(Success::result(restore_json(&outcome)).with_event(tree_event(CAUSE_AGENT_RESTORED)))
    }

    fn rename_team(&self, request: &Request) -> Result<Success, HandlerError> {
        let team_id = read_team_id(&request.fields, "team_id").ok_or_else(missing("team_id"))?;
        let name = read_string(&request.fields, "name").ok_or_else(missing("name"))?;
        let expected_name =
            read_string(&request.fields, "expected_name").ok_or_else(missing("expected_name"))?;
        let team = self
            .use_cases
            .rename_team
            .handle(&RenameTeamRequest {
                team_id,
                name,
                expected_name,
            })
            .map_err(rename_refusal)?;
        Ok(Success::result(team_json(&team)).with_event(tree_event(CAUSE_TEAM_RENAMED)))
    }

    fn descendants(&self, request: &Request) -> Result<Success, HandlerError> {
        let agent_id =
            read_agent_id(&request.fields, "agent_id").ok_or_else(missing("agent_id"))?;
        let count = self
            .use_cases
            .subtree
            .descendant_count(agent_id)
            .map_err(|error| handler_error(&error))?;
        Ok(Success::result(json!({ "count": count })))
    }
}

struct Success {
    result: Value,
    events: Vec<Event>,
}

impl Success {
    fn result(result: Value) -> Self {
        Self {
            result,
            events: Vec::new(),
        }
    }

    fn with_event(mut self, event: Event) -> Self {
        self.events.push(event);
        self
    }
}

/// The subtree stop and delete need the agent module's `agent.stop` and
/// `agent.delete` shapes, so they extend those requests (FR-006, FR-007).
/// The extension lives in the agent handlers; this builds the shared
/// request model from the wire fields.
#[must_use]
pub fn subtree_request(request: &Request, agent_id: AgentId) -> SubtreeRequest {
    SubtreeRequest {
        agent_id,
        include_descendants: request
            .fields
            .get("include_descendants")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        confirmed_descendants: request
            .fields
            .get("descendant_count")
            .and_then(Value::as_u64)
            .and_then(|count| usize::try_from(count).ok()),
        // The agent handlers read the worktree choice and add it (0010).
        worktrees: hierarchy_application::common::ports::SubtreeWorktrees::default(),
    }
}

/// The `hierarchy.changed` event of one cause. Other crates of the host
/// publish it for the changes that arrive through the agent requests.
#[must_use]
pub fn tree_event(cause: &str) -> Event {
    Event::new(TREE_EVENT, {
        let mut fields = serde_json::Map::new();
        fields.insert("cause".to_owned(), Value::String(cause.to_owned()));
        fields
    })
}

fn tree_json(tree: &hierarchy_application::queries::tree::Tree) -> Value {
    json!({
        "ceo": tree.ceo.as_ref().map(agent_json),
        "teams": tree.teams.iter().map(|team| json!({
            "id": team.team.id().as_uuid_text(),
            "name": team.team.name().display(),
            "project_id": team.team.project_id().map(|id| id.as_uuid_text()),
            "created_at": team.team.created_at().as_unix_millis(),
            "lead": team.lead.as_ref().map(agent_json),
            "members": team.members.iter().map(agent_json).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "unassigned": tree.unassigned.iter().map(agent_json).collect::<Vec<_>>(),
    })
}

fn agent_json(agent: &TreeAgent) -> Value {
    json!({
        "id": agent.agent_id.as_uuid_text(),
        "role": agent.role.map(hierarchy_domain::Role::as_str),
        "team_id": agent.team_id.map(|team| team.as_uuid_text()),
    })
}

fn team_json(team: &hierarchy_domain::Team) -> Value {
    json!({
        "id": team.id().as_uuid_text(),
        "name": team.name().display(),
        "project_id": team.project_id().map(|id| id.as_uuid_text()),
        "lead_agent_id": team.lead_agent_id().map(|id| id.as_uuid_text()),
        "created_at": team.created_at().as_unix_millis(),
    })
}

/// The fields a `lead` object may carry: the `agent.create` fields the team
/// form sends. The team's project is the lead's, so a lead without a folder
/// starts in the project folder.
const LEAD_FIELDS: [&str; 3] = ["name", "command", "working_folder"];

fn lead_seed(
    lead: &Value,
    project_id: Option<kernel::ProjectId>,
) -> Result<AgentSeed, HandlerError> {
    let fields = lead
        .as_object()
        .ok_or_else(|| HandlerError::invalid("lead is not an object".to_owned()))?;
    if let Some(unknown) = fields
        .keys()
        .find(|key| !LEAD_FIELDS.contains(&key.as_str()))
    {
        return Err(HandlerError::invalid(format!(
            "{unknown} is not a field of lead"
        )));
    }
    Ok(AgentSeed {
        temp: None,
        name: read_string(fields, "name").ok_or_else(missing("lead.name"))?,
        command: read_string(fields, "command").ok_or_else(missing("lead.command"))?,
        working_folder: read_string(fields, "working_folder")
            .filter(|folder| !folder.is_empty())
            .map(std::path::PathBuf::from),
        project_id,
        additions: None,
        worktree: None,
        persona: None,
    })
}

fn read_string(fields: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    fields.get(key)?.as_str().map(str::to_owned)
}

fn read_agent_id(fields: &serde_json::Map<String, Value>, key: &str) -> Option<AgentId> {
    AgentId::from_uuid_text(fields.get(key)?.as_str()?)
}

fn read_team_id(
    fields: &serde_json::Map<String, Value>,
    key: &str,
) -> Option<hierarchy_domain::TeamId> {
    hierarchy_domain::TeamId::from_uuid_text(fields.get(key)?.as_str()?)
}

fn read_id(fields: &serde_json::Map<String, Value>, key: &str) -> Option<kernel::ProjectId> {
    kernel::ProjectId::from_uuid_text(fields.get(key)?.as_str()?)
}

fn missing(field: &'static str) -> impl Fn() -> HandlerError {
    move || HandlerError::invalid(format!("{field} is missing"))
}

struct HandlerError {
    code: wire::ErrorCode,
    message: String,
    /// The failing fields of an `invalid` answer, when the request names
    /// them.
    fields: Option<Value>,
}

impl HandlerError {
    fn not_found(message: String) -> Self {
        Self {
            code: wire::ErrorCode::NotFound,
            message,
            fields: None,
        }
    }

    fn invalid(message: String) -> Self {
        Self {
            code: wire::ErrorCode::Invalid,
            message,
            fields: None,
        }
    }
}

fn handler_error(error: &HierarchyApplicationError) -> HandlerError {
    let code =
        match error {
            HierarchyApplicationError::Invalid(_) | HierarchyApplicationError::InvalidInput(_) => {
                wire::ErrorCode::Invalid
            }
            // The `*Input` variants carry an agent-module message, so they keep
            // the code `agent.create` answers with — only the prefix is bare.
            HierarchyApplicationError::NotFoundInput(_)
            | HierarchyApplicationError::NotFound(_) => wire::ErrorCode::NotFound,
            HierarchyApplicationError::ConflictInput(_)
            | HierarchyApplicationError::Conflict(_) => wire::ErrorCode::Conflict,
            HierarchyApplicationError::Refused(_) | HierarchyApplicationError::NotArchived(_) => {
                wire::ErrorCode::Refused
            }
            HierarchyApplicationError::Storage(_) => wire::ErrorCode::Internal,
        };
    HandlerError {
        code,
        message: error.to_string(),
        fields: None,
    }
}

/// The wire answer of an archive that changed nothing (0044 contract): a
/// stale set is a `conflict` with the current ids, and a refusal names its
/// reason, with the agents whose stop failed.
fn archive_refusal(error: &ArchiveError) -> HandlerError {
    let message = error.to_string();
    let (code, fields) = match error {
        ArchiveError::NotFound(_) => (wire::ErrorCode::NotFound, None),
        ArchiveError::Conflict(_) => (wire::ErrorCode::Conflict, None),
        ArchiveError::Stale(current) => {
            (wire::ErrorCode::Conflict, Some(archive_set_json(current)))
        }
        ArchiveError::IsTemp(_) => (
            wire::ErrorCode::Refused,
            Some(json!({ "reason": "is_temp" })),
        ),
        ArchiveError::StopFailed(failures) => {
            let agent_ids: Vec<AgentId> = failures.iter().map(|failure| failure.agent_id).collect();
            (
                wire::ErrorCode::Refused,
                Some(json!({ "reason": "stop_failed", "agent_ids": agent_texts(&agent_ids) })),
            )
        }
        ArchiveError::Storage(_) => (wire::ErrorCode::Internal, None),
    };
    HandlerError {
        code,
        message,
        fields,
    }
}

/// The wire answer of a restore that changed nothing (0044 contract).
fn restore_refusal(error: &RestoreError) -> HandlerError {
    let message = error.to_string();
    let (code, fields) = match error {
        RestoreError::NotFound(_) => (wire::ErrorCode::NotFound, None),
        RestoreError::Conflict(_) => (wire::ErrorCode::Conflict, None),
        RestoreError::Stale(current) => {
            (wire::ErrorCode::Conflict, Some(archive_set_json(current)))
        }
        RestoreError::CeoExists => (
            wire::ErrorCode::Refused,
            Some(json!({ "reason": "ceo_exists" })),
        ),
        RestoreError::Storage(_) => (wire::ErrorCode::Internal, None),
    };
    HandlerError {
        code,
        message,
        fields,
    }
}

/// A broken name rule answers `invalid` with the failing field (0040
/// contract); a stale name answers `conflict` with the current name.
fn rename_refusal(refusal: TeamRenameRefusal) -> HandlerError {
    match refusal {
        TeamRenameRefusal::Name { rule, message } => HandlerError {
            fields: Some(json!([
                { "field": "name", "rule": rule.as_str(), "message": message }
            ])),
            ..HandlerError::invalid(message)
        },
        TeamRenameRefusal::Stale { .. } => HandlerError {
            code: wire::ErrorCode::Conflict,
            message: refusal.to_string(),
            fields: None,
        },
        TeamRenameRefusal::Other(error) => handler_error(&error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A creator refusal rides to the wire as `invalid` with the agent
    /// module's own text (#33 r2 LOW: the mapping is small, but the code a
    /// client sees is the contract, so it is asserted).
    #[test]
    fn an_invalid_input_maps_to_the_wire_invalid_code() {
        let error =
            HierarchyApplicationError::InvalidInput("agent name must not be empty".to_owned());
        let mapped = handler_error(&error);
        assert_eq!(mapped.code, wire::ErrorCode::Invalid);
        assert_eq!(mapped.message, "agent name must not be empty");
    }

    #[test]
    fn a_not_found_maps_to_the_wire_not_found_code() {
        let error = HierarchyApplicationError::NotFound("the team is gone".to_owned());
        let mapped = handler_error(&error);
        assert_eq!(mapped.code, wire::ErrorCode::NotFound);
        assert_eq!(mapped.message, "not found: the team is gone");
    }
}
