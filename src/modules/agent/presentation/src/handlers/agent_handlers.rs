// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use agent_application::commands::continue_session::ContinueSessionHandler;
use agent_application::commands::create_agent::{
    CreateAgentHandler, CreateAgentRequest as CreateAgent, NewTemp,
};
use agent_application::commands::create_project::{
    CreateProjectHandler, CreateProjectRequest as CreateProject,
};
use agent_application::commands::delete_agent::{DeleteAgentHandler, DeleteWorktrees};
use agent_application::commands::delete_project::DeleteProjectHandler;
use agent_application::commands::rename_project::{
    RenameProjectHandler, RenameProjectRequest as RenameProject, RenameRefusal,
};
use agent_application::commands::rename_session::RenameSessionHandler;
use agent_application::commands::restore_system_prompt::RestoreSystemPromptHandler;
use agent_application::commands::resume_agent::{ResumeAgentHandler, ResumeOutcome};
use agent_application::commands::set_expert_mode::SetExpertModeHandler;
use agent_application::commands::set_keep_awake::SetKeepAwakeHandler;
use agent_application::commands::set_office_additions::SetOfficeAdditionsHandler;
use agent_application::commands::set_persona::SetPersonaHandler;
use agent_application::commands::set_project_folder::{
    FolderRefusal, SetProjectFolderHandler, SetProjectFolderRequest as SetProjectFolder,
};
use agent_application::commands::set_setting::SetSettingHandler;
use agent_application::commands::set_system_prompt::SetSystemPromptHandler;
use agent_application::commands::set_task_text::SetTaskTextHandler;
use agent_application::commands::sleep_agent::SleepAgentHandler;
use agent_application::commands::start_agent::{StartAgentHandler, StartOutcome};
use agent_application::commands::start_new_task::StartNewTaskHandler;
use agent_application::commands::stop_agent::StopAgentHandler;
use agent_application::commands::update_definition::UpdateDefinitionHandler;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::ceo_guide_service::CeoGuideService;
use agent_application::common::cli_check::CliCheck;
use agent_application::common::continuation::fresh_session_view;
use agent_application::common::model_lists::ModelLists;
use agent_application::queries::current_task::CurrentTaskHandler;
use agent_application::queries::file_view::{DiffQuestion, FileViewHandler};
use agent_application::queries::get_briefing::GetBriefingHandler;
use agent_application::queries::get_office_additions::GetOfficeAdditionsHandler;
use agent_application::queries::get_settings::GetSettingsHandler;
use agent_application::queries::get_system_prompt::GetSystemPromptHandler;
use agent_application::queries::list_agents::ListAgentsHandler;
use agent_application::queries::list_projects::ListProjectsHandler;
use agent_application::queries::list_sessions::ListSessionsHandler;
use agent_application::queries::project_folder_state::ProjectFolderStateHandler;
use agent_application::queries::worktrees::{WorktreeInfoHandler, WorktreeStatusHandler};
use agent_domain::entities::{Agent, DefinitionField};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ProjectId, SessionId, SettingKey};
use kernel::AgentId;
use serde_json::{Value, json};
use wire::{Event, Request, Response};

use super::handler_error::HandlerError;
use super::role_requests::{RoleRequests, RoleResult};
use super::subtree_requests::{SubtreeRequests, SubtreeResult};
use crate::contracts::{
    AdditionsRequest, AgentIdRequest, CeoGuideSaveRequest, CliCheckRequest, CreateAgentRequest,
    CreateProjectRequest, DefinitionRequest, DeleteAgentRequest, ExpertModeRequest, Fields,
    FilesCommitRequest, FilesCompareDiffRequest, FilesDiffRequest, FilesHistoryRequest,
    FilesListRequest, FilesReadRequest, KeepAwakeRequest, ModelListRequest, PersonaRequest,
    ProjectIdRequest, RenameProjectBody, RenameSessionRequest, ResumeAgentRequest, RolePlacement,
    SessionIdRequest, SetProjectFolderBody, SettingKeyRequest, SettingRequest, SleepAgentRequest,
    SystemPromptAgentRequest, SystemPromptSetRequest, TaskTextRequest, WakeAgentRequest,
    WorktreeInfoRequest, WorktreeStatusRequest,
};
use crate::mappings::{
    additions_changed_event, additions_json, agent_changed_event, agent_deleted_event, agent_json,
    agent_json_with_task, agent_status_event, agent_task_event, archived_agent_json,
    briefing_view_json, ceo_guide_json, changes_json, cli_check_json, commit_json, comparison_json,
    content_json, definition_changed_event, diff_json, history_json, listing_json, model_list_json,
    project_changed_event, project_json, session_json, session_line_json, setting_json,
    setup_changed_event, system_prompt_changed_event, system_prompt_view_json, worktree_info_json,
    worktree_outcome_json, worktree_status_json,
};

const PROJECT_CREATED: &str = "created";
const PROJECT_DELETED: &str = "deleted";
const PROJECT_RENAMED: &str = "renamed";
const PROJECT_FOLDER_CHANGED: &str = "folder_changed";

