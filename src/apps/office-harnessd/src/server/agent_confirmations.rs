// SPDX-License-Identifier: AGPL-3.0-or-later

//! The confirmed actions of a CEO or a team lead agent (0074/FR-004, FR-005,
//! FR-010): an archive, a restore, a permanent delete, a team or project
//! delete, another folder for a project (0097), and a secret grant change
//! nothing at the request. Each one passes
//! the role, subtree, hold, and limit rules and becomes one confirmation item
//! that waits for the person. A revoke runs at once.

use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use agent_domain::entities::DefinitionChange;
use agent_domain::services::is_network_path;
use agent_domain::value_objects::AgentChangeMark;
use agent_presentation::contracts::DefinitionRequest;
use hierarchy_application::commands::send_report::FOR_PERSON_ONLY;
use hierarchy_domain::{DocumentMark, Role, TreeRow, document_record_part};
use kernel::{Actor, AgentId, TextRedactor, Timestamp, visible_text};
use notification_domain::{ConfirmationAction, ConfirmationItem, ConfirmationTargetKind};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_board::{refuse, unreadable};
use super::agent_call::{CHOICES_FIELD, journal_refusal, read_document_path, told_document};
use super::agent_requests::refusal_text;
use super::agent_structure::{SWITCH_OFF_REFUSAL, listed};
use super::agent_structure_changes::{
    LEAD_REFUSAL, Rejection, agent_field, in_subtree, name_of, rejected, team_in_reach,
    teams_without_lead,
};
use super::server_state::ServerState;
use crate::bridges::{DocumentIntake, NeedsYouBridge};

const AGENT_ARCHIVE: &str = "agent.archive";
const AGENT_RESTORE: &str = "agent.restore";
const AGENT_DELETE: &str = "agent.delete";
const TEAM_DELETE: &str = "team.delete";
const PROJECT_DELETE: &str = "project.delete";
pub(super) const PROJECT_SET_FOLDER: &str = "project.set_folder";
const SECRET_GRANT: &str = "secret.grant";
const SECRET_REVOKE: &str = "secret.revoke";
const CONFIRMATION_LIST: &str = "confirmation.list";

/// The requests of this file on the agent connection.
pub(super) const CONFIRMED_REQUESTS: [&str; 9] = [
    AGENT_ARCHIVE,
    AGENT_RESTORE,
    AGENT_DELETE,
    TEAM_DELETE,
    PROJECT_DELETE,
    PROJECT_SET_FOLDER,
    SECRET_GRANT,
    SECRET_REVOKE,
    CONFIRMATION_LIST,
];

/// The archives that neither the person nor an agent has (DV-1).
pub(super) const PLACE_ARCHIVES: [&str; 2] = ["project.archive", "team.archive"];

const PLACE_ARCHIVE_REFUSAL: &str =
    "a project or a team has no archive; ask to archive the team's lead";
const ACTIVE_DELETE_REFUSAL: &str = "only an archived agent is deleted permanently";
const OWN_ARCHIVE_REFUSAL: &str = "an agent cannot ask to archive itself";
const NOT_ARCHIVED_REFUSAL: &str = "the agent is not archived";
const ARCHIVED_OUTSIDE_REFUSAL: &str =
    "the archived agent had its last place outside the subtree of this agent";
const PROJECT_NOT_FOUND: &str = "the project does not exist";
const FOLDER_NOT_ABSOLUTE: &str = "folder must be an absolute path";
const FOLDER_ON_NETWORK: &str = "an agent cannot ask for a folder on another machine";
const FOLDER_NOT_THERE: &str = "this folder does not exist on this machine";
const FOLDER_IS_CURRENT: &str = "the project has this folder already";

const MAX_SECRET_NAME_CHARS: usize = 128;

/// How long a decided item stays in the asker's `confirmation.list`.
const LISTED_ITEMS_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// Answers a confirmed-action request after the switch, the actor-field
/// rule, and the role rule of the structure route passed.
pub(super) async fn answer_confirmed(
    state: &ServerState,
    caller: AgentId,
    caller_role: Option<Role>,
    request: Request,
    rows: Vec<TreeRow>,
) -> Response {
    match request.kind.as_str() {
        CONFIRMATION_LIST => return answer_list(state, caller, &request).await,
        SECRET_REVOKE => return answer_revoke(state, caller, request, &rows).await,
        TEAM_DELETE | PROJECT_DELETE | PROJECT_SET_FOLDER if caller_role != Some(Role::Ceo) => {
            return refuse(state, caller, &request, LEAD_REFUSAL.to_owned());
        }
        _ => {}
    }
    let document = match attached_document(&request) {
        Ok(document) => document,
        Err(rejection) => return rejected(state, caller, &request, rejection),
    };
    let item = match requested_item(state, caller, &request, rows.clone()).await {
        Ok(item) => item,
        Err(rejection) => return target_rejected(state, caller, &request, rejection),
    };
    open_item(state, caller, &request, (item, document), &rows).await
}

/// The path of the document that a confirmed request names. Choices go with a
/// report only (0107/FR-007).
fn attached_document(request: &Request) -> Result<Option<String>, Rejection> {
    if request.fields.contains_key(CHOICES_FIELD) {
        return Err(Rejection::Refused(FOR_PERSON_ONLY.to_owned()));
    }
    read_document_path(&request.fields).map_err(Rejection::Invalid)
}

/// Refuses an archive of a project or a team with the reason of DV-1.
pub(super) fn refuse_place_archive(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Response {
    refuse(state, caller, request, PLACE_ARCHIVE_REFUSAL.to_owned())
}

/// A refusal about the target's state is recorded with the same words as
/// the answer, as the other target rules of the agent connection are.
fn target_rejected(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rejection: Rejection,
) -> Response {
    let Rejection::Refused(reason) = rejection else {
        return rejected(state, caller, request, rejection);
    };
    journal_refusal(state, caller, &reason);
    Response::failure(request.id, ErrorCode::Refused, reason)
}

/// The item of one request, read from the office as it is now.
async fn requested_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rows: Vec<TreeRow>,
) -> Result<ConfirmationItem, Rejection> {
    let asker_name = name_of(&rows, caller);
    let mut item = match request.kind.as_str() {
        AGENT_ARCHIVE => archive_item(state, caller, request, &rows).await?,
        AGENT_RESTORE => restore_item(state, caller, request).await?,
        AGENT_DELETE => archived_target_item(state, caller, request).await?,
        TEAM_DELETE => team_delete_item(state, caller, request, &rows).await?,
        PROJECT_DELETE => project_delete_item(state, caller, request).await?,
        PROJECT_SET_FOLDER => project_folder_item(state, caller, request).await?,
        _ => grant_item(state, caller, request, rows.clone()).await?,
    };
    item.asker_name = asker_name;
    let (scopes, wanted) = (Arc::clone(&state.memory.scopes), request.clone());
    let entries = spawn_blocking(move || scopes.entries_taken_by(&wanted))
        .await
        .map_err(|error| Rejection::Unreadable(error.to_string()))?
        .map_err(Rejection::Unreadable)?;
    item.expected_memory_entries = u32::try_from(entries).unwrap_or(u32::MAX);
    Ok(item)
}

/// The change of an agent's own `agent.update` that only names the command
/// and the working folder, or `None` for any other own change, which stays
/// refused (0074 D8).
pub(super) fn own_change_named(request: &Request) -> Option<DefinitionChange> {
    let change = DefinitionRequest::read(&request.fields)
        .and_then(|body| body.change())
        .ok()?;
    let names_other_field = change.name.is_some() || change.project_id.is_some();
    let names_cli_field = change.command.is_some() || change.working_folder.is_some();
    (names_cli_field && !names_other_field).then_some(change)
}

/// An agent's change of its own command or working folder: one confirmation
/// item that shows the current and the new value, and changes nothing until
/// the person accepts. The values are checked against the 0037 rules now, so
/// an item never shows a value that could not be saved.
pub(super) async fn request_own_change(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    change: &DefinitionChange,
    rows: &[TreeRow],
) -> Response {
    if !state.structure_agent_settings.agents_change_structure() {
        return refuse(state, caller, request, SWITCH_OFF_REFUSAL.to_owned());
    }
    let document = match attached_document(request) {
        Ok(document) => document,
        Err(rejection) => return rejected(state, caller, request, rejection),
    };
    let item = match own_change_item(state, caller, change, rows).await {
        Ok(item) => item,
        Err(rejection) => return target_rejected(state, caller, request, rejection),
    };
    open_item(state, caller, request, (item, document), rows).await
}