/// The host sends every request whose type starts with one of these to
/// `AgentHandlers`, except `agent.actions`.
pub const REQUEST_PREFIXES: [&str; 5] = [
    "agent.",
    "project.",
    "session.",
    "settings.",
    CEO_GUIDE_PREFIX,
];

/// The requests of the CEO guide card (0073). The person makes them; the
/// agent connection refuses the whole family.
pub const CEO_GUIDE_PREFIX: &str = "ceo_guide.";

/// The use cases that the handlers call.
#[derive(Clone)]
pub struct AgentUseCases {
    pub create_agent: CreateAgentHandler,
    pub delete_agent: DeleteAgentHandler,
    pub start_agent: StartAgentHandler,
    pub stop_agent: StopAgentHandler,
    pub start_new_task: StartNewTaskHandler,
    pub continue_session: ContinueSessionHandler,
    pub resume_agent: ResumeAgentHandler,
    pub sleep_agent: SleepAgentHandler,
    pub set_office_additions: SetOfficeAdditionsHandler,
    pub set_task_text: SetTaskTextHandler,
    pub set_keep_awake: SetKeepAwakeHandler,
    pub set_persona: SetPersonaHandler,
    pub set_expert_mode: SetExpertModeHandler,
    pub set_system_prompt: SetSystemPromptHandler,
    pub restore_system_prompt: RestoreSystemPromptHandler,
    pub update_definition: UpdateDefinitionHandler,
    pub get_office_additions: GetOfficeAdditionsHandler,
    pub get_briefing: GetBriefingHandler,
    pub get_system_prompt: GetSystemPromptHandler,
    pub ceo_guide: CeoGuideService,
    pub list_sessions: ListSessionsHandler,
    pub rename_session: RenameSessionHandler,
    /// The task session of an agent's latest run, for the agent wire (0052 D14).
    pub current_task: CurrentTaskHandler,
    pub list_agents: ListAgentsHandler,
    pub create_project: CreateProjectHandler,
    pub delete_project: DeleteProjectHandler,
    pub rename_project: RenameProjectHandler,
    pub set_project_folder: SetProjectFolderHandler,
    pub project_folder_state: ProjectFolderStateHandler,
    pub list_projects: ListProjectsHandler,
    /// The CLI check of the first-run setup (0078); it needs no agent.
    pub cli_check: CliCheck,
    /// The models that the programs list (0103).
    pub model_lists: ModelLists,
    pub set_setting: SetSettingHandler,
    pub get_settings: GetSettingsHandler,
    pub worktree_info: WorktreeInfoHandler,
    pub worktree_status: WorktreeStatusHandler,
    pub file_view: FileViewHandler,
}

/// The answer to one request, the events that every client gets because of
/// it, and the disk failure text when the disk is at fault.
#[derive(Debug)]
pub struct Handled {
    pub response: Response,
    pub events: Vec<Event>,
    pub disk_failure: Option<String>,
    /// The fields that a kept `agent.update` changed; empty for every other
    /// request and for a save that changed nothing.
    pub changed: Vec<DefinitionField>,
    /// Whether a kept `agent.persona.set` changed the persona. The persona is
    /// not a definition field (0068 D6), so it has its own flag.
    pub is_persona_changed: bool,
}

struct Success {
    result: Value,
    events: Vec<Event>,
    changed: Vec<DefinitionField>,
    is_persona_changed: bool,
}

impl Success {
    fn result(result: Value) -> Self {
        Self {
            result,
            events: Vec::new(),
            changed: Vec::new(),
            is_persona_changed: false,
        }
    }

    fn done() -> Self {
        Self::result(Value::Null)
    }

    fn with_event(mut self, event: Event) -> Self {
        self.events.push(event);
        self
    }
}

/// The handlers of the agent, project, and settings requests. Each one parses
/// its body, names the field at fault, and calls the use case. The handlers
/// block, so the host runs them on a blocking thread.
pub struct AgentHandlers {
    use_cases: AgentUseCases,
    /// The hierarchy's subtree bridge, when the host attaches it (0002).
    /// Absent keeps the single-agent behavior of 0001.
    subtree: OnceLock<Arc<dyn SubtreeRequests>>,
    /// The hierarchy's role bridge, when the host attaches it (0002). Absent
    /// refuses a `role` object, because no use case could place the agent.
    roles: OnceLock<Arc<dyn RoleRequests>>,
}

impl AgentHandlers {
    /// The use cases, for the host to bridge into other modules (the
    /// hierarchy's subtree stop and delete).
    #[must_use]
    pub fn use_cases(&self) -> &AgentUseCases {
        &self.use_cases
    }
}

impl AgentHandlers {
    #[must_use]
    pub fn new(use_cases: AgentUseCases) -> Self {
        Self {
            use_cases,
            subtree: OnceLock::new(),
            roles: OnceLock::new(),
        }
    }