async fn own_change_item(
    state: &ServerState,
    caller: AgentId,
    change: &DefinitionChange,
    rows: &[TreeRow],
) -> Result<ConfirmationItem, Rejection> {
    let gateway = state.agents.clone();
    let wanted = change.clone();
    let next = spawn_blocking(move || gateway.check_definition(caller, &wanted))
        .await
        .map_err(|error| Rejection::Unreadable(error.to_string()))?
        .map_err(|error| Rejection::Invalid(refusal_text(&error)))?;
    let entry = agent_entry(state, caller)
        .await?
        .ok_or_else(|| Rejection::NotFound("the agent does not exist".to_owned()))?;
    let redactor = &*state.redactor;
    let mut item = new_item(
        caller,
        ConfirmationAction::OwnChange,
        ConfirmationTargetKind::Agent,
        caller.to_string(),
        name_of(rows, caller),
    );
    if change.command.is_some() {
        item.current_command = Some(shown(redactor, &text_of(&entry, "command")));
        item.new_command = Some(shown(redactor, next.command.as_str()));
        item.raw_new_command = Some(next.command.as_str().to_owned());
    }
    if change.working_folder.is_some() {
        let folder = next
            .working_folder
            .as_ref()
            .map_or_default(|folder| folder.to_string_lossy().into_owned());
        item.current_folder = Some(shown(redactor, &text_of(&entry, "working_folder")));
        item.new_folder = Some(shown(redactor, &folder));
        item.raw_new_folder = Some(folder);
    }
    item.target_fingerprint = Some(fingerprint_of(&entry));
    Ok(item)
}

/// A new item with the target and no sets; the asker's name comes later.
fn new_item(
    asker: AgentId,
    action: ConfirmationAction,
    target_kind: ConfirmationTargetKind,
    target_id: String,
    target_name: String,
) -> ConfirmationItem {
    ConfirmationItem::request(
        asker,
        String::new(),
        action,
        target_kind,
        target_id,
        target_name,
        Timestamp::from_unix_millis(now_ms()),
    )
}

async fn archive_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rows: &[TreeRow],
) -> Result<ConfirmationItem, Rejection> {
    let target = agent_field(request, "agent_id")?;
    if target == caller {
        return Err(Rejection::Refused(OWN_ARCHIVE_REFUSAL.to_owned()));
    }
    in_subtree(rows, caller, target)?;
    let probe = json!({
        "agent_id": target.to_string(),
        "expected_agent_ids": [],
        "expected_temp_ids": [],
        "expected_team_ids": [],
    });
    let set = current_set(state, caller, AGENT_ARCHIVE, probe).await?;
    let mut item = new_item(
        caller,
        ConfirmationAction::ArchiveAgent,
        ConfirmationTargetKind::Agent,
        target.to_string(),
        name_of(rows, target),
    );
    item.expected_agent_ids = texts(&set, "agent_ids");
    item.expected_temp_ids = texts(&set, "temp_ids");
    item.expected_team_ids = texts(&set, "team_ids");
    Ok(item)
}

async fn restore_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Result<ConfirmationItem, Rejection> {
    let mut item = archived_target_item(state, caller, request).await?;
    let probe = json!({
        "agent_id": item.target_id,
        "expected_agent_ids": [],
        "expected_team_id": Value::Null,
    });
    let set = current_set(state, caller, AGENT_RESTORE, probe).await?;
    item.expected_agent_ids = texts(&set, "agent_ids");
    item.expected_team_id = texts(&set, "team_ids").into_iter().next();
    Ok(item)
}

/// The item of a restore or a permanent delete: the target must be archived
/// and have had its last place in the caller's subtree.
async fn archived_target_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Result<ConfirmationItem, Rejection> {
    let target = agent_field(request, "agent_id")?;
    let guard = state.archive_guard.clone();
    let checked = spawn_blocking(move || {
        Ok::<_, String>((
            guard.is_archived(target)?,
            guard.is_archived_in_subtree(caller, target)?,
        ))
    })
    .await
    .map_err(|error| Rejection::Unreadable(error.to_string()))?
    .map_err(Rejection::Unreadable)?;
    let is_delete = request.kind == AGENT_DELETE;
    match checked {
        (false, _) if is_delete => Err(Rejection::Refused(ACTIVE_DELETE_REFUSAL.to_owned())),
        (false, _) => Err(Rejection::Refused(NOT_ARCHIVED_REFUSAL.to_owned())),
        (true, false) => Err(Rejection::Refused(ARCHIVED_OUTSIDE_REFUSAL.to_owned())),
        (true, true) => {
            let entry = agent_entry(state, target).await?.unwrap_or_default();
            let action = if is_delete {
                ConfirmationAction::DeleteAgent
            } else {
                ConfirmationAction::RestoreAgent
            };
            let mut item = new_item(
                caller,
                action,
                ConfirmationTargetKind::Agent,
                target.to_string(),
                text_of(&entry, "name"),
            );
            if is_delete {
                item.expected_agent_ids = archived_below(state, target).await?;
            }
            Ok(item)
        }
    }
}