    /// Attaches the hierarchy's subtree bridge (0002), so `agent.stop` and
    /// `agent.delete` accept `include_descendants`. Returns false when a
    /// bridge is already attached: the first attach wins, nothing is
    /// replaced.
    #[must_use]
    fn attach_subtree(&self, subtree: Arc<dyn SubtreeRequests>) -> bool {
        self.subtree.set(subtree).is_ok()
    }

    /// The host attaches the bridge once, when the handlers are already
    /// shared with the gateways. A second attach would wire a second bridge
    /// over the first, so a debug build names it a bug.
    pub fn with_subtree(&self, subtree: Arc<dyn SubtreeRequests>) {
        // First attach wins; the attach runs in every build, only the
        // panic is debug-only (a `debug_assert!` would skip the call in
        // release).
        let attached = self.attach_subtree(subtree);
        debug_assert!(attached, "the subtree bridge is attached twice");
    }

    /// Attaches the hierarchy's role bridge (0002), so `agent.create` with a
    /// `role` object creates and places in one step.
    pub fn with_roles(&self, roles: Arc<dyn RoleRequests>) {
        let attached = self.roles.set(roles).is_ok();
        debug_assert!(attached, "the role bridge is attached twice");
    }

    #[must_use]
    pub fn handle(&self, request: &Request) -> Handled {
        let id = request.id;
        match self.route(request) {
            Ok(success) => Handled {
                response: Response::success(id, success.result),
                events: success.events,
                disk_failure: None,
                changed: success.changed,
                is_persona_changed: success.is_persona_changed,
            },
            Err(error) => Handled {
                response: Response::failure_with_fields(
                    id,
                    error.code,
                    error.message,
                    error.fields,
                ),
                events: Vec::new(),
                disk_failure: error.disk_failure,
                changed: Vec::new(),
                is_persona_changed: false,
            },
        }
    }

    fn route(&self, request: &Request) -> Result<Success, HandlerError> {
        match request.kind.as_str() {
            "project.list" => self.list_projects(),
            "project.create" => self.create_project(request),
            "project.delete" => self.delete_project(request),
            "project.rename" => self.rename_project(request),
            "project.set_folder" => self.set_project_folder(request),
            "project.folder_state" => self.project_folder_state(request),
            "agent.list" => self.list_agents(),
            "agent.list_archived" => self.list_archived_agents(),
            "agent.create" => self.create_agent(request),
            "agent.delete" => self.delete_agent(request),
            "agent.worktree_info" => self.worktree_info(request),
            "agent.worktree_status" => self.worktree_status(request),
            "agent.files.list" => self.list_files(request),
            "agent.files.read" => self.read_file(request),
            "agent.files.changes" => self.file_changes(request),
            "agent.files.diff" => self.file_diff(request),
            "agent.files.history" => self.file_history(request),
            "agent.files.commit" => self.file_commit(request),
            "agent.files.compare" => self.compare_files(request),
            "agent.files.compare_diff" => self.compare_file_diff(request),
            "agent.start" => self.start_agent(request),
            "agent.stop" => self.stop_agent(request),
            "agent.new_task" => self.start_new_task(request),
            "agent.resume" => self.resume_agent(request),
            "agent.sleep" => self.sleep_agent(request),
            "agent.wake" => self.wake_agent(request),
            "agent.additions.get" => self.get_additions(request),
            "agent.additions.set" => self.set_additions(request),
            "agent.briefing.get" => self.get_briefing(request),
            "agent.task.set" => self.set_task_text(request),
            "agent.persona.set" => self.set_persona(request),
            "agent.system_prompt.get" => self.get_system_prompt(request),
            "agent.system_prompt.set" => self.set_system_prompt(request),
            "agent.system_prompt.restore" => self.restore_system_prompt(request),
            "agent.expert_mode.set" => self.set_expert_mode(request),
            "agent.keep_awake.set" => self.set_keep_awake(request),
            "agent.update" => self.update_definition(request),
            "agent.cli_check" => self.cli_check(request),
            "agent.model_list" => self.model_list(request),
            "session.list" => self.list_sessions(request),
            "session.rename" => self.rename_session(request),
            "session.continue" => self.continue_session(request),
            "ceo_guide.get" => self.get_ceo_guide(request),
            "ceo_guide.save" => self.save_ceo_guide(request),
            "ceo_guide.reset" => self.reset_ceo_guide(request),
            "settings.get" => self.get_setting(request),
            "settings.set" => self.set_setting(request),
            other => Err(HandlerError::not_found(format!(
                "no request of the type {other}"
            ))),
        }
    }

    fn list_projects(&self) -> Result<Success, HandlerError> {
        let projects = self.use_cases.list_projects.handle()?;
        let projects = projects.iter().map(project_json).collect();
        Ok(Success::result(Value::Array(projects)))
    }

    fn create_project(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = CreateProjectRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let project = self.use_cases.create_project.handle(CreateProject {
            name: body.name,
            folder: PathBuf::from(body.folder),
        })?;
        Ok(Success::result(project_json(&project))
            .with_event(project_changed_event(PROJECT_CREATED, project.id)))
    }

    fn delete_project(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = ProjectIdRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let project_id: ProjectId = parse_id("project_id", &body.project_id)?;
        self.use_cases.delete_project.handle(project_id)?;
        Ok(Success::done().with_event(project_changed_event(PROJECT_DELETED, project_id)))
    }

    fn rename_project(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = RenameProjectBody::read(&request.fields).map_err(HandlerError::invalid)?;
        let project_id: ProjectId = parse_id("project_id", &body.project_id)?;
        let project = self
            .use_cases
            .rename_project
            .handle(&RenameProject {
                project_id,
                name: body.name,
                expected_name: body.expected_name,
            })
            .map_err(rename_refusal)?;
        Ok(Success::result(project_json(&project))
            .with_event(project_changed_event(PROJECT_RENAMED, project.id)))
    }

    fn set_project_folder(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SetProjectFolderBody::read(&request.fields).map_err(HandlerError::invalid)?;
        let project_id: ProjectId = parse_id("project_id", &body.project_id)?;
        let saved = self
            .use_cases
            .set_project_folder
            .handle(&SetProjectFolder {
                project_id,
                folder: PathBuf::from(body.folder),
                expected_folder: PathBuf::from(body.expected_folder),
            })
            .map_err(folder_refusal)?;
        let success = Success::result(project_json(&saved.project));
        if !saved.is_changed {
            return Ok(success);
        }
        Ok(success.with_event(project_changed_event(PROJECT_FOLDER_CHANGED, project_id)))
    }

    /// `exists` is null for a network path, which nobody looked at.
    fn project_folder_state(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = ProjectIdRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let project_id: ProjectId = parse_id("project_id", &body.project_id)?;
        let exists = self.use_cases.project_folder_state.handle(project_id)?;
        Ok(Success::result(serde_json::json!({ "exists": exists })))
    }

    /// The active agents. An archived agent shows in `agent.list_archived`
    /// only (0044 D3).
    fn list_agents(&self) -> Result<Success, HandlerError> {
        let agents = self.use_cases.list_agents.handle()?;
        let active = agents
            .iter()
            .filter(|agent| !agent.is_archived())
            .map(|agent| self.agent_wire(agent))
            .collect::<Result<_, _>>()?;
        Ok(Success::result(Value::Array(active)))
    }

    fn list_archived_agents(&self) -> Result<Success, HandlerError> {
        let agents = self.use_cases.list_agents.handle()?;
        let archived = agents
            .iter()
            .filter(|agent| agent.is_archived())
            .map(archived_agent_json)
            .collect();
        Ok(Success::result(Value::Array(archived)))
    }

    fn create_agent(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = CreateAgentRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        if let Some(role) = body.role.as_ref() {
            return self.create_role_agent(&body, role);
        }
        let project_id = body
            .project_id
            .as_deref()
            .map(|text| parse_id::<ProjectId>("project_id", text))
            .transpose()?;
        let temp = new_temp(&body);
        let agent = self.use_cases.create_agent.handle(CreateAgent {
            name: body.name,
            command: body.command,
            working_folder: body.working_folder.map(PathBuf::from),
            project_id,
            additions: body.additions,
            worktree: body.worktree,
            temp,
            persona: body.persona,
        })?;
        Ok(Success::result(agent_json(&agent)).with_event(agent_changed_event(&agent)))
    }

    /// `agent.create` with a `role` object (0002, FR-003): the hierarchy's
    /// bridge creates and places in one step. Without the bridge there is
    /// nothing that could place the agent, so the request is refused and
    /// creates nothing (a plain no-role create would break the tree rules).
    fn create_role_agent(
        &self,
        body: &CreateAgentRequest,
        role: &RolePlacement,
    ) -> Result<Success, HandlerError> {
        let Some(roles) = self.roles.get() else {
            return Err(HandlerError::with_code(
                wire::ErrorCode::Refused,
                "role is not available: no hierarchy is attached",
            ));
        };
        let seed = super::role_requests::RoleSeed {
            name: body.name.clone(),
            command: body.command.clone(),
            working_folder: body.working_folder.clone(),
            project_id: body.project_id.clone(),
            additions: body.additions.clone(),
            worktree: body.worktree.clone(),
            temp: new_temp(body),
            persona: body.persona.clone(),
        };
        match roles.create_role_agent(
            &seed,
            &role.kind,
            role.parent_agent_id.clone(),
            role.team_id.clone(),
        ) {
            RoleResult::Created(agent_id) => {
                // The created agent reads back through the store the agent
                // module owns, so the answer is the record `agent.create`
                // always shows.
                let agent_id = parse_id::<AgentId>("agent_id", &agent_id)?;
                let agent = self.use_cases.list_agents.handle_one(agent_id)?;
                Ok(Success::result(agent_json(&agent)).with_event(agent_changed_event(&agent)))
            }
            RoleResult::Failed { code, message } => Err(HandlerError::with_code(code, message)),
        }
    }