/// The ids of the archived agents that a permanent delete of `target` takes
/// with it, as the item shows them and the accept confirms them.
async fn archived_below(state: &ServerState, target: AgentId) -> Result<Vec<String>, Rejection> {
    let guard = state.archive_guard.clone();
    let below = spawn_blocking(move || guard.archived_below(target))
        .await
        .map_err(|error| Rejection::Unreadable(error.to_string()))?
        .map_err(Rejection::Unreadable)?;
    let mut ids: Vec<String> = below.iter().map(ToString::to_string).collect();
    ids.sort();
    Ok(ids)
}

async fn team_delete_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rows: &[TreeRow],
) -> Result<ConfirmationItem, Rejection> {
    let without_lead = teams_without_lead(state)
        .await
        .map_err(Rejection::Unreadable)?;
    let reach = team_in_reach(request, caller, rows, &without_lead)?;
    if let Some(reason) = state.hold_service.refusal(caller, reach.hold_target, rows) {
        return Err(Rejection::Refused(reason));
    }
    let team = Some(reach.team);
    let tree = Arc::clone(&state.hierarchy_tree);
    let teams = spawn_blocking(move || tree.fetch())
        .await
        .map_err(|error| Rejection::Unreadable(error.to_string()))?
        .map_err(|error| Rejection::Unreadable(error.to_string()))?;
    let team_name = teams
        .teams
        .iter()
        .find(|entry| Some(entry.team.id()) == team)
        .map_or_default(|entry| entry.team.name().display().to_owned());
    let mut item = new_item(
        caller,
        ConfirmationAction::DeleteTeam,
        ConfirmationTargetKind::Team,
        team.map_or_default(|team| team.as_uuid_text()),
        team_name,
    );
    let mut members: Vec<String> = rows
        .iter()
        .filter(|row| row.team_id.is_some() && row.team_id == team)
        .map(|row| row.agent_id.to_string())
        .collect();
    members.sort();
    item.expected_agent_ids = members;
    Ok(item)
}

/// A project that agents or teams still use is refused at once with the
/// person's reason; the person's own delete checks it again at the accept.
async fn project_delete_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Result<ConfirmationItem, Rejection> {
    let project_id = request
        .fields
        .get("project_id")
        .and_then(Value::as_str)
        .ok_or_else(|| Rejection::Invalid("project_id is not valid".to_owned()))?
        .to_owned();
    let reader = state.clone();
    let wanted = project_id.clone();
    let project = spawn_blocking(move || project_in_use(&reader, &wanted))
        .await
        .map_err(|error| Rejection::Unreadable(error.to_string()))?
        .map_err(Rejection::Unreadable)?;
    let Some((name, refusal)) = project else {
        return Err(Rejection::NotFound(PROJECT_NOT_FOUND.to_owned()));
    };
    if let Some(reason) = refusal {
        return Err(Rejection::Refused(reason));
    }
    Ok(new_item(
        caller,
        ConfirmationAction::DeleteProject,
        ConfirmationTargetKind::Project,
        project_id,
        name,
    ))
}

/// Another folder for a project: the item shows both folders and every agent
/// that starts there. The folder that the agent read is checked in the form
/// in which `structure.read` shows it.
async fn project_folder_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
) -> Result<ConfirmationItem, Rejection> {
    let project_id = text_field(request, "project_id")?;
    let folder = text_field(request, "folder")?;
    let expected_folder = text_field(request, "expected_folder")?;
    let reader = state.clone();
    let (wanted_project, wanted_folder) = (project_id.clone(), folder.clone());
    let (users, rejection) = spawn_blocking(move || {
        let users = folder_users(&reader, &wanted_project)?;
        Ok((users, new_folder_rejection(&wanted_folder)))
    })
    .await
    .map_err(|error| Rejection::Unreadable(error.to_string()))?
    .map_err(Rejection::Unreadable)?;
    let Some(users) = users else {
        return Err(Rejection::NotFound(PROJECT_NOT_FOUND.to_owned()));
    };
    let current_folder = shown(&*state.redactor, &users.folder);
    if expected_folder != users.folder && expected_folder != current_folder {
        return Err(Rejection::Refused(format!(
            "the folder of the project is now {current_folder}"
        )));
    }
    if folder == users.folder {
        return Err(Rejection::Invalid(FOLDER_IS_CURRENT.to_owned()));
    }
    if let Some(rejection) = rejection {
        return Err(rejection);
    }
    let mut item = new_item(
        caller,
        ConfirmationAction::ChangeProjectFolder,
        ConfirmationTargetKind::Project,
        project_id,
        users.project_name.clone(),
    );
    item.current_folder = Some(current_folder);
    item.new_folder = Some(shown(&*state.redactor, &folder));
    item.raw_new_folder = Some(folder);
    item.target_fingerprint = Some(users.fingerprint());
    item.expected_agent_ids = users.agent_ids;
    item.expected_temp_ids = users.temp_ids;
    Ok(item)
}