    fn delete_agent(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = DeleteAgentRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        self.require_archived_or_temp(agent_id)?;
        if let Some(subtree) = self.subtree.get() {
            return subtree_delete(subtree.as_ref(), request, agent_id, &body.worktrees);
        }
        let outcome = self
            .use_cases
            .delete_agent
            .handle(agent_id, &body.worktrees)?;
        Ok(Success::result(worktree_outcome_json(&outcome))
            .with_event(agent_deleted_event(agent_id)))
    }

    /// A delete is the second step of a remove: only an archived agent or a
    /// temp reaches it (0044 D9). A temp ends through `temp.end` or its own
    /// end, which delete it as they always did.
    fn require_archived_or_temp(&self, agent_id: AgentId) -> Result<(), HandlerError> {
        let agent = self.use_cases.list_agents.handle_one(agent_id)?;
        if agent.is_archived() || agent.temp.is_some() {
            return Ok(());
        }
        Err(HandlerError::not_archived(format!(
            "{} is active; archive it first",
            agent.name
        )))
    }

    fn worktree_info(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = WorktreeInfoRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let project_id = body
            .project_id
            .as_deref()
            .map(|text| parse_id::<ProjectId>("project_id", text))
            .transpose()?;
        let info = self.use_cases.worktree_info.handle(
            body.folder.map(PathBuf::from),
            project_id,
            &body.name,
        )?;
        Ok(Success::result(worktree_info_json(info.as_ref())))
    }

    fn worktree_status(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = WorktreeStatusRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let views = self.use_cases.worktree_status.handle(&body.agent_ids)?;
        let entries = views.iter().map(worktree_status_json).collect();
        Ok(Success::result(Value::Array(entries)))
    }

    /// The `agent.files.*` requests only read: no event, no action record.
    fn list_files(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = FilesListRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let listing = self.use_cases.file_view.list(agent_id, &body.path)?;
        Ok(Success::result(listing_json(&listing)))
    }

    fn read_file(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = FilesReadRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let content = self
            .use_cases
            .file_view
            .read(agent_id, &body.path, body.reveal)?;
        Ok(Success::result(content_json(&content)))
    }

    fn file_changes(&self, request: &Request) -> Result<Success, HandlerError> {
        let changes = self.use_cases.file_view.changes(parse_agent_id(request)?)?;
        Ok(Success::result(changes_json(&changes)))
    }

    fn file_diff(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = FilesDiffRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let diff = self.use_cases.file_view.diff(
            agent_id,
            &DiffQuestion {
                path: &body.path,
                old_path: body.old_path.as_deref(),
                commit: body.commit.as_deref(),
                reveal: body.reveal,
            },
        )?;
        Ok(Success::result(diff_json(&diff)))
    }

    fn file_history(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = FilesHistoryRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let page = self.use_cases.file_view.history(agent_id, body.skip)?;
        Ok(Success::result(history_json(&page)))
    }

    fn file_commit(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = FilesCommitRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let detail = self.use_cases.file_view.commit(agent_id, &body.commit)?;
        Ok(Success::result(commit_json(&detail)))
    }

    fn compare_files(&self, request: &Request) -> Result<Success, HandlerError> {
        let comparison = self.use_cases.file_view.compare(parse_agent_id(request)?)?;
        Ok(Success::result(comparison_json(&comparison)))
    }

    fn compare_file_diff(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = FilesCompareDiffRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let diff = self
            .use_cases
            .file_view
            .compare_diff(agent_id, &body.path, body.reveal)?;
        Ok(Success::result(diff_json(&diff)))
    }

    fn start_agent(&self, request: &Request) -> Result<Success, HandlerError> {
        let agent_id = parse_agent_id(request)?;
        let outcome = self.use_cases.start_agent.handle(agent_id)?;
        Ok(started_session(outcome))
    }

    fn start_new_task(&self, request: &Request) -> Result<Success, HandlerError> {
        let agent_id = parse_agent_id(request)?;
        let outcome = self.use_cases.start_new_task.handle(agent_id)?;
        Ok(started_session_with_task(outcome))
    }

    fn resume_agent(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = ResumeAgentRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let resumer = &self.use_cases.resume_agent;
        let outcome = match &body.after_session {
            Some(text) => {
                let after_session: SessionId = parse_id("after_session", text)?;
                resumer.fall_back(agent_id, after_session)?
            }
            None => resumer.resume(agent_id)?,
        };
        Ok(resumed_session(outcome))
    }

    fn wake_agent(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = WakeAgentRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let waker = &self.use_cases.resume_agent;
        let outcome = if body.continue_only {
            waker.wake_continue_only(agent_id, body.detail.as_deref().unwrap_or_default())?
        } else {
            waker.wake_with_detail(agent_id, body.detail.as_deref())?
        };
        Ok(resumed_session(outcome))
    }

    fn sleep_agent(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SleepAgentRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let agent = self.use_cases.sleep_agent.handle(agent_id, &body.reason)?;
        Ok(Success::done().with_event(agent_status_event(agent_id, agent.status, None)))
    }

    fn set_task_text(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = TaskTextRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let agent = self.use_cases.set_task_text.handle(agent_id, &body.text)?;
        Ok(Success::result(self.agent_wire(&agent)?)
            .with_event(agent_task_event(agent_id, agent.task.as_ref())))
    }

    /// `agent.persona.set` (0068 D6): null or a blank text clears. A change
    /// sends `agent.definition.changed`, so every client shows the persona.
    fn set_persona(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = PersonaRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let saved = self
            .use_cases
            .set_persona
            .handle(agent_id, body.persona.as_deref())?;
        let task = self.use_cases.current_task.handle(agent_id)?;
        let success = Success::result(agent_json_with_task(&saved.agent, task.as_ref()));
        if !saved.is_changed {
            return Ok(success);
        }
        Ok(Success {
            is_persona_changed: true,
            ..success.with_event(definition_changed_event(&saved.agent, task.as_ref()))
        })
    }

    /// `agent.system_prompt.get` (0079 D9).
    fn get_system_prompt(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SystemPromptAgentRequest::read("agent.system_prompt.get", &request.fields)
            .map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        self.system_prompt_answer(agent_id)
    }

    /// `agent.system_prompt.set` (0079 D9). A kept save sends
    /// `agent.system_prompt.changed`; a refused one sends nothing.
    fn set_system_prompt(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SystemPromptSetRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        self.use_cases
            .set_system_prompt
            .handle(agent_id, &body.text)?;
        Ok(self
            .system_prompt_answer(agent_id)?
            .with_event(system_prompt_changed_event(agent_id)))
    }

    /// `agent.system_prompt.restore` (0079 D9): no event when the agent had
    /// no custom text to drop.
    fn restore_system_prompt(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SystemPromptAgentRequest::read("agent.system_prompt.restore", &request.fields)
            .map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let restored = self.use_cases.restore_system_prompt.handle(agent_id)?;
        let answer = self.system_prompt_answer(agent_id)?;
        Ok(if restored.is_changed {
            answer.with_event(system_prompt_changed_event(agent_id))
        } else {
            answer
        })
    }

    /// `agent.expert_mode.set` (0079 D9): no event when the flag already had
    /// the asked value.
    fn set_expert_mode(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = ExpertModeRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let set = self
            .use_cases
            .set_expert_mode
            .handle(agent_id, body.is_on)?;
        let answer = self.system_prompt_answer(agent_id)?;
        Ok(if set.is_changed {
            answer.with_event(system_prompt_changed_event(agent_id))
        } else {
            answer
        })
    }

    fn system_prompt_answer(&self, agent_id: AgentId) -> Result<Success, HandlerError> {
        let view = self.use_cases.get_system_prompt.handle(agent_id)?;
        Ok(Success::result(system_prompt_view_json(&view)))
    }

    /// `agent.keep_awake.set` (0088). A change sends
    /// `agent.definition.changed`, so every client shows the switch.
    fn set_keep_awake(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = KeepAwakeRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let saved = self.use_cases.set_keep_awake.handle(agent_id, body.is_on)?;
        let task = self.use_cases.current_task.handle(agent_id)?;
        let success = Success::result(agent_json_with_task(&saved.agent, task.as_ref()));
        if !saved.is_changed {
            return Ok(success);
        }
        Ok(success.with_event(definition_changed_event(&saved.agent, task.as_ref())))
    }

    fn update_definition(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = DefinitionRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let change = body.change().map_err(HandlerError::invalid)?;
        let saved = self.use_cases.update_definition.handle_if_named(
            agent_id,
            &change,
            body.expected_name.as_deref(),
        )?;
        let task = self.use_cases.current_task.handle(agent_id)?;
        let success = Success::result(agent_json_with_task(&saved.agent, task.as_ref()));
        if saved.changed.is_empty() {
            return Ok(success);
        }
        Ok(Success {
            changed: saved.changed,
            ..success.with_event(definition_changed_event(&saved.agent, task.as_ref()))
        })
    }

    fn continue_session(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SessionIdRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let session_id: SessionId = parse_id("session_id", &body.session_id)?;
        let outcome = self.use_cases.continue_session.handle(session_id)?;
        Ok(continued_session(outcome))
    }

    /// The agent as `agent.list` shows it, with the task session of its
    /// latest run (0052 D14) and the folder of the session that it runs now
    /// in the folder of its project (0097/FR-002).
    fn agent_wire(&self, agent: &Agent) -> Result<Value, HandlerError> {
        let task = self.use_cases.current_task.handle(agent.id)?;
        let session_folder = self.use_cases.list_sessions.running_folder(agent)?;
        let mut wire = agent_json_with_task(agent, task.as_ref());
        wire["session_folder"] = session_folder
            .map(|folder| folder.to_string_lossy().into_owned())
            .into();
        Ok(wire)
    }

    fn list_sessions(&self, request: &Request) -> Result<Success, HandlerError> {
        let agent_id = parse_agent_id(request)?;
        let views = self.use_cases.list_sessions.handle(agent_id)?;
        let sessions = views.iter().map(session_line_json).collect();
        Ok(Success::result(Value::Array(sessions)))
    }