fn text_field(request: &Request, field: &str) -> Result<String, Rejection> {
    request
        .fields
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| Rejection::Invalid(format!("{field} is not a text")))
}

/// Why an agent may not ask for `folder`. A network path is refused before
/// anything looks at it, so no agent makes this machine contact a host.
fn new_folder_rejection(folder: &str) -> Option<Rejection> {
    let path = Path::new(folder);
    if is_network_path(path) {
        return Some(Rejection::Refused(FOLDER_ON_NETWORK.to_owned()));
    }
    if !path.is_absolute() {
        return Some(Rejection::Invalid(FOLDER_NOT_ABSOLUTE.to_owned()));
    }
    (!path.is_dir()).then(|| Rejection::Invalid(FOLDER_NOT_THERE.to_owned()))
}

/// The folder of a project and the agents that start in it, archived ones
/// and temps included.
pub(super) struct FolderUsers {
    pub(super) project_name: String,
    pub(super) folder: String,
    pub(super) agent_ids: Vec<String>,
    pub(super) temp_ids: Vec<String>,
}

impl FolderUsers {
    pub(super) fn fingerprint(&self) -> String {
        hex_digest(&[&self.folder])
    }
}

/// `None` when the project does not exist.
pub(super) fn folder_users(
    state: &ServerState,
    project_id: &str,
) -> Result<Option<FolderUsers>, String> {
    let projects = listed(state, "project.list")?;
    let Some(project) = projects.iter().find(|entry| entry["id"] == project_id) else {
        return Ok(None);
    };
    let (temps, agents): (Vec<Value>, Vec<Value>) = listed(state, "agent.list")?
        .into_iter()
        .chain(listed(state, "agent.list_archived")?)
        .filter(|agent| {
            agent["project_id"] == project_id
                && agent["working_folder"].is_null()
                && agent["worktree"].is_null()
        })
        .partition(|agent| !agent["temp"].is_null());
    Ok(Some(FolderUsers {
        project_name: text_of(project, "name"),
        folder: text_of(project, "folder"),
        agent_ids: sorted_ids(&agents),
        temp_ids: sorted_ids(&temps),
    }))
}

fn sorted_ids(agents: &[Value]) -> Vec<String> {
    let mut ids: Vec<String> = agents.iter().map(|agent| text_of(agent, "id")).collect();
    ids.sort();
    ids
}

/// The project's name and the person's refusal when agents or teams use it,
/// or `None` when the project does not exist.
fn project_in_use(
    state: &ServerState,
    project_id: &str,
) -> Result<Option<(String, Option<String>)>, String> {
    let projects = listed(state, "project.list")?;
    let Some(project) = projects.iter().find(|entry| entry["id"] == project_id) else {
        return Ok(None);
    };
    let name = text_of(project, "name");
    let mut agents: Vec<String> = listed(state, "agent.list")?
        .into_iter()
        .chain(listed(state, "agent.list_archived")?)
        .filter(|agent| agent["project_id"] == project_id)
        .map(|agent| text_of(&agent, "name"))
        .collect();
    agents.sort();
    let tree = &state.hierarchy_tree;
    let active = tree.fetch().map_err(|error| error.to_string())?.teams;
    let archived = tree.archived_teams().map_err(|error| error.to_string())?;
    let mut teams: Vec<String> = active
        .iter()
        .map(|entry| &entry.team)
        .chain(&archived)
        .filter(|team| {
            team.project_id()
                .is_some_and(|id| id.to_string() == project_id)
        })
        .map(|team| team.name().display().to_owned())
        .collect();
    teams.sort();
    if agents.is_empty() && teams.is_empty() {
        return Ok(Some((name, None)));
    }
    let in_use = agent_application::common::errors::ProjectInUse {
        project: name.clone(),
        agents,
        teams,
    };
    Ok(Some((name, Some(in_use.to_string()))))
}