    /// `session.rename` (0102): the actor of the scope gives the name.
    fn rename_session(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = RenameSessionRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let renamed = self.use_cases.rename_session.handle(
            agent_id,
            body.name.as_deref(),
            &ActorScope::current(),
        )?;
        Ok(Success::result(json!({
            "agent_id": agent_id.to_string(),
            "session_name": renamed.name.name,
        })))
    }

    fn get_additions(&self, request: &Request) -> Result<Success, HandlerError> {
        let agent_id = parse_agent_id(request)?;
        let view = self.use_cases.get_office_additions.handle(agent_id)?;
        Ok(Success::result(additions_json(&view)))
    }

    /// `agent.briefing.get` (0068 D14): the Briefing section of one agent.
    fn get_briefing(&self, request: &Request) -> Result<Success, HandlerError> {
        let agent_id = parse_agent_id(request)?;
        let view = self.use_cases.get_briefing.handle(agent_id)?;
        Ok(Success::result(briefing_view_json(&view)))
    }

    fn get_ceo_guide(&self, request: &Request) -> Result<Success, HandlerError> {
        refuse_fields(request)?;
        let view = self.use_cases.ceo_guide.view()?;
        Ok(Success::result(ceo_guide_json(&view)))
    }

    fn save_ceo_guide(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = CeoGuideSaveRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let view = self.use_cases.ceo_guide.save(&body.text)?;
        Ok(Success::result(ceo_guide_json(&view)))
    }

    fn reset_ceo_guide(&self, request: &Request) -> Result<Success, HandlerError> {
        refuse_fields(request)?;
        let view = self.use_cases.ceo_guide.reset()?;
        Ok(Success::result(ceo_guide_json(&view)))
    }

    fn set_additions(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = AdditionsRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id: AgentId = parse_id("agent_id", &body.agent_id)?;
        let view = self
            .use_cases
            .set_office_additions
            .handle(agent_id, body.additions)?;
        Ok(Success::result(additions_json(&view))
            .with_event(additions_changed_event(agent_id, &view)))
    }

    fn stop_agent(&self, request: &Request) -> Result<Success, HandlerError> {
        let agent_id = parse_agent_id(request)?;
        if let Some(subtree) = self.subtree.get() {
            return subtree_stop(subtree.as_ref(), request, agent_id);
        }
        let agent = self.use_cases.stop_agent.handle(agent_id)?;
        Ok(Success::done().with_event(agent_status_event(agent_id, agent.status, None)))
    }

    fn cli_check(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = CliCheckRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let result = self.use_cases.cli_check.check(&body.command)?;
        Ok(Success::result(cli_check_json(&result)))
    }

    fn model_list(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = ModelListRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let agent_id = body
            .agent_id
            .map(|id| parse_id("agent_id", &id))
            .transpose()?;
        let answer = self
            .use_cases
            .model_lists
            .ask(body.program, agent_id, body.is_refresh)?;
        Ok(Success::result(model_list_json(&answer)))
    }

    fn get_setting(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SettingKeyRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let key = SettingKey::parse(&body.key)
            .map_err(|error| HandlerError::invalid(error.to_string()))?;
        let settings = self.use_cases.get_settings.handle()?;
        Ok(Success::result(setting_json(
            key.as_str(),
            &settings.value_of(key),
        )))
    }

    fn set_setting(&self, request: &Request) -> Result<Success, HandlerError> {
        let body = SettingRequest::read(&request.fields).map_err(HandlerError::invalid)?;
        let settings = self.use_cases.set_setting.handle(&body.key, &body.value)?;
        let key = SettingKey::parse(&body.key)
            .map_err(|error| HandlerError::invalid(error.to_string()))?;
        let stored = settings.value_of(key);
        let success = Success::result(setting_json(key.as_str(), &stored));
        // Only the setup state tells the other windows (0078 D2).
        Ok(if key == SettingKey::SetupState {
            success.with_event(setup_changed_event(&stored))
        } else {
            success
        })
    }
}

/// The session that a start made, and the status event of its agent.
fn started_session(outcome: StartOutcome) -> Success {
    let status = outcome.agent.status;
    let detail = outcome.failure.as_deref();
    let event = agent_status_event(outcome.agent.id, status, detail);
    let view = fresh_session_view(outcome.session);
    Success::result(session_json(&view)).with_event(event)
}

/// A start that changes the task text (a new task clears it, a reopened task
/// session adopts its last text): the list learns the text from its own
/// event, not from the status event (0011 D3).
fn started_session_with_task(outcome: StartOutcome) -> Success {
    let task_event = agent_task_event(outcome.agent.id, outcome.agent.task.as_ref());
    started_session(outcome).with_event(task_event)
}

/// Only a reopened task session adopts its own task text (0011/PB-2 as
/// modified by 0052); any other continue keeps the text and sends no task
/// event.
fn continued_session(outcome: StartOutcome) -> Success {
    if outcome.session.task_session_id.is_some() {
        return started_session_with_task(outcome);
    }
    started_session(outcome)
}