async fn grant_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    rows: Vec<TreeRow>,
) -> Result<ConfirmationItem, Rejection> {
    let target = agent_field(request, "agent_id")?;
    in_subtree(&rows, caller, target)?;
    let secret_name = request
        .fields
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| is_plain_secret_name(name))
        .ok_or_else(|| Rejection::Invalid("name is not a text".to_owned()))?
        .to_owned();
    let reader = state.clone();
    let built = spawn_blocking(move || grant_values(&reader, caller, target, &rows))
        .await
        .map_err(|error| Rejection::Unreadable(error.to_string()))?
        .map_err(Rejection::Unreadable)?;
    let Some(mut item) = built else {
        return Err(Rejection::NotFound("the agent does not exist".to_owned()));
    };
    item.secret_name = Some(secret_name);
    Ok(item)
}

/// The grant item with the target's shown values, marks, and fingerprint
/// (FR-010), or `None` when the target is gone.
fn grant_values(
    state: &ServerState,
    caller: AgentId,
    target: AgentId,
    rows: &[TreeRow],
) -> Result<Option<ConfirmationItem>, String> {
    let Some(entry) = agent_entry_now(state, target)? else {
        return Ok(None);
    };
    let approved = state.agents.approved_settings(target)?.unwrap_or_default();
    let redactor = &*state.redactor;
    let mut item = new_item(
        caller,
        ConfirmationAction::GrantSecret,
        ConfirmationTargetKind::Agent,
        target.to_string(),
        text_of(&entry, "name"),
    );
    item.shown_command = Some(shown(redactor, &text_of(&entry, "command")));
    item.shown_folder = Some(shown(redactor, &text_of(&entry, "working_folder")));
    let command_change = change_since_approval(
        approved.command.as_deref(),
        approved.command_changed_by_agent,
        &text_of(&entry, "command"),
    );
    let folder_change = change_since_approval(
        approved.folder.as_deref(),
        approved.folder_changed_by_agent,
        &text_of(&entry, "working_folder"),
    );
    item.command_mark = Some(mark(approved.command.is_some(), command_change.is_some()));
    item.folder_mark = Some(mark(approved.folder.is_some(), folder_change.is_some()));
    item.mark_detail = [command_change, folder_change]
        .into_iter()
        .flatten()
        .max_by_key(|change| change.at.as_unix_millis())
        .map(|change| {
            format!(
                "{} at {}",
                name_of(rows, change.agent_id),
                change.at.as_unix_millis()
            )
        });
    item.target_fingerprint = Some(fingerprint_of(&entry));
    Ok(Some(item))
}

/// A secret name goes into the item, the record, and the notification, so
/// it must be short visible text.
fn is_plain_secret_name(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= MAX_SECRET_NAME_CHARS && visible_text(name) == name
}

/// The mark of an agent's change to a field, or `None` once the field holds
/// the approved value again: a value that the person approved is not one
/// that an agent changed.
fn change_since_approval(
    approved: Option<&str>,
    mark: Option<AgentChangeMark>,
    current: &str,
) -> Option<AgentChangeMark> {
    mark.filter(|_| approved != Some(current))
}

fn mark(is_approved: bool, is_changed_by_agent: bool) -> String {
    let mark = match (is_approved, is_changed_by_agent) {
        (false, _) => "never_approved",
        (true, true) => "changed_by_agent",
        (true, false) => "none",
    };
    mark.to_owned()
}

fn shown(redactor: &dyn TextRedactor, text: &str) -> String {
    visible_text(&redactor.redact_text(text))
}

/// SHA-256 of the raw command, working folder, and project of an agent
/// entry: a grant or an own change runs only for the values it showed.
pub(super) fn fingerprint_of(entry: &Value) -> String {
    let texts = ["command", "working_folder", "project_id"].map(|field| text_of(entry, field));
    hex_digest(&texts.each_ref().map(String::as_str))
}

/// SHA-256 of the texts in order, each closed with a zero byte.
fn hex_digest(texts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for text in texts {
        hasher.update(text.as_bytes());
        hasher.update([0]);
    }
    hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            // Writing into a String cannot fail.
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The fingerprint of `target` as it is now, or `None` when it is gone.
pub(super) fn current_fingerprint(
    state: &ServerState,
    target: AgentId,
) -> Result<Option<String>, String> {
    Ok(agent_entry_now(state, target)?.map(|entry| fingerprint_of(&entry)))
}

/// The current expected set that the person's own request would take: the
/// probe carries sets that never match, so the service answers the set and
/// changes nothing. Any other answer refuses the request with its reason.
async fn current_set(
    state: &ServerState,
    caller: AgentId,
    kind: &str,
    fields: Value,
) -> Result<Value, Rejection> {
    let probe = Request {
        id: 0,
        kind: kind.to_owned(),
        fields: fields.as_object().cloned().unwrap_or_default(),
    };
    match state.hierarchy.handle_as(probe, Actor::Agent(caller)).await {
        Response::Failure {
            code: ErrorCode::Conflict,
            fields: Some(set),
            ..
        } => Ok(set),
        Response::Failure {
            code: ErrorCode::NotFound,
            message,
            ..
        } => Err(Rejection::NotFound(message)),
        Response::Failure { message, .. } => Err(Rejection::Refused(message)),
        Response::Success { .. } => Err(Rejection::Unreadable(format!(
            "{kind} answered a set that should never match"
        ))),
    }
}

/// Opens the item after the holds and the limit, and records the request.
async fn open_item(
    state: &ServerState,
    caller: AgentId,
    request: &Request,
    (item, document): (ConfirmationItem, Option<String>),
    rows: &[TreeRow],
) -> Response {
    let target = AgentId::from_uuid_text(&item.target_id)
        .filter(|_| item.target_kind == ConfirmationTargetKind::Agent);
    if let Some(target) = target
        && let Some(reason) = state.hold_service.refusal(caller, target, rows)
    {
        return refuse(state, caller, request, reason);
    }
    let holds = Arc::clone(&state.hold_service);
    let rows_owned = rows.to_vec();
    let limit_target = target.unwrap_or(caller);
    let reserved =
        spawn_blocking(move || holds.reserve_structure_change(caller, limit_target, &rows_owned))
            .await;
    let slot = match reserved {
        Ok(Ok(slot)) => slot,
        Ok(Err(refusal)) => return refuse(state, caller, request, refusal.reason),
        Err(error) => return unreadable(state, caller, request, &error.to_string()),
    };
    let needs_you = state.needs_you.clone();
    let documents = Arc::clone(&state.documents);
    let opened = spawn_blocking(move || {
        open_with_document((&needs_you, &documents), caller, item, document.as_deref())
    })
    .await;
    let item = match opened {
        Ok(Ok(item)) => item,
        Ok(Err(reason)) => {
            state.hold_service.release_structure_change(slot);
            return refuse(state, caller, request, reason);
        }
        Err(error) => {
            state.hold_service.release_structure_change(slot);
            return unreadable(state, caller, request, &error.to_string());
        }
    };
    let detail = request_detail(&item);
    let mark = item.document.as_ref().map(|document| DocumentMark {
        name: &document.name,
        size: document.size,
        fingerprint: &document.fingerprint,
    });
    let office_part = document_record_part(mark.as_ref(), 0);
    state
        .board_journal
        .confirmation_requested(caller, &format!("{office_part}{detail}"));
    state.notifications.record_confirmation_requested(
        caller,
        &item.asker_name,
        format!("{} {detail}", item.asker_name),
    );
    let mut answer = json!({"item_id": item.id, "state": "open"});
    if let Some(document) = &item.document {
        answer["document"] = told_document(&document.name, document.copied_at);
    }
    Response::success(request.id, answer)
}

/// Opens the item, with a kept copy of the file at `path` when the request
/// names one (0107/FR-002). A refused file leaves no item and no copy.
fn open_with_document(
    (needs_you, documents): (&NeedsYouBridge, &DocumentIntake),
    caller: AgentId,
    mut item: ConfirmationItem,
    path: Option<&str>,
) -> Result<ConfirmationItem, String> {
    let Some(path) = path else {
        return needs_you.open_confirmation(item);
    };
    // Before the file: a request over the cap reads and writes no document.
    let replaces = needs_you.check_room(&item)?;
    documents
        .keep_for(caller, path, replaces, |_texts, document| {
            item.document = Some(document.clone());
            Some(needs_you.open_confirmation(item))
        })
        .map_err(str::to_owned)?
}

/// What an item asks, in names only: never a command, a folder, or a value.
pub(super) fn request_detail(item: &ConfirmationItem) -> String {
    let name = visible_text(&item.target_name);
    match item.action {
        ConfirmationAction::ArchiveAgent => format!("asks to archive {name}"),
        ConfirmationAction::RestoreAgent => format!("asks to restore {name}"),
        ConfirmationAction::DeleteAgent => format!("asks to delete {name} permanently"),
        ConfirmationAction::DeleteTeam => format!("asks to delete the team {name}"),
        ConfirmationAction::DeleteProject => format!("asks to delete the project {name}"),
        ConfirmationAction::ChangeProjectFolder => {
            format!("asks to change the folder of the project {name}")
        }
        ConfirmationAction::GrantSecret => format!(
            "asks to grant the secret {} to {name}",
            item.secret_name.as_deref().unwrap_or_default()
        ),
        ConfirmationAction::OwnChange => "asks to change its own command or folder".to_owned(),
    }
}

/// A revoke runs at once (FR-004): the target must be in the subtree, and
/// a kept revoke counts against the limit of structure changes.
async fn answer_revoke(
    state: &ServerState,
    caller: AgentId,
    request: Request,
    rows: &[TreeRow],
) -> Response {
    let target = match agent_field(&request, "agent_id").and_then(|target| {
        in_subtree(rows, caller, target)?;
        Ok(target)
    }) {
        Ok(target) => target,
        Err(rejection) => return rejected(state, caller, &request, rejection),
    };
    if let Some(reason) = state.hold_service.refusal(caller, target, rows) {
        return refuse(state, caller, &request, reason);
    }
    let holds = Arc::clone(&state.hold_service);
    let rows_owned = rows.to_vec();
    let reserved =
        spawn_blocking(move || holds.reserve_structure_change(caller, target, &rows_owned)).await;
    let slot = match reserved {
        Ok(Ok(slot)) => slot,
        Ok(Err(refusal)) => return refuse(state, caller, &request, refusal.reason),
        Err(error) => return unreadable(state, caller, &request, &error.to_string()),
    };
    let response = state.secrets.handle_for_agent(caller, request).await;
    if matches!(response, Response::Failure { .. }) {
        state.hold_service.release_structure_change(slot);
    }
    response
}

/// `confirmation.list`: the caller's own items of the last 7 days, with the
/// state and reason only.
async fn answer_list(state: &ServerState, caller: AgentId, request: &Request) -> Response {
    if !request.fields.is_empty() {
        let message = format!("{CONFIRMATION_LIST} takes no field");
        return rejected(state, caller, request, Rejection::Invalid(message));
    }
    let needs_you = state.needs_you.clone();
    let since = now_ms() - LISTED_ITEMS_MS;
    let read = spawn_blocking(move || needs_you.confirmations_of(caller, since)).await;
    let items = match read {
        Ok(Ok(items)) => items,
        Ok(Err(error)) => return unreadable(state, caller, request, &error),
        Err(error) => return unreadable(state, caller, request, &error.to_string()),
    };
    let listed: Vec<Value> = items.iter().map(listed_item).collect();
    Response::success(request.id, json!({ "items": listed }))
}

fn listed_item(item: &ConfirmationItem) -> Value {
    let mut entry = Map::new();
    entry.insert("item_id".to_owned(), json!(item.id));
    entry.insert("action".to_owned(), json!(item.action.as_str()));
    entry.insert("target_id".to_owned(), json!(item.target_id));
    entry.insert("state".to_owned(), json!(item.state.as_str()));
    if let Some(reason) = &item.reason {
        entry.insert("reason".to_owned(), json!(reason));
    }
    Value::Object(entry)
}

/// The listed entry of an active or archived agent.
async fn agent_entry(state: &ServerState, agent: AgentId) -> Result<Option<Value>, Rejection> {
    let reader = state.clone();
    spawn_blocking(move || agent_entry_now(&reader, agent))
        .await
        .map_err(|error| Rejection::Unreadable(error.to_string()))?
        .map_err(Rejection::Unreadable)
}

fn agent_entry_now(state: &ServerState, agent: AgentId) -> Result<Option<Value>, String> {
    let id = agent.to_string();
    let found = listed(state, "agent.list")?
        .into_iter()
        .chain(listed(state, "agent.list_archived")?)
        .find(|entry| entry["id"] == id.as_str());
    Ok(found)
}

fn text_of(entry: &Value, field: &str) -> String {
    entry[field].as_str().unwrap_or_default().to_owned()
}

fn texts(set: &Value, field: &str) -> Vec<String> {
    set[field].as_array().map_or_default(|ids| {
        ids.iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    })
}

pub(super) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
#[path = "agent_confirmations.tests.rs"]
mod tests;