/// The session that `agent.resume` started, with how it started.
fn resumed_session(outcome: ResumeOutcome) -> Success {
    let mut success = started_session(outcome.start);
    success.result["continued"] = Value::Bool(outcome.continued);
    if let Some(reason) = outcome.reason {
        success.result["reason"] = Value::String(reason);
    }
    success
}

fn parse_agent_id(request: &Request) -> Result<AgentId, HandlerError> {
    let body = AgentIdRequest::read(&request.fields).map_err(HandlerError::invalid)?;
    parse_id("agent_id", &body.agent_id)
}

/// Stops one agent or, when the request asks for it, its whole subtree
/// (FR-007). The events are one per stopped agent.
fn subtree_stop(
    subtree: &dyn SubtreeRequests,
    request: &Request,
    agent_id: AgentId,
) -> Result<Success, HandlerError> {
    subtree_outcome(subtree.stop_subtree(request, agent_id), |agent_id| {
        agent_status_event(agent_id, AgentStatus::Stopped, None)
    })
}

/// Deletes one agent or, when the request confirms the fresh descendant
/// count, its whole subtree (FR-006). The events are one per deleted agent.
fn subtree_delete(
    subtree: &dyn SubtreeRequests,
    request: &Request,
    agent_id: AgentId,
    worktrees: &DeleteWorktrees,
) -> Result<Success, HandlerError> {
    subtree_outcome(
        subtree.delete_subtree(request, agent_id, worktrees),
        agent_deleted_event,
    )
}

/// The answer to a subtree action: a null result with one event per
/// affected agent, or the wire failure the bridge reported.
fn subtree_outcome(
    result: SubtreeResult,
    event_of: impl Fn(AgentId) -> Event,
) -> Result<Success, HandlerError> {
    match result {
        SubtreeResult::Failed { code, message } => Err(HandlerError::with_code(code, message)),
        SubtreeResult::NotArchived(message) => Err(HandlerError::not_archived(message)),
        SubtreeResult::Stopped(ids) => Ok(Success {
            result: Value::Null,
            events: ids.into_iter().map(event_of).collect(),
            changed: Vec::new(),
            is_persona_changed: false,
        }),
        SubtreeResult::Deleted { agents, worktrees } => Ok(Success {
            result: worktree_outcome_json(&worktrees),
            events: agents.into_iter().map(event_of).collect(),
            changed: Vec::new(),
            is_persona_changed: false,
        }),
    }
}

/// The temp choice of a create. The creator is the actor of the request, so
/// an agent-made create names that agent and the person's names the person
/// (0020 D4).
fn new_temp(body: &CreateAgentRequest) -> Option<NewTemp> {
    body.temp_objective.clone().map(|objective| NewTemp {
        objective,
        creator: ActorScope::current(),
        creator_label: None,
        creator_maker: None,
        name_base: None,
    })
}

/// A request with no fields refuses any field that it gets.
fn refuse_fields(request: &Request) -> Result<(), HandlerError> {
    Fields(&request.fields)
        .refuse_other_than(&request.kind, &[])
        .map_err(HandlerError::invalid)
}

fn parse_id<T: std::str::FromStr>(field: &str, text: &str) -> Result<T, HandlerError> {
    text.parse()
        .map_err(|_| HandlerError::invalid(format!("{field} is not a valid identifier: {text}")))
}

/// A broken name rule answers `invalid` with the failing field (0040
/// contract); a stale name answers `conflict` with the current name.
fn rename_refusal(refusal: RenameRefusal) -> HandlerError {
    match refusal {
        RenameRefusal::Name { rule, message } => HandlerError {
            fields: Some(serde_json::json!([
                { "field": "name", "rule": rule.as_str(), "message": message }
            ])),
            ..HandlerError::invalid(message)
        },
        RenameRefusal::Stale { .. } => {
            HandlerError::with_code(wire::ErrorCode::Conflict, refusal.to_string())
        }
        RenameRefusal::Other(error) => error.into(),
    }
}

/// A broken folder rule answers `invalid`, and a folder that changed answers
/// `conflict` with the folder of now; both name the field and the rule.
fn folder_refusal(refusal: FolderRefusal) -> HandlerError {
    let message = refusal.to_string();
    let (code, rule, current) = match refusal {
        FolderRefusal::Relative => (wire::ErrorCode::Invalid, "relative", None),
        FolderRefusal::NotAFolder => (wire::ErrorCode::Invalid, "not_a_folder", None),
        FolderRefusal::Stale { current } => (wire::ErrorCode::Conflict, "stale", Some(current)),
        FolderRefusal::Other(error) => return error.into(),
    };
    HandlerError {
        fields: Some(serde_json::json!([
            { "field": "folder", "rule": rule, "message": message, "current": current }
        ])),
        ..HandlerError::with_code(code, message)
    }
}

#[cfg(test)]
#[path = "agent_handlers.tests.rs"]
mod tests;
