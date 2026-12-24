// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};

use agent_application::commands::continue_session::ContinueSessionHandler;
use agent_application::commands::create_agent::{CreateAgentHandler, NewTemp};
use agent_application::commands::create_project::CreateProjectHandler;
use agent_application::commands::delete_agent::DeleteAgentHandler;
use agent_application::commands::delete_project::DeleteProjectHandler;
use agent_application::commands::rename_project::RenameProjectHandler;
use agent_application::commands::rename_session::{RenameSessionHandler, RenameSessionStores};
use agent_application::commands::restore_system_prompt::RestoreSystemPromptHandler;
use agent_application::commands::resume_agent::ResumeAgentHandler;
use agent_application::commands::set_expert_mode::SetExpertModeHandler;
use agent_application::commands::set_keep_awake::SetKeepAwakeHandler;
use agent_application::commands::set_office_additions::SetOfficeAdditionsHandler;
use agent_application::commands::set_persona::SetPersonaHandler;
use agent_application::commands::set_project_folder::SetProjectFolderHandler;
use agent_application::commands::set_setting::SetSettingHandler;
use agent_application::commands::set_system_prompt::SetSystemPromptHandler;
use agent_application::commands::set_task_text::SetTaskTextHandler;
use agent_application::commands::sleep_agent::SleepAgentHandler;
use agent_application::commands::start_agent::StartAgentHandler;
use agent_application::commands::start_agent::StartOutcome;
use agent_application::commands::start_new_task::StartNewTaskHandler;
use agent_application::commands::stop_agent::StopAgentHandler;
use agent_application::commands::update_definition::UpdateDefinitionHandler;
use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::ceo_guide_service::CeoGuideService;
use agent_application::common::cli_check::CliCheck;
use agent_application::common::errors::{PortError, TerminalHostError};
use agent_application::common::hook_options_gate::StatusOptionsOffer;
use agent_application::common::interfaces::{
    ActionRecorder, AdditionsStore, AgentStore, CeoGuideStore, CliAdapter, CliAdapters, Clock,
    DiffRequest, FailureReporter, FileView, FileViewError, FolderCheck, OfficeActionRecorder,
    Presence, PresenceQuery, ProcessProbe, ProjectStore, SessionKeys, SessionNameStore,
    SessionPresence, SessionProcessStore, SessionStore, SettingsStore, SleepGate, TaskStore,
    TerminalHost,
};
use agent_application::common::interfaces::{Briefings, ModelListRunner, SystemPromptWrite};
use agent_application::common::model_lists::ModelLists;
use agent_application::common::models::{
    AgentActionEntry, BranchComparison, BriefingState, BriefingView, ChangeDelivery, ChangeList,
    CommitDetail, CommitPage, FileContent, FileDiff, FolderListing, OfficeActionEntry,
    PrepareLaunch, PreparedLaunch, ProbeError, ProcessKind, SessionNameChange, SessionNameWrite,
    SessionProcess, StartTerminal, StoredCeoGuide, StoredProcess, StoredSessionName,
};
use agent_application::common::models::{ListedModel, ModelListFailure, ModelListProgram};
use agent_application::common::session_ender::SessionEnder;
use agent_application::common::session_launcher::{LauncherServices, SessionLauncher};
use agent_application::common::session_process_recorder::SessionProcessRecorder;
use agent_application::common::sign_in_check::SIGN_IN_TIMEOUT;
use agent_application::queries::current_task::CurrentTaskHandler;
use agent_application::queries::file_view::FileViewHandler;
use agent_application::queries::get_briefing::GetBriefingHandler;
use agent_application::queries::get_office_additions::GetOfficeAdditionsHandler;
use agent_application::queries::get_settings::GetSettingsHandler;
use agent_application::queries::get_system_prompt::GetSystemPromptHandler;
use agent_application::queries::list_agents::ListAgentsHandler;
use agent_application::queries::list_projects::ListProjectsHandler;
use agent_application::queries::list_sessions::ListSessionsHandler;
use agent_application::queries::project_folder_state::ProjectFolderStateHandler;
use agent_domain::entities::{
    AdditionsRecord, Agent, DefinitionOutcome, DeliveryEnd, Task, TaskDelivery, TaskSession,
};
use agent_domain::enums::AgentStatus;
use agent_domain::services::RelativePath;
use agent_domain::value_objects::{
    AgentCommand, AgentWorktree, ArchiveMark, DisplayName, ExitResult, MachineId, Objective,
    ProjectId, SessionId, Settings, TaskDeliveryId, TaskSessionId, TaskSource, TaskText, TempMark,
};
use kernel::{Actor, AgentId, ArchiveSetId, NoRedaction, Timestamp};
use serde_json::{Value, json};
use wire::{Request, Response};

use super::*;
use crate::RoleSeed;
use agent_application::commands::delete_agent::WorktreeOutcome;

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// These paths read and write only what their fakes hold.
fn never_called() -> ! {
    panic!("not used in these tests")
}

/// The stored agents, recording the order of the deletes.
#[derive(Default)]
struct FakeAgents {
    agents: Mutex<Vec<Agent>>,
    deleted: Mutex<Vec<AgentId>>,
}

impl FakeAgents {
    fn insert_new(&self, agent_id: AgentId, status: AgentStatus) {
        let agent = Agent::new(
            agent_id,
            DisplayName::parse("agent name", "Ana").expect("name"),
            AgentCommand::parse("claude").expect("command"),
            None,
            Some(ProjectId::generate()),
            MachineId::generate(),
            Timestamp::from_unix_millis(0),
        )
        .expect("agent");
        locked(&self.agents).push(Agent { status, ..agent });
    }

    fn insert_temp(&self, agent_id: AgentId) {
        self.insert_new(agent_id, AgentStatus::Stopped);
        if let Some(agent) = locked(&self.agents)
            .iter_mut()
            .find(|agent| agent.id == agent_id)
        {
            agent.temp = Some(TempMark {
                objective: Objective::new("scout the logs").expect("objective"),
                creator: Actor::User,
                creator_label: None,
                creator_maker: None,
            });
        }
    }

    /// An agent that an archive already stopped and marked.
    fn insert_archived(&self, agent_id: AgentId) {
        self.insert_new(agent_id, AgentStatus::Stopped);
        if let Some(agent) = locked(&self.agents)
            .iter_mut()
            .find(|agent| agent.id == agent_id)
        {
            agent.archive = Some(ArchiveMark {
                at: Timestamp::from_unix_millis(0),
                by: Actor::User,
                set_id: ArchiveSetId::generate(),
            });
        }
    }

    fn insert_with_folder_and_project(&self, agent_id: AgentId) {
        let agent = Agent::new(
            agent_id,
            DisplayName::parse("agent name", "Ana").expect("name"),
            AgentCommand::parse("claude").expect("command"),
            Some(std::env::temp_dir()),
            Some(ProjectId::generate()),
            MachineId::generate(),
            Timestamp::from_unix_millis(0),
        )
        .expect("agent");
        locked(&self.agents).push(agent);
    }

    fn delete_order(&self) -> Vec<AgentId> {
        locked(&self.deleted).clone()
    }

    fn status_of(&self, agent_id: AgentId) -> Option<AgentStatus> {
        locked(&self.agents)
            .iter()
            .find(|agent| agent.id == agent_id)
            .map(|agent| agent.status)
    }
}

impl AgentStore for FakeAgents {
    fn insert(&self, agent: &Agent) -> Result<(), PortError> {
        locked(&self.agents).push(agent.clone());
        Ok(())
    }

    fn find(&self, agent_id: AgentId) -> Result<Option<Agent>, PortError> {
        Ok(locked(&self.agents)
            .iter()
            .find(|agent| agent.id == agent_id)
            .cloned())
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        Ok(locked(&self.agents).clone())
    }

    fn update_status(&self, agent_id: AgentId, status: AgentStatus) -> Result<(), PortError> {
        let mut agents = locked(&self.agents);
        let stored = agents
            .iter_mut()
            .find(|agent| agent.id == agent_id)
            .ok_or_else(|| PortError::NotFound {
                what: "agent".to_owned(),
            })?;
        stored.status = status;
        Ok(())
    }

    fn update_task(
        &self,
        agent_id: AgentId,
        task: Option<&agent_domain::value_objects::TaskText>,
    ) -> Result<(), PortError> {
        let mut agents = locked(&self.agents);
        let stored = agents
            .iter_mut()
            .find(|agent| agent.id == agent_id)
            .ok_or_else(|| PortError::NotFound {
                what: "agent".to_owned(),
            })?;
        stored.task = task.cloned();
        Ok(())
    }

    fn write_system_prompt(
        &self,
        id: AgentId,
        system_prompt: Option<&agent_domain::value_objects::SystemPrompt>,
    ) -> Result<SystemPromptWrite, PortError> {
        let mut agents = locked(&self.agents);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        if system_prompt.is_some() && !agent.is_expert_mode {
            return Ok(SystemPromptWrite::ExpertModeOff);
        }
        if system_prompt.is_none() && agent.system_prompt.is_none() {
            return Ok(SystemPromptWrite::NothingToClear);
        }
        let previous = std::mem::replace(&mut agent.system_prompt, system_prompt.cloned());
        Ok(SystemPromptWrite::Written { previous })
    }

    fn write_expert_mode(&self, id: AgentId, is_on: bool) -> Result<(), PortError> {
        let mut agents = locked(&self.agents);
        let stored = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: "agent".to_owned(),
            })?;
        stored.is_expert_mode = is_on;
        Ok(())
    }

    fn update_temp_objective(
        &self,
        id: AgentId,
        objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        let mut agents = locked(&self.agents);
        let stored = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: "agent".to_owned(),
            })?;
        if let Some(temp) = stored.temp.as_mut() {
            temp.objective = objective.clone();
        }
        Ok(())
    }

    fn update_definition(
        &self,
        current: &Agent,
        next: &Agent,
    ) -> Result<DefinitionOutcome, PortError> {
        let mut agents = locked(&self.agents);
        let Some(stored) = agents.iter_mut().find(|agent| agent.id == current.id) else {
            return Ok(DefinitionOutcome::NotFound);
        };
        let kept_fields: Vec<_> = current
            .changed_fields(next)
            .into_iter()
            .filter(|field| field.is_locked_by_status())
            .collect();
        if stored.status.locks_definition() && !kept_fields.is_empty() {
            return Ok(DefinitionOutcome::Locked(kept_fields));
        }
        stored.name = next.name.clone();
        stored.command = next.command.clone();
        stored.working_folder.clone_from(&next.working_folder);
        stored.project_id = next.project_id;
        Ok(DefinitionOutcome::Kept(Box::new(stored.clone())))
    }

    fn delete(&self, agent_id: AgentId) -> Result<(), PortError> {
        locked(&self.agents).retain(|agent| agent.id != agent_id);
        locked(&self.deleted).push(agent_id);
        Ok(())
    }
}

#[derive(Default)]
struct FakeProjects;

impl ProjectStore for FakeProjects {
    fn insert(&self, _project: &agent_domain::entities::Project) -> Result<(), PortError> {
        never_called()
    }

    fn find(&self, _id: ProjectId) -> Result<Option<agent_domain::entities::Project>, PortError> {
        Ok(None)
    }

    fn list(&self) -> Result<Vec<agent_domain::entities::Project>, PortError> {
        never_called()
    }

    fn rename(
        &self,
        _id: ProjectId,
        _name: &agent_domain::value_objects::DisplayName,
    ) -> Result<(), PortError> {
        never_called()
    }

    fn set_folder(
        &self,
        _id: ProjectId,
        _current: &std::path::Path,
        _folder: &std::path::Path,
    ) -> Result<bool, PortError> {
        never_called()
    }

    fn delete(&self, _id: ProjectId, _team_names: &[String]) -> Result<(), PortError> {
        never_called()
    }
}

#[derive(Default)]
struct FakeSettings;

impl SettingsStore for FakeSettings {
    fn load(&self) -> Result<Settings, PortError> {
        Ok(Settings::default())
    }

    fn save(&self, _settings: &Settings) -> Result<(), PortError> {
        Ok(())
    }
}

#[derive(Default)]
struct FakeAdditions;

impl AdditionsStore for FakeAdditions {
    fn load(&self, _agent_id: AgentId) -> Result<Option<AdditionsRecord>, PortError> {
        never_called()
    }

    fn save(&self, _agent_id: AgentId, _record: &AdditionsRecord) -> Result<(), PortError> {
        Ok(())
    }
}

/// The stored sessions; only an end of a running session reaches it.
#[derive(Default)]
struct FakeSessions;

struct NoSessionNames;

impl SessionNameStore for NoSessionNames {
    fn name_of(&self, _run_id: SessionId) -> Result<Option<StoredSessionName>, PortError> {
        never_called()
    }

    fn names_of_agent(
        &self,
        _agent_id: AgentId,
    ) -> Result<std::collections::HashMap<SessionId, StoredSessionName>, PortError> {
        Ok(std::collections::HashMap::new())
    }

    fn rename(
        &self,
        _run_id: SessionId,
        _change: &SessionNameChange,
    ) -> Result<SessionNameWrite, PortError> {
        never_called()
    }

    fn mark_in_cli(&self, _run_id: SessionId, _shown: &str) -> Result<bool, PortError> {
        never_called()
    }
}

impl SessionStore for FakeSessions {
    fn insert(&self, _session: &agent_domain::entities::Session) -> Result<(), PortError> {
        never_called()
    }

    fn find(&self, _id: SessionId) -> Result<Option<agent_domain::entities::Session>, PortError> {
        never_called()
    }

    fn list_for_agent(
        &self,
        _agent_id: AgentId,
    ) -> Result<Vec<agent_domain::entities::Session>, PortError> {
        Ok(Vec::new())
    }

    fn latest_for_agent(
        &self,
        _agent_id: AgentId,
    ) -> Result<Option<agent_domain::entities::Session>, PortError> {
        Ok(None)
    }

    fn set_cli_session_id(&self, _id: SessionId, _cli_session_id: &str) -> Result<(), PortError> {
        never_called()
    }

    fn cli_session_id_exists(&self, _cli_session_id: &str) -> Result<bool, PortError> {
        never_called()
    }

    fn set_task_session_id(
        &self,
        _id: SessionId,
        _task_session_id: agent_domain::value_objects::TaskSessionId,
    ) -> Result<(), PortError> {
        never_called()
    }

    fn running(&self) -> Result<Vec<agent_domain::entities::Session>, PortError> {
        never_called()
    }

    fn end_running(
        &self,
        _agent_id: AgentId,
        _result: &ExitResult,
        _at: Timestamp,
    ) -> Result<bool, PortError> {
        Ok(true)
    }
}

/// The task store that no test of these handlers reaches.
/// A CLI that still has every session.
struct EverySessionPresent;

impl SessionPresence for EverySessionPresent {
    fn check(&self, _query: &PresenceQuery<'_>) -> Presence {
        Presence::Present
    }
}

struct FakeTasks;

impl TaskStore for FakeTasks {
    fn find_task(&self, _task_id: &str) -> Result<Option<Task>, PortError> {
        never_called()
    }

    fn insert_or_find_task(
        &self,
        _task_id: &str,
        _name: &str,
        _at: Timestamp,
    ) -> Result<Task, PortError> {
        never_called()
    }

    fn insert_numbered_task(&self, _name: &str, _at: Timestamp) -> Result<Task, PortError> {
        never_called()
    }

    fn insert_task_session(&self, _session: &TaskSession) -> Result<(), PortError> {
        never_called()
    }

    fn find_task_session(&self, _id: TaskSessionId) -> Result<Option<TaskSession>, PortError> {
        never_called()
    }

    fn reopenable_task_session(
        &self,
        _agent_id: AgentId,
        _task_id: &str,
    ) -> Result<Option<TaskSession>, PortError> {
        never_called()
    }

    fn task_sessions_of_agent(&self, _agent_id: AgentId) -> Result<Vec<TaskSession>, PortError> {
        never_called()
    }

    fn update_task_session(&self, _session: &TaskSession) -> Result<(), PortError> {
        never_called()
    }

    fn change_task_session(
        &self,
        _id: TaskSessionId,
        _change: &mut dyn FnMut(&mut TaskSession),
    ) -> Result<TaskSession, PortError> {
        never_called()
    }

    fn insert_delivery(&self, _delivery: &TaskDelivery) -> Result<(), PortError> {
        never_called()
    }

    fn set_delivery_session(
        &self,
        _id: TaskDeliveryId,
        _task_session_id: TaskSessionId,
    ) -> Result<(), PortError> {
        never_called()
    }

    fn end_delivery(
        &self,
        _id: TaskDeliveryId,
        _reason: DeliveryEnd,
        _at: Timestamp,
    ) -> Result<bool, PortError> {
        never_called()
    }

    fn open_deliveries(&self) -> Result<Vec<TaskDelivery>, PortError> {
        never_called()
    }
}

/// A start never reaches the terminal here, so no process is recorded.
#[derive(Default)]
struct FakeProcesses;

impl SessionProcessStore for FakeProcesses {
    fn insert_open(
        &self,
        _session_id: SessionId,
        _kind: ProcessKind,
        _process: &SessionProcess,
    ) -> Result<bool, PortError> {
        never_called()
    }

    fn open_for_session(&self, _session_id: SessionId) -> Result<Vec<StoredProcess>, PortError> {
        never_called()
    }

    fn update_command(&self, _id: i64, _process: &SessionProcess) -> Result<(), PortError> {
        never_called()
    }

    fn replace_cli(&self, _id: i64, _process: &SessionProcess) -> Result<(), PortError> {
        never_called()
    }

    fn drop_helper(&self, _id: i64) -> Result<(), PortError> {
        never_called()
    }

    fn mark_helper_limit(&self, _session_id: SessionId) -> Result<(), PortError> {
        never_called()
    }
}

impl ProcessProbe for FakeProcesses {
    fn cli_process_id(&self, _agent_id: AgentId) -> Option<u32> {
        never_called()
    }

    fn read(&self, _pid: u32) -> Result<SessionProcess, ProbeError> {
        never_called()
    }

    fn descendants(&self, _root: u32) -> Vec<u32> {
        never_called()
    }
}

#[derive(Default)]
struct FakeTerminals;

impl TerminalHost for FakeTerminals {
    fn prepare(&self, _request: &PrepareLaunch) -> Result<PreparedLaunch, TerminalHostError> {
        never_called()
    }

    fn validate_arguments(
        &self,
        _prepared: &PreparedLaunch,
        _arguments: &[String],
    ) -> Result<(), TerminalHostError> {
        never_called()
    }

    fn start(&self, _request: &StartTerminal) -> Result<(), TerminalHostError> {
        never_called()
    }

    fn stop(
        &self,
        _agent_id: AgentId,
        _grace: std::time::Duration,
    ) -> Result<(), TerminalHostError> {
        Ok(())
    }
}

#[derive(Default)]
struct FakeAdapters;

impl CliAdapters for FakeAdapters {
    fn for_program(&self, _program: &str) -> Arc<dyn CliAdapter> {
        never_called()
    }

    fn general(&self) -> Arc<dyn CliAdapter> {
        never_called()
    }
}

#[derive(Default)]
struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(1_700_000_000_000)
    }
}

#[derive(Default)]
struct RecordingRecorder;

impl ActionRecorder for RecordingRecorder {
    fn record(&self, _entry: &AgentActionEntry) -> Result<(), PortError> {
        Ok(())
    }
}

/// A gate that blocks nothing: these tests reach the sleep step only up to
/// the status check.
struct OpenSleepGate;

impl SleepGate for OpenSleepGate {
    fn blocking_reason(&self, _agent_id: AgentId) -> Option<String> {
        None
    }

    fn blocking_reason_except_idle(&self, _agent_id: AgentId) -> Option<String> {
        None
    }

    fn begin(&self, _agent_id: AgentId) {}

    fn end(&self, _agent_id: AgentId) {}
}

#[derive(Default)]
/// The fake adapters know no status command, so this never runs.
/// The handler tests do not follow conversations (0055 D2).
struct NoSessionKeys;

impl SessionKeys for NoSessionKeys {
    fn starting(&self, _agent_id: AgentId, _continues: bool) {}

    fn stored(&self, _agent_id: AgentId, _key: String) {}
}

struct NoStatusCommands;

impl agent_application::common::interfaces::StatusCommandRunner for NoStatusCommands {
    fn run(
        &self,
        _run: &agent_application::common::models::StatusRun,
    ) -> agent_application::common::models::StatusRunResult {
        agent_application::common::models::StatusRunResult::CouldNotRun(
            "no status command in these tests".to_owned(),
        )
    }
}

/// A machine where every program is installed.
struct EveryProgramFound;

impl agent_application::common::interfaces::CheckHost for EveryProgramFound {
    fn finds_program(&self, _program: &str, _working_folder: &std::path::Path) -> bool {
        true
    }

    fn check_folder(&self) -> PathBuf {
        PathBuf::from("/")
    }
}

struct FakeFailures;

impl FailureReporter for FakeFailures {
    fn report(&self, _error: &PortError) {
        never_called()
    }

    fn note(&self, _message: &str) {
        never_called()
    }
}

/// The subtree answers the host bridge would give, so these tests exercise
/// the handler's own work: the routing, the events, and the failure mapping.
/// The bridge's stop order and confirmation rules have their own tests.
#[derive(Default)]
struct FakeSubtree {
    stopped: Mutex<Vec<AgentId>>,
    deleted: Mutex<Vec<AgentId>>,
    failure: Mutex<Option<SubtreeResult>>,
}

impl FakeSubtree {
    fn stopping(self, ids: &[AgentId]) -> Self {
        *locked(&self.stopped) = ids.to_vec();
        self
    }

    fn deleting(self, ids: &[AgentId]) -> Self {
        *locked(&self.deleted) = ids.to_vec();
        self
    }

    fn failing(self, result: SubtreeResult) -> Self {
        *locked(&self.failure) = Some(result);
        self
    }
}

impl SubtreeRequests for FakeSubtree {
    fn stop_subtree(&self, _request: &Request, _agent_id: AgentId) -> SubtreeResult {
        if let Some(failure) = &*locked(&self.failure) {
            return failure.clone();
        }
        SubtreeResult::Stopped(locked(&self.stopped).clone())
    }

    fn delete_subtree(
        &self,
        _request: &Request,
        _agent_id: AgentId,
        _worktrees: &DeleteWorktrees,
    ) -> SubtreeResult {
        if let Some(failure) = &*locked(&self.failure) {
            return failure.clone();
        }
        SubtreeResult::Deleted {
            agents: locked(&self.deleted).clone(),
            worktrees: WorktreeOutcome::default(),
        }
    }
}

/// The stores behind the use cases, cloned into every handler that shares
/// them.
struct FakeStores {
    agents: Arc<FakeAgents>,
    agents_trait: Arc<dyn AgentStore>,
    settings: Arc<dyn SettingsStore>,
    additions: Arc<dyn AdditionsStore>,
    sessions: Arc<dyn SessionStore>,
    tasks: Arc<dyn TaskStore>,
    projects: Arc<dyn ProjectStore>,
    terminals: Arc<dyn TerminalHost>,
    adapters: Arc<dyn CliAdapters>,
    clock: Arc<dyn Clock>,
}

fn stores() -> FakeStores {
    let agents = Arc::new(FakeAgents::default());
    FakeStores {
        agents_trait: Arc::clone(&agents) as Arc<dyn AgentStore>,
        agents,
        settings: Arc::new(FakeSettings),
        additions: Arc::new(FakeAdditions),
        sessions: Arc::new(FakeSessions),
        tasks: Arc::new(FakeTasks),
        projects: Arc::new(FakeProjects),
        terminals: Arc::new(FakeTerminals),
        adapters: Arc::new(FakeAdapters),
        clock: Arc::new(FixedClock),
    }
}

fn sleep_handler(
    stores: &FakeStores,
    ender: SessionEnder,
    journal: ActionJournal,
) -> SleepAgentHandler {
    SleepAgentHandler::new(
        Arc::clone(&stores.agents_trait),
        ender,
        journal,
        Arc::new(OpenSleepGate),
    )
}

fn launcher_of(stores: &FakeStores, journal: &ActionJournal) -> SessionLauncher {
    SessionLauncher::new(
        Arc::clone(&stores.agents_trait),
        Arc::clone(&stores.projects),
        Arc::clone(&stores.additions),
        Arc::clone(&stores.sessions),
        LauncherServices {
            terminals: Arc::clone(&stores.terminals),
            adapters: Arc::clone(&stores.adapters),
            clock: Arc::clone(&stores.clock),
            failures: Arc::new(FakeFailures),
            processes: SessionProcessRecorder::new(
                Arc::clone(&stores.sessions),
                Arc::new(FakeProcesses),
                Arc::new(FakeProcesses),
                journal.clone(),
                Arc::new(FakeFailures),
            ),
            status_commands: Arc::new(NoStatusCommands),
            sign_in_timeout: agent_application::common::sign_in_check::SIGN_IN_TIMEOUT,
            session_keys: Arc::new(NoSessionKeys),
            presence: Arc::new(EverySessionPresent),
            briefings: Arc::new(agent_application::common::interfaces::LateBriefings::default()),
            journal: journal.clone(),
            settings: Arc::clone(&stores.settings),
            status_options: StatusOptionsOffer::Unavailable(String::new()),
        },
    )
}

fn continue_handler(
    stores: &FakeStores,
    ender: SessionEnder,
    launcher: SessionLauncher,
    journal: ActionJournal,
) -> ContinueSessionHandler {
    ContinueSessionHandler::new(
        Arc::clone(&stores.agents_trait),
        Arc::clone(&stores.sessions),
        Arc::clone(&stores.adapters),
        Arc::clone(&stores.tasks),
        ender,
        launcher,
        journal,
    )
}

fn current_task_handler(stores: &FakeStores) -> CurrentTaskHandler {
    CurrentTaskHandler::new(Arc::clone(&stores.sessions), Arc::clone(&stores.tasks))
}

#[derive(Default)]
struct MemoryGuide(Mutex<Option<StoredCeoGuide>>);

impl CeoGuideStore for MemoryGuide {
    fn find(&self) -> Result<Option<StoredCeoGuide>, PortError> {
        Ok(locked(&self.0).clone())
    }

    fn save(&self, guide: &StoredCeoGuide) -> Result<(), PortError> {
        *locked(&self.0) = Some(guide.clone());
        Ok(())
    }

    fn delete(&self) -> Result<(), PortError> {
        *locked(&self.0) = None;
        Ok(())
    }
}

struct DroppingOfficeRecorder;

impl OfficeActionRecorder for DroppingOfficeRecorder {
    fn record(&self, _entry: &OfficeActionEntry) -> Result<(), PortError> {
        Ok(())
    }
}

fn guide_service(stores: &FakeStores) -> CeoGuideService {
    CeoGuideService::new(
        Arc::new(MemoryGuide::default()),
        Arc::new(DroppingOfficeRecorder),
        Arc::clone(&stores.clock),
        unreplaced_texts(),
    )
}

fn unreplaced_texts() -> BriefingTextGate {
    BriefingTextGate::new(Arc::new(NoRedaction))
}

fn briefing_handler(stores: &FakeStores) -> GetBriefingHandler {
    GetBriefingHandler::new(Arc::clone(&stores.agents_trait), Arc::new(ChangedBriefing))
}

#[allow(
    clippy::too_many_lines,
    reason = "one struct literal wires every use case of the agent module"
)]
/// Lists one model for every program.
struct OneModel;

impl ModelListRunner for OneModel {
    fn run(
        &self,
        _program: ModelListProgram,
        _variables: &[(String, String)],
    ) -> Result<Vec<ListedModel>, ModelListFailure> {
        Ok(vec![ListedModel {
            name: "m-1".to_owned(),
            label: Some("M One".to_owned()),
            levels: vec!["low".to_owned()],
            default_level: Some("low".to_owned()),
        }])
    }
}

fn model_lists_of(stores: &FakeStores) -> ModelLists {
    ModelLists::new(
        Arc::clone(&stores.agents_trait),
        Arc::clone(&stores.additions),
        Arc::new(OneModel),
        Arc::new(FixedClock),
    )
}

fn cli_check_of(stores: &FakeStores) -> CliCheck {
    CliCheck::new(
        Arc::clone(&stores.adapters),
        Arc::new(NoStatusCommands),
        Arc::new(EveryProgramFound),
        SIGN_IN_TIMEOUT,
    )
}

fn sessions_lister(stores: &FakeStores) -> ListSessionsHandler {
    ListSessionsHandler::new(
        Arc::clone(&stores.agents_trait),
        Arc::clone(&stores.projects),
        Arc::clone(&stores.sessions),
        Arc::clone(&stores.adapters),
        Arc::clone(&stores.tasks),
        Arc::new(NoSessionNames),
    )
}

fn session_renamer(stores: &FakeStores, journal: &ActionJournal) -> RenameSessionHandler {
    RenameSessionHandler::new(
        RenameSessionStores {
            agents: Arc::clone(&stores.agents_trait),
            projects: Arc::clone(&stores.projects),
            sessions: Arc::clone(&stores.sessions),
            tasks: Arc::clone(&stores.tasks),
            names: Arc::new(NoSessionNames),
        },
        Arc::clone(&stores.adapters),
        journal.clone(),
        unreplaced_texts(),
    )
}

#[allow(
    clippy::too_many_lines,
    reason = "one struct literal wires every use case of the agent module"
)]
fn use_cases(stores: &FakeStores) -> AgentUseCases {
    let journal = ActionJournal::new(Arc::new(RecordingRecorder), Arc::clone(&stores.clock));
    let briefings: Arc<dyn Briefings> = Arc::new(ChangedBriefing);
    let ender = SessionEnder::new(
        Arc::clone(&stores.agents_trait),
        Arc::clone(&stores.settings),
        Arc::clone(&stores.sessions),
        Arc::clone(&stores.terminals),
        Arc::clone(&stores.clock),
    );
    let launcher = launcher_of(stores, &journal);
    AgentUseCases {
        create_agent: CreateAgentHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&stores.projects),
            Arc::clone(&stores.additions),
            Arc::clone(&stores.clock),
            Arc::clone(&stores.settings),
            journal.clone(),
            MachineId::generate(),
            unreplaced_texts(),
        ),
        delete_agent: DeleteAgentHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&stores.settings),
            Arc::clone(&stores.terminals),
            journal.clone(),
        ),
        start_agent: StartAgentHandler::new(
            Arc::clone(&stores.agents_trait),
            launcher.clone(),
            journal.clone(),
        ),
        stop_agent: StopAgentHandler::new(
            Arc::clone(&stores.agents_trait),
            ender.clone(),
            journal.clone(),
        ),
        start_new_task: StartNewTaskHandler::new(
            Arc::clone(&stores.agents_trait),
            ender.clone(),
            launcher.clone(),
            journal.clone(),
        ),
        continue_session: continue_handler(
            stores,
            ender.clone(),
            launcher.clone(),
            journal.clone(),
        ),
        resume_agent: ResumeAgentHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&stores.sessions),
            Arc::clone(&stores.adapters),
            launcher,
            journal.clone(),
        ),
        sleep_agent: sleep_handler(stores, ender, journal.clone()),
        set_office_additions: SetOfficeAdditionsHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&stores.additions),
            Arc::clone(&stores.clock),
        ),
        set_task_text: SetTaskTextHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&stores.clock),
            journal.clone(),
        ),
        set_keep_awake: SetKeepAwakeHandler::new(Arc::clone(&stores.agents_trait), journal.clone()),
        set_persona: SetPersonaHandler::new(
            Arc::clone(&stores.agents_trait),
            journal.clone(),
            unreplaced_texts(),
        ),
        set_expert_mode: SetExpertModeHandler::new(
            Arc::clone(&stores.agents_trait),
            journal.clone(),
        ),
        set_system_prompt: SetSystemPromptHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&briefings),
            journal.clone(),
            unreplaced_texts(),
        ),
        restore_system_prompt: RestoreSystemPromptHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&briefings),
            journal.clone(),
            unreplaced_texts(),
        ),
        update_definition: UpdateDefinitionHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&stores.projects),
            journal.clone(),
        ),
        get_office_additions: GetOfficeAdditionsHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&stores.additions),
        ),
        get_briefing: briefing_handler(stores),
        get_system_prompt: GetSystemPromptHandler::new(
            Arc::clone(&stores.agents_trait),
            Arc::clone(&briefings),
            Arc::new(kernel::NoRedaction),
        ),
        ceo_guide: guide_service(stores),
        list_sessions: sessions_lister(stores),
        rename_session: session_renamer(stores, &journal),
        current_task: current_task_handler(stores),
        list_agents: ListAgentsHandler::new(Arc::clone(&stores.agents_trait)),
        create_project: CreateProjectHandler::new(Arc::clone(&stores.projects)),
        rename_project: RenameProjectHandler::new(Arc::clone(&stores.projects)),
        set_project_folder: SetProjectFolderHandler::new(
            Arc::clone(&stores.projects),
            Arc::clone(&stores.agents_trait),
            Arc::new(NoFolders),
            journal.clone(),
        ),
        project_folder_state: ProjectFolderStateHandler::new(
            Arc::clone(&stores.projects),
            Arc::new(NoFolders),
        ),
        delete_project: DeleteProjectHandler::new(Arc::clone(&stores.projects)),
        list_projects: ListProjectsHandler::new(Arc::clone(&stores.projects)),
        cli_check: cli_check_of(stores),
        model_lists: model_lists_of(stores),
        set_setting: SetSettingHandler::new(Arc::clone(&stores.settings)),
        get_settings: GetSettingsHandler::new(Arc::clone(&stores.settings)),
        worktree_info: WorktreeInfoHandler::new(Arc::clone(&stores.projects), None),
        worktree_status: WorktreeStatusHandler::new(Arc::clone(&stores.agents_trait), None),
        file_view: file_view_handler(stores),
    }
}

fn file_view_handler(stores: &FakeStores) -> FileViewHandler {
    FileViewHandler::new(
        Arc::clone(&stores.agents_trait),
        Arc::clone(&stores.projects),
        Arc::clone(&stores.sessions),
        Arc::new(FakeFileView),
    )
}

/// A machine without a folder.
struct NoFolders;

impl FolderCheck for NoFolders {
    fn is_folder(&self, _folder: &std::path::Path) -> bool {
        false
    }
}

/// Lists an empty folder, refuses the path `escape`, and reads nothing else.
struct FakeFileView;

impl FileView for FakeFileView {
    fn list(
        &self,
        root: &std::path::Path,
        path: &RelativePath,
    ) -> Result<FolderListing, FileViewError> {
        if path.name() == Some("escape") {
            return Err(FileViewError::Refused("outside".to_owned()));
        }
        Ok(FolderListing {
            root: root.display().to_string(),
            path: path.to_text(),
            entries: Vec::new(),
            more: 0,
            read_at: Timestamp::from_unix_millis(5),
        })
    }

    fn read(
        &self,
        _: &std::path::Path,
        _: &RelativePath,
        _: bool,
    ) -> Result<FileContent, FileViewError> {
        never_called()
    }

    fn check_contained(&self, _: &std::path::Path, _: &RelativePath) -> Result<(), FileViewError> {
        never_called()
    }

    fn changes(&self, _: &std::path::Path) -> Result<ChangeList, FileViewError> {
        never_called()
    }

    fn diff(&self, _: &std::path::Path, _: &DiffRequest) -> Result<FileDiff, FileViewError> {
        never_called()
    }

    fn history(&self, _: &std::path::Path, _: u32) -> Result<CommitPage, FileViewError> {
        never_called()
    }

    fn commit(&self, _: &std::path::Path, _: &str) -> Result<CommitDetail, FileViewError> {
        Err(FileViewError::Failed("git is not available".to_owned()))
    }

    fn compare(
        &self,
        _: &std::path::Path,
        _: &AgentWorktree,
    ) -> Result<BranchComparison, FileViewError> {
        Ok(BranchComparison::NoCommit {
            read_at: Timestamp::from_unix_millis(5),
        })
    }

    fn compare_diff(
        &self,
        _: &std::path::Path,
        _: &AgentWorktree,
        _: &RelativePath,
        _: bool,
    ) -> Result<FileDiff, FileViewError> {
        Err(FileViewError::Failed("git is not available".to_owned()))
    }
}

/// A briefing that changed after it was given, so the answer shows the text
/// to come and when it comes.
struct ChangedBriefing;

impl Briefings for ChangedBriefing {
    fn view(
        &self,
        _agent_id: AgentId,
        is_running: bool,
        _command: &AgentCommand,
    ) -> Result<BriefingView, agent_application::common::errors::ApplicationError> {
        Ok(BriefingView {
            state: BriefingState::Changed,
            text: "given".to_owned(),
            way: None,
            given_at: None,
            reason: None,
            cut_parts: Vec::new(),
            current_text: Some("current".to_owned()),
            delivery: Some(if is_running {
                ChangeDelivery::NextUpdate
            } else {
                ChangeDelivery::NextStart
            }),
            note: None,
        })
    }

    fn current(
        &self,
        _agent_id: AgentId,
    ) -> Result<agent_domain::services::Briefing, agent_application::common::errors::ApplicationError>
    {
        never_called()
    }

    fn given(
        &self,
        _agent_id: AgentId,
    ) -> Result<
        Option<agent_application::common::models::GivenBriefing>,
        agent_application::common::errors::ApplicationError,
    > {
        never_called()
    }

    fn record_given(
        &self,
        _given: &agent_application::common::models::GivenBriefing,
    ) -> Result<(), agent_application::common::errors::ApplicationError> {
        never_called()
    }

    fn record_failure(&self, _agent_id: AgentId, _reason: String) {
        never_called()
    }

    fn default_system_prompt(
        &self,
        _agent_id: AgentId,
    ) -> Result<Option<String>, agent_application::common::errors::ApplicationError> {
        Ok(Some("Role text.".to_owned()))
    }
}

/// The handlers with the subtree bridge attached, as the host wires them.
fn office(subtree: FakeSubtree) -> (Arc<FakeAgents>, AgentHandlers) {
    let stores = stores();
    let handlers = AgentHandlers::new(use_cases(&stores));
    handlers.with_subtree(Arc::new(subtree) as Arc<dyn SubtreeRequests>);
    (stores.agents, handlers)
}

/// The handlers without a bridge, the 0001 single-agent behavior.
fn single_agent_office() -> (Arc<FakeAgents>, AgentHandlers) {
    let stores = stores();
    let handlers = AgentHandlers::new(use_cases(&stores));
    (stores.agents, handlers)
}

fn request(kind: &str, fields: &Value) -> Request {
    Request {
        id: 1,
        kind: kind.to_owned(),
        fields: fields.as_object().cloned().unwrap_or_default(),
    }
}

fn failure_of(handled: &Handled) -> (&'static str, String) {
    let Response::Failure { code, message, .. } = &handled.response else {
        panic!("expected a failure, got {:?}", handled.response);
    };
    (code.as_str(), message.clone())
}

fn event_jsons(handled: &Handled) -> Vec<Value> {
    handled
        .events
        .iter()
        .map(|event| serde_json::from_str(&event.encode()).expect("event json"))
        .collect()
}

fn agent_id_field(agent_id: AgentId) -> Value {
    json!({ "agent_id": agent_id.as_uuid_text() })
}

#[test]
fn a_delete_with_the_bridge_emits_one_deleted_event_per_agent() {
    let lead = AgentId::generate();
    let member = AgentId::generate();
    let (agents, handlers) = office(FakeSubtree::default().deleting(&[member, lead]));
    agents.insert_archived(lead);

    let handled = handlers.handle(&request("agent.delete", &agent_id_field(lead)));

    assert!(matches!(handled.response, Response::Success { .. }));
    let deleted = event_jsons(&handled);
    assert_eq!(deleted.len(), 2);
    assert_eq!(deleted[0]["type"], "agent.deleted");
    assert_eq!(deleted[0]["agent_id"], member.as_uuid_text());
    assert_eq!(deleted[1]["agent_id"], lead.as_uuid_text());
}

#[test]
fn a_stop_with_the_bridge_emits_one_stopped_event_per_agent() {
    let lead = AgentId::generate();
    let member = AgentId::generate();
    let (_agents, handlers) = office(FakeSubtree::default().stopping(&[member, lead]));

    let handled = handlers.handle(&request(
        "agent.stop",
        &json!({ "agent_id": lead.as_uuid_text(), "include_descendants": true }),
    ));

    assert!(matches!(handled.response, Response::Success { .. }));
    let statuses = event_jsons(&handled);
    assert_eq!(statuses.len(), 2);
    assert_eq!(statuses[0]["type"], "agent.status");
    assert_eq!(statuses[0]["agent_id"], member.as_uuid_text());
    assert_eq!(statuses[0]["status"], "stopped");
    assert_eq!(statuses[1]["agent_id"], lead.as_uuid_text());
}

#[test]
fn a_failed_subtree_action_answers_the_wire_failure_without_events() {
    let lead = AgentId::generate();
    let (agents, handlers) = office(FakeSubtree::default().failing(SubtreeResult::Failed {
        code: wire::ErrorCode::Conflict,
        message: "the agent still has 1 descendant".to_owned(),
    }));
    agents.insert_archived(lead);

    let handled = handlers.handle(&request("agent.delete", &agent_id_field(lead)));

    let (code, message) = failure_of(&handled);
    assert_eq!(code, "conflict");
    assert_eq!(message, "the agent still has 1 descendant");
    assert_eq!(handled.events, []);
}

#[test]
fn a_delete_of_an_active_agent_that_is_not_a_temp_is_refused_as_not_archived() {
    let (agents, handlers) = office(FakeSubtree::default());
    let agent_id = AgentId::generate();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&request("agent.delete", &agent_id_field(agent_id)));

    let Response::Failure { code, fields, .. } = &handled.response else {
        panic!("expected a failure, got {:?}", handled.response);
    };
    assert_eq!(code.as_str(), "refused");
    assert_eq!(fields.as_ref().expect("fields")["reason"], "not_archived");
    assert_eq!(agents.delete_order(), []);
    assert_eq!(handled.events, []);
}

#[test]
fn a_delete_that_the_bridge_finds_active_again_names_the_same_reason_as_the_first_check() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = office(FakeSubtree::default().failing(SubtreeResult::NotArchived(
        "the agent is active; archive it first".to_owned(),
    )));
    agents.insert_archived(agent_id);

    let handled = handlers.handle(&request("agent.delete", &agent_id_field(agent_id)));

    let Response::Failure { code, fields, .. } = &handled.response else {
        panic!("expected a failure, got {:?}", handled.response);
    };
    assert_eq!(code.as_str(), "refused");
    assert_eq!(fields.as_ref().expect("fields")["reason"], "not_archived");
    assert_eq!(handled.events, []);
}

#[test]
fn a_delete_of_a_temp_goes_on_as_before() {
    let (agents, handlers) = single_agent_office();
    let temp_id = AgentId::generate();
    agents.insert_temp(temp_id);

    let handled = handlers.handle(&request("agent.delete", &agent_id_field(temp_id)));

    assert!(matches!(handled.response, Response::Success { .. }));
    assert_eq!(agents.delete_order(), [temp_id]);
}

#[test]
fn a_delete_without_the_bridge_keeps_the_single_agent_behavior() {
    let (agents, handlers) = single_agent_office();
    let agent_id = AgentId::generate();
    agents.insert_archived(agent_id);

    let handled = handlers.handle(&request("agent.delete", &agent_id_field(agent_id)));

    assert!(matches!(handled.response, Response::Success { .. }));
    assert_eq!(agents.delete_order(), [agent_id]);
    let deleted = event_jsons(&handled);
    assert_eq!(deleted.len(), 1);
    assert_eq!(deleted[0]["agent_id"], agent_id.as_uuid_text());
}

#[test]
fn a_stop_without_the_bridge_keeps_the_single_agent_behavior() {
    let (agents, handlers) = single_agent_office();
    let agent_id = AgentId::generate();
    agents.insert_new(agent_id, AgentStatus::Working);

    let handled = handlers.handle(&request("agent.stop", &agent_id_field(agent_id)));

    assert!(matches!(handled.response, Response::Success { .. }));
    assert_eq!(agents.status_of(agent_id), Some(AgentStatus::Stopped));
    let statuses = event_jsons(&handled);
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0]["status"], "stopped");
}

#[test]
fn a_second_bridge_attach_is_refused_and_the_first_stays_in_place() {
    let stores = stores();
    let handlers = AgentHandlers::new(use_cases(&stores));
    let deleted_agent = AgentId::generate();
    stores.agents.insert_archived(deleted_agent);
    let first = Arc::new(FakeSubtree::default().deleting(&[deleted_agent]));
    let second = Arc::new(FakeSubtree::default());

    assert!(handlers.attach_subtree(Arc::clone(&first) as Arc<dyn SubtreeRequests>));
    assert!(!handlers.attach_subtree(Arc::clone(&second) as Arc<dyn SubtreeRequests>));

    // The refused attach changed nothing: the first bridge still answers.
    let handled = handlers.handle(&request("agent.delete", &agent_id_field(deleted_agent)));
    assert!(matches!(handled.response, Response::Success { .. }));
    assert_eq!(*locked(&first.deleted), [deleted_agent]);
    assert_eq!(*locked(&second.deleted), []);
}

#[test]
fn a_cli_check_without_a_command_or_with_an_empty_one_is_refused_as_invalid() {
    let (_agents, handlers) = single_agent_office();

    for fields in [json!({}), json!({ "command": "  " })] {
        let handled = handlers.handle(&request("agent.cli_check", &fields));

        assert_eq!(failure_of(&handled).0, "invalid", "{fields}");
        assert_eq!(handled.events, []);
    }
}

#[test]
fn a_model_list_answers_the_models_and_publishes_nothing() {
    let (_agents, handlers) = single_agent_office();

    let handled = handlers.handle(&request("agent.model_list", &json!({"preset": "codex"})));

    assert_eq!(
        handled.response,
        Response::success(
            1,
            json!({
                "models": [{"name": "m-1", "label": "M One", "levels": ["low"], "default_level": "low"}],
                "read_at": 1_700_000_000_000_i64,
            })
        )
    );
    assert_eq!(handled.events, []);
}

#[test]
fn setting_the_setup_state_publishes_one_setup_event_and_no_other_setting_does() {
    let (_agents, handlers) = single_agent_office();
    let state = r#"{"state": "in_progress", "step": "cli"}"#;

    let setup = handlers.handle(&request(
        "settings.set",
        &json!({ "key": "setup_state", "value": state }),
    ));
    let other = handlers.handle(&request(
        "settings.set",
        &json!({ "key": "quiet_period_ms", "value": "6000" }),
    ));

    let Response::Success { result, .. } = &setup.response else {
        panic!("expected success, got {:?}", setup.response);
    };
    assert_eq!(result["value"], state);
    let events = event_jsons(&setup);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "setup.changed");
    assert_eq!(events[0]["state"], "in_progress");
    assert_eq!(events[0]["step"], "cli");
    assert_eq!(other.events, []);
}

#[test]
fn a_task_text_request_sets_the_task_and_publishes_one_task_event() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&request(
        "agent.task.set",
        &json!({ "agent_id": agent_id.as_uuid_text(), "text": "Review PR 12" }),
    ));

    let Response::Success { result, .. } = &handled.response else {
        panic!("expected success, got {:?}", handled.response);
    };
    assert_eq!(result["task"]["text"], "Review PR 12");
    assert_eq!(result["task"]["source"], "user");
    let events = event_jsons(&handled);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "agent.task");
    assert_eq!(events[0]["agent_id"], agent_id.as_uuid_text());
    assert_eq!(events[0]["task"]["text"], "Review PR 12");
    assert_eq!(events[0].get("status"), None);
    assert_eq!(events[0].get("last_line"), None);
}

#[test]
fn a_start_that_changes_the_task_text_publishes_a_task_event_after_the_status_event() {
    let agent_id = AgentId::generate();
    let (agents, _handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Starting);
    let mut agent = locked(&agents.agents)[0].clone();
    let started_at = Timestamp::from_unix_millis(5);
    agent.task =
        TaskText::from_input("Fix login", started_at, TaskSource::Directive).expect("task");
    let session = agent_domain::entities::Session::begin(
        SessionId::generate(),
        agent_id,
        None,
        None,
        agent_domain::value_objects::OfficeAdditions::default(),
        started_at,
    );

    let success = started_session_with_task(StartOutcome {
        agent,
        session,
        failure: None,
        sign_in_note: None,
        named_at_start: false,
        briefing_to_queue: None,
    });

    let events: Vec<Value> = success
        .events
        .iter()
        .map(|event| serde_json::from_str(&event.encode()).expect("event json"))
        .collect();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0]["type"], "agent.status");
    assert_eq!(events[1]["type"], "agent.task");
    assert_eq!(events[1]["agent_id"], agent_id.as_uuid_text());
    assert_eq!(events[1]["task"]["text"], "Fix login");
}

fn event_types_of_a_continue(task_session_id: Option<TaskSessionId>) -> Vec<String> {
    let agent_id = AgentId::generate();
    let (agents, _handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Starting);
    let agent = locked(&agents.agents)[0].clone();
    let mut session = agent_domain::entities::Session::begin(
        SessionId::generate(),
        agent_id,
        None,
        None,
        agent_domain::value_objects::OfficeAdditions::default(),
        Timestamp::from_unix_millis(5),
    );
    session.task_session_id = task_session_id;

    let success = continued_session(StartOutcome {
        agent,
        session,
        failure: None,
        sign_in_note: None,
        named_at_start: false,
        briefing_to_queue: None,
    });

    success
        .events
        .iter()
        .map(|event| {
            let json: Value = serde_json::from_str(&event.encode()).expect("event json");
            json["type"].as_str().expect("type").to_owned()
        })
        .collect()
}

#[test]
fn a_continue_of_a_task_session_publishes_its_task_text() {
    assert_eq!(
        event_types_of_a_continue(Some(TaskSessionId::generate())),
        ["agent.status", "agent.task"]
    );
}

#[test]
fn a_plain_continue_keeps_the_task_text_and_publishes_no_task_event() {
    assert_eq!(event_types_of_a_continue(None), ["agent.status"]);
}

#[test]
fn a_task_text_past_the_limit_is_invalid_and_names_the_limit() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&request(
        "agent.task.set",
        &json!({ "agent_id": agent_id.as_uuid_text(), "text": "x".repeat(8193) }),
    ));

    assert_eq!(
        failure_of(&handled),
        (
            "invalid",
            "a task text has at most 8,192 characters".to_owned()
        )
    );
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_task_text_request_without_text_names_the_field() {
    let (_agents, handlers) = single_agent_office();

    let handled = handlers.handle(&request(
        "agent.task.set",
        &json!({ "agent_id": AgentId::generate().as_uuid_text() }),
    ));

    assert_eq!(
        failure_of(&handled),
        ("invalid", "text is required".to_owned())
    );
}

fn update_request(agent_id: AgentId, changes: &Value) -> Request {
    let mut fields = agent_id_field(agent_id);
    fields
        .as_object_mut()
        .expect("fields")
        .extend(changes.as_object().expect("changes").clone());
    request("agent.update", &fields)
}

fn failing_fields(handled: &Handled) -> Value {
    let Response::Failure { fields, .. } = &handled.response else {
        panic!("expected a failure, got {:?}", handled.response);
    };
    fields.clone().expect("fields")
}

#[test]
fn an_update_answers_the_agent_and_publishes_a_definition_event_without_last_line() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Working);

    let handled = handlers.handle(&update_request(agent_id, &json!({ "name": "Grace" })));

    let Response::Success { result, .. } = &handled.response else {
        panic!("expected success, got {:?}", handled.response);
    };
    assert_eq!(result["id"], agent_id.as_uuid_text());
    assert_eq!(result["name"], "Grace");
    assert_eq!(result["status"], "working");
    let events = event_jsons(&handled);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "agent.definition.changed");
    assert_eq!(events[0]["agent"]["name"], "Grace");
    assert_eq!(events[0]["agent"]["status"], "working");
    assert_eq!(events[0]["agent"].get("last_line"), None);
}

#[test]
fn an_update_with_only_stored_values_answers_the_agent_and_publishes_nothing() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&update_request(
        agent_id,
        &json!({ "name": "Ana", "command": "claude" }),
    ));

    assert!(matches!(handled.response, Response::Success { .. }));
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn an_update_that_breaks_a_rule_is_invalid_and_names_the_field_and_rule() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&update_request(
        agent_id,
        &json!({ "name": " ", "working_folder": "relative/path" }),
    ));

    assert_eq!(failure_of(&handled).0, "invalid");
    let fields = failing_fields(&handled);
    assert_eq!(fields[0]["field"], "name");
    assert_eq!(fields[0]["rule"], "empty");
    assert_eq!(fields[1]["field"], "working_folder");
    assert_eq!(fields[1]["rule"], "relative");
    assert!(fields[0]["message"].is_string());
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn an_update_to_a_project_that_does_not_exist_is_invalid_on_the_project() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&update_request(
        agent_id,
        &json!({ "project_id": ProjectId::generate().to_string() }),
    ));

    assert_eq!(failure_of(&handled).0, "invalid");
    assert_eq!(failing_fields(&handled)[0]["field"], "project_id");
    assert_eq!(failing_fields(&handled)[0]["rule"], "unknown_project");
}

#[test]
fn a_null_project_clears_it_unless_the_agent_would_be_left_without_a_place() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let without_place = handlers.handle(&update_request(agent_id, &json!({ "project_id": null })));
    let with_folder = handlers.handle(&update_request(
        agent_id,
        &json!({ "project_id": null, "working_folder": std::env::temp_dir() }),
    ));

    assert_eq!(failure_of(&without_place).0, "invalid");
    assert_eq!(
        failing_fields(&without_place)[0]["rule"],
        "no_folder_or_project"
    );
    let Response::Success { result, .. } = &with_folder.response else {
        panic!("expected success, got {:?}", with_folder.response);
    };
    assert_eq!(result["project_id"], Value::Null);
}

#[test]
fn an_empty_working_folder_clears_the_folder_and_keeps_the_project() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_with_folder_and_project(agent_id);

    let handled = handlers.handle(&update_request(agent_id, &json!({ "working_folder": "" })));

    let Response::Success { result, .. } = &handled.response else {
        panic!("expected success, got {:?}", handled.response);
    };
    assert_eq!(result["working_folder"], Value::Null);
    assert!(result["project_id"].is_string());
}

#[test]
fn an_update_of_a_locked_field_is_refused_with_the_locked_rule() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::WaitingForInput);

    let handled = handlers.handle(&update_request(agent_id, &json!({ "command": "codex" })));

    assert_eq!(failure_of(&handled).0, "refused");
    assert_eq!(failing_fields(&handled)[0]["field"], "command");
    assert_eq!(failing_fields(&handled)[0]["rule"], "locked");
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_stale_expected_name_is_a_conflict_with_the_current_name_and_changes_nothing() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let stale = handlers.handle(&update_request(
        agent_id,
        &json!({ "name": "Grace", "expected_name": "Bo" }),
    ));
    let current = handlers.handle(&update_request(
        agent_id,
        &json!({ "name": "Grace", "expected_name": "Ana" }),
    ));

    assert_eq!(
        failure_of(&stale),
        ("conflict", "the agent is now named Ana".to_owned())
    );
    assert_eq!(stale.events.len(), 0);
    let Response::Success { result, .. } = &current.response else {
        panic!("expected success, got {:?}", current.response);
    };
    assert_eq!(result["name"], "Grace");
}

#[test]
fn an_expected_name_that_is_not_text_is_invalid() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&update_request(
        agent_id,
        &json!({ "name": "Grace", "expected_name": 7 }),
    ));

    assert_eq!(
        failure_of(&handled),
        ("invalid", "expected_name must be text".to_owned())
    );
}

#[test]
fn an_update_of_an_unknown_agent_is_not_found() {
    let (_agents, handlers) = single_agent_office();

    let handled = handlers.handle(&update_request(
        AgentId::generate(),
        &json!({ "name": "Grace" }),
    ));

    assert_eq!(failure_of(&handled).0, "not_found");
}

#[test]
fn an_update_that_names_no_field_or_a_wrong_type_is_invalid() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let empty = handlers.handle(&update_request(agent_id, &json!({})));
    let wrong_type = handlers.handle(&update_request(agent_id, &json!({ "project_id": 7 })));
    let unknown_field = handlers.handle(&update_request(agent_id, &json!({ "task": "x" })));

    assert_eq!(failure_of(&empty).0, "invalid");
    assert_eq!(
        failure_of(&wrong_type),
        ("invalid", "project_id must be text or null".to_owned())
    );
    assert_eq!(
        failure_of(&unknown_field),
        ("invalid", "task is not a field of agent.update".to_owned())
    );
}

#[test]
fn a_resume_request_with_another_field_is_refused_by_name() {
    let (_agents, handlers) = single_agent_office();

    let handled = handlers.handle(&request(
        "agent.resume",
        &json!({ "agent_id": AgentId::generate().as_uuid_text(), "session_id": "x" }),
    ));

    assert_eq!(
        failure_of(&handled),
        (
            "invalid",
            "session_id is not a field of agent.resume".to_owned()
        )
    );
}

#[test]
fn a_rename_without_a_name_field_or_with_another_field_is_refused_by_name() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);
    let agent_id = agent_id.as_uuid_text();

    for (body, reason) in [
        (json!({ "agent_id": agent_id }), "name is required"),
        (
            json!({ "agent_id": agent_id, "name": 7 }),
            "name must be text",
        ),
        (
            json!({ "agent_id": agent_id, "name": "A", "session_id": "x" }),
            "session_id is not a field of session.rename",
        ),
        (
            json!({ "agent_id": agent_id, "name": null }),
            "the agent has no session yet",
        ),
    ] {
        let handled = handlers.handle(&request("session.rename", &body));

        assert_eq!(failure_of(&handled), ("invalid", reason.to_owned()));
    }
}

#[test]
fn a_resume_of_an_agent_that_is_not_interrupted_is_a_conflict_without_events() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&request(
        "agent.resume",
        &json!({ "agent_id": agent_id.as_uuid_text() }),
    ));

    assert_eq!(
        failure_of(&handled),
        ("conflict", "the agent is no longer interrupted".to_owned())
    );
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_resume_of_an_unknown_agent_is_not_found() {
    let (_agents, handlers) = single_agent_office();

    let handled = handlers.handle(&request(
        "agent.resume",
        &json!({ "agent_id": AgentId::generate().as_uuid_text() }),
    ));

    assert_eq!(failure_of(&handled).0, "not_found");
}

#[test]
fn a_wake_request_with_another_field_is_refused_by_name() {
    let (_agents, handlers) = single_agent_office();

    let handled = handlers.handle(&request(
        "agent.wake",
        &json!({ "agent_id": AgentId::generate().as_uuid_text(), "after_session": "x" }),
    ));

    assert_eq!(
        failure_of(&handled),
        (
            "invalid",
            "after_session is not a field of agent.wake".to_owned()
        )
    );
}

#[test]
fn a_wake_of_an_agent_that_is_not_asleep_is_a_conflict_without_events() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Interrupted);

    let handled = handlers.handle(&request(
        "agent.wake",
        &json!({ "agent_id": agent_id.as_uuid_text() }),
    ));

    assert_eq!(
        failure_of(&handled),
        ("conflict", "the agent is no longer asleep".to_owned())
    );
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_sleep_request_needs_the_idle_minutes_and_refuses_other_fields() {
    let (_agents, handlers) = single_agent_office();
    let agent_id = AgentId::generate().as_uuid_text();

    let missing = handlers.handle(&request("agent.sleep", &json!({ "agent_id": agent_id })));
    let other = handlers.handle(&request(
        "agent.sleep",
        &json!({ "agent_id": agent_id, "idle_minutes": 30, "force": true }),
    ));

    assert_eq!(
        failure_of(&missing),
        ("invalid", "idle_minutes is required".to_owned())
    );
    assert_eq!(
        failure_of(&other),
        ("invalid", "force is not a field of agent.sleep".to_owned())
    );
}

#[test]
fn a_sleep_of_an_agent_that_is_not_waiting_is_a_conflict_without_events() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Working);

    let handled = handlers.handle(&request(
        "agent.sleep",
        &json!({ "agent_id": agent_id.as_uuid_text(), "idle_minutes": 30 }),
    ));

    assert_eq!(failure_of(&handled).0, "conflict");
    assert_eq!(handled.events.len(), 0);
}

/// An absolute folder on every platform; nothing is created there.
fn work_folder() -> std::path::PathBuf {
    std::env::temp_dir().join("work")
}

fn agent_in_work_folder(agents: &FakeAgents) -> AgentId {
    let agent = Agent::new(
        AgentId::generate(),
        DisplayName::parse("agent name", "Ana").expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(work_folder()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(0),
    )
    .expect("agent");
    let agent_id = agent.id;
    agents.insert(&agent).expect("insert");
    agent_id
}

#[test]
fn a_files_request_answers_with_the_contract_fields_and_publishes_nothing() {
    let (agents, handlers) = single_agent_office();
    let agent_id = agent_in_work_folder(&agents);

    let handled = handlers.handle(&request(
        "agent.files.list",
        &json!({"agent_id": agent_id.as_uuid_text(), "path": "src"}),
    ));

    let Response::Success { result, .. } = &handled.response else {
        panic!("expected success, got {:?}", handled.response);
    };
    assert_eq!(result["root"], work_folder().display().to_string());
    assert_eq!(result["path"], "src");
    assert_eq!(result["entries"], json!([]));
    assert_eq!(result["read_at"], 5);
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_files_request_names_the_field_at_fault() {
    let (agents, handlers) = single_agent_office();
    let agent_id = agent_in_work_folder(&agents);
    let id = agent_id.as_uuid_text();

    let cases = [
        (
            "agent.files.read",
            json!({"agent_id": id}),
            "path is required",
        ),
        (
            "agent.files.read",
            json!({"agent_id": id, "path": "a", "reveal": "yes"}),
            "reveal must be true or false",
        ),
        (
            "agent.files.history",
            json!({"agent_id": id, "skip": -1}),
            "skip must be a whole number of at least 0",
        ),
        (
            "agent.files.commit",
            json!({"agent_id": id}),
            "commit is required",
        ),
        (
            "agent.files.list",
            json!({"agent_id": id, "path": "a/../b"}),
            "path must not have a . or .. part",
        ),
    ];

    for (kind, fields, message) in cases {
        let (code, text) = failure_of(&handlers.handle(&request(kind, &fields)));
        assert_eq!((code, text.as_str()), ("invalid", message), "{kind}");
    }
}

#[test]
fn a_files_request_maps_the_failures_to_the_contract_codes() {
    let (agents, handlers) = single_agent_office();
    let agent_id = agent_in_work_folder(&agents);
    let id = agent_id.as_uuid_text();

    let unknown = handlers.handle(&request(
        "agent.files.list",
        &json!({"agent_id": AgentId::generate().as_uuid_text(), "path": ""}),
    ));
    let refused = handlers.handle(&request(
        "agent.files.list",
        &json!({"agent_id": id, "path": "escape"}),
    ));
    let internal = handlers.handle(&request(
        "agent.files.commit",
        &json!({"agent_id": id, "commit": "a".repeat(40)}),
    ));

    assert_eq!(failure_of(&unknown).0, "not_found");
    assert_eq!(failure_of(&refused).0, "refused");
    assert_eq!(
        failure_of(&internal),
        ("internal", "git is not available".to_owned())
    );
}

fn temp_create_fields(name: &str) -> Value {
    json!({
        "name": name,
        "command": "claude",
        "working_folder": std::env::temp_dir().to_string_lossy(),
        "temp": true,
        "objective": "fix the failing build",
    })
}

#[test]
fn a_user_create_with_temp_answers_the_mark_with_the_user_as_creator() {
    let (agents, handlers) = single_agent_office();

    let handled = handlers.handle(&request("agent.create", &temp_create_fields("Ana")));

    let Response::Success { result, .. } = &handled.response else {
        panic!("expected success, got {:?}", handled.response);
    };
    let result: Value = serde_json::from_str(&result.to_string()).expect("json");
    assert_eq!(
        result["temp"],
        json!({"objective": "fix the failing build", "creator": "user", "creator_label": null, "creator_maker": null})
    );
    assert_eq!(locked(&agents.agents).len(), 1);
}

#[test]
fn a_create_past_the_temp_cap_is_refused_with_the_cap_in_the_text() {
    let (agents, handlers) = single_agent_office();
    for number in 0..8 {
        let handled = handlers.handle(&request(
            "agent.create",
            &temp_create_fields(&format!("Temp {number}")),
        ));
        assert!(matches!(handled.response, Response::Success { .. }));
    }

    let handled = handlers.handle(&request("agent.create", &temp_create_fields("Temp 8")));

    assert_eq!(
        failure_of(&handled),
        (
            "refused",
            "the temp cap is 8; end a temp or raise the cap".to_owned()
        )
    );
    assert_eq!(locked(&agents.agents).len(), 8);
}

/// Keeps the seed of the last role create and refuses it, so a test reads
/// what the handler passed on.
#[derive(Default)]
struct SeedCapture {
    seed: Mutex<Option<RoleSeed>>,
}

impl RoleRequests for SeedCapture {
    fn create_role_agent(
        &self,
        seed: &RoleSeed,
        _kind: &str,
        _parent_agent_id: Option<String>,
        _team_id: Option<String>,
    ) -> RoleResult {
        *locked(&self.seed) = Some(seed.clone());
        RoleResult::failed(wire::ErrorCode::Refused, "captured".to_owned())
    }
}

#[test]
fn a_temp_with_a_role_reaches_the_role_port_with_its_objective_and_creator() {
    let (_agents, handlers) = single_agent_office();
    let capture = Arc::new(SeedCapture::default());
    handlers.with_roles(Arc::clone(&capture) as Arc<dyn RoleRequests>);
    let mut fields = temp_create_fields("Ana");
    fields["role"] = json!({"kind": "member"});
    let caller = AgentId::generate();
    let _scope = ActorScope::enter(Actor::Agent(caller));

    let handled = handlers.handle(&request("agent.create", &fields));

    assert_eq!(failure_of(&handled).0, "refused");
    let seed = locked(&capture.seed).clone().expect("the port was asked");
    assert_eq!(
        seed.temp,
        Some(NewTemp {
            objective: "fix the failing build".to_owned(),
            creator: Actor::Agent(caller),
            creator_label: None,
            creator_maker: None,
            name_base: None,
        })
    );
}

fn agent_with_worktree(agents: &FakeAgents) -> AgentId {
    let mut agent = Agent::new(
        AgentId::generate(),
        DisplayName::parse("agent name", "Ana").expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(work_folder()),
        None,
        MachineId::generate(),
        Timestamp::from_unix_millis(0),
    )
    .expect("agent");
    agent.worktree = Some(AgentWorktree {
        repository: std::env::temp_dir().join("repo"),
        base: "main".to_owned(),
        branch: "office-harness/ana".to_owned(),
        folder: work_folder(),
    });
    let agent_id = agent.id;
    agents.insert(&agent).expect("insert");
    agent_id
}

#[test]
fn a_comparison_answers_its_state_and_publishes_nothing() {
    let (agents, handlers) = single_agent_office();
    let agent_id = agent_with_worktree(&agents);

    let handled = handlers.handle(&request(
        "agent.files.compare",
        &json!({"agent_id": agent_id.as_uuid_text()}),
    ));

    let Response::Success { result, .. } = &handled.response else {
        panic!("expected success, got {:?}", handled.response);
    };
    assert_eq!(result, &json!({"state": "no_commit", "read_at": 5}));
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_comparison_diff_maps_the_view_failure_and_publishes_nothing() {
    let (agents, handlers) = single_agent_office();
    let agent_id = agent_with_worktree(&agents);

    let handled = handlers.handle(&request(
        "agent.files.compare_diff",
        &json!({"agent_id": agent_id.as_uuid_text(), "path": "a.txt", "reveal": true}),
    ));

    assert_eq!(
        failure_of(&handled),
        ("internal", "git is not available".to_owned())
    );
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_comparison_request_maps_its_refusals_to_the_contract_codes() {
    let (agents, handlers) = single_agent_office();
    let without_worktree = agent_in_work_folder(&agents).as_uuid_text();
    let with_worktree = agent_with_worktree(&agents).as_uuid_text();
    let unknown = AgentId::generate().as_uuid_text();

    let cases = [
        (
            "agent.files.compare",
            json!({"agent_id": unknown}),
            "not_found",
        ),
        (
            "agent.files.compare_diff",
            json!({"agent_id": unknown, "path": "a"}),
            "not_found",
        ),
        (
            "agent.files.compare",
            json!({"agent_id": without_worktree}),
            "invalid",
        ),
        (
            "agent.files.compare_diff",
            json!({"agent_id": without_worktree, "path": "a"}),
            "invalid",
        ),
        (
            "agent.files.compare_diff",
            json!({"agent_id": with_worktree}),
            "invalid",
        ),
        (
            "agent.files.compare_diff",
            json!({"agent_id": with_worktree, "path": 7}),
            "invalid",
        ),
        (
            "agent.files.compare_diff",
            json!({"agent_id": with_worktree, "path": "../x"}),
            "invalid",
        ),
    ];

    for (kind, fields, code) in cases {
        let handled = handlers.handle(&request(kind, &fields));
        assert_eq!(failure_of(&handled).0, code, "{kind} {fields}");
        assert_eq!(handled.events.len(), 0);
    }
    let (_, text) = failure_of(&handlers.handle(&request(
        "agent.files.compare",
        &json!({"agent_id": without_worktree}),
    )));
    assert_eq!(text, "this agent has no own worktree");
}

#[test]
fn a_briefing_request_answers_the_section_by_the_status_of_the_agent_and_sends_no_event() {
    let running = AgentId::generate();
    let stopped = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(running, AgentStatus::Working);
    agents.insert_new(stopped, AgentStatus::Stopped);

    let working = handlers.handle(&request("agent.briefing.get", &agent_id_field(running)));
    let idle = handlers.handle(&request("agent.briefing.get", &agent_id_field(stopped)));

    let (
        Response::Success {
            result: working_view,
            ..
        },
        Response::Success {
            result: idle_view, ..
        },
    ) = (&working.response, &idle.response)
    else {
        panic!("expected two answers, got {working:?} and {idle:?}");
    };
    assert_eq!(working_view["state"], "changed");
    assert_eq!(working_view["current_text"], "current");
    assert_eq!(working_view["delivery"], "next_update");
    assert_eq!(idle_view["delivery"], "next_start");
    assert!(working.events.is_empty() && idle.events.is_empty());
}

#[test]
fn a_briefing_request_for_an_unknown_agent_is_not_found_and_without_an_id_is_invalid() {
    let (_agents, handlers) = single_agent_office();

    let unknown = handlers.handle(&request(
        "agent.briefing.get",
        &agent_id_field(AgentId::generate()),
    ));
    let missing = handlers.handle(&request("agent.briefing.get", &json!({})));

    assert_eq!(failure_of(&unknown).0, "not_found");
    assert_eq!(failure_of(&missing).0, "invalid");
}

#[test]
fn a_continue_only_wake_request_is_read_and_refuses_a_conflict_of_the_agent_module() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Interrupted);

    let handled = handlers.handle(&request(
        "agent.wake",
        &json!({
            "agent_id": agent_id.as_uuid_text(),
            "continue_only": true,
            "detail": "a directive from the sender",
        }),
    ));

    assert_eq!(
        failure_of(&handled),
        ("conflict", "the agent is no longer asleep".to_owned())
    );
}

#[test]
fn a_normal_wake_request_reads_the_detail_and_refuses_a_conflict_of_the_agent_module() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Interrupted);

    let handled = handlers.handle(&request(
        "agent.wake",
        &json!({
            "agent_id": agent_id.as_uuid_text(),
            "detail": "a directive from the sender",
        }),
    ));

    assert_eq!(
        failure_of(&handled),
        ("conflict", "the agent is no longer asleep".to_owned())
    );
}

#[test]
fn a_wake_request_with_a_continue_only_that_is_not_a_boolean_is_invalid() {
    let (_agents, handlers) = single_agent_office();

    let handled = handlers.handle(&request(
        "agent.wake",
        &json!({ "agent_id": AgentId::generate().as_uuid_text(), "continue_only": "yes" }),
    ));

    assert_eq!(failure_of(&handled).0, "invalid");
}

fn result_of(handled: &Handled) -> &Value {
    let Response::Success { result, .. } = &handled.response else {
        panic!("expected success, got {:?}", handled.response);
    };
    result
}

#[test]
fn the_system_prompt_of_an_agent_with_no_custom_text_is_the_default_of_its_role() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let handled = handlers.handle(&request(
        "agent.system_prompt.get",
        &agent_id_field(agent_id),
    ));

    assert_eq!(
        result_of(&handled),
        &json!({
            "agent_id": agent_id.as_uuid_text(),
            "text": "Role text.",
            "source": "default",
            "length": 10,
            "max_length": 4_000,
            "is_expert_mode": false,
            "can_restore": false,
        })
    );
    assert_eq!(handled.events.len(), 0);
}

#[test]
fn a_save_with_expert_mode_on_answers_the_custom_text_and_sends_one_event() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);
    let _ = handlers.handle(&request(
        "agent.expert_mode.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "is_on": true}),
    ));

    let saved = handlers.handle(&request(
        "agent.system_prompt.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "text": "Mine.\r\nTwo."}),
    ));

    let answer = result_of(&saved);
    assert_eq!(answer["text"], "Mine.\nTwo.");
    assert_eq!(answer["source"], "custom");
    assert_eq!(answer["length"], 10);
    // Expert mode off keeps the text and the restore.
    let off = handlers.handle(&request(
        "agent.expert_mode.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "is_on": false}),
    ));
    assert_eq!(result_of(&off)["can_restore"], true);
    assert_eq!(result_of(&off)["is_expert_mode"], false);
    let events = event_jsons(&saved);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "agent.system_prompt.changed");
    assert_eq!(events[0]["agent_id"], agent_id.as_uuid_text());
    assert_eq!(events[0].as_object().expect("object").len(), 2);
}

#[test]
fn a_save_with_expert_mode_off_is_refused_with_the_reason_and_sends_no_event() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);

    let refused = handlers.handle(&request(
        "agent.system_prompt.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "text": "Mine."}),
    ));

    assert_eq!(
        failure_of(&refused),
        ("refused", "Expert mode is off for this agent".to_owned())
    );
    assert_eq!(refused.events.len(), 0);
}

#[test]
fn an_invalid_text_is_invalid_with_the_rule_named_and_sends_no_event() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);
    let _ = handlers.handle(&request(
        "agent.expert_mode.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "is_on": true}),
    ));
    let cases = [
        ("a".repeat(4_001), "at most 4,000 characters"),
        ("bell\u{7}".to_owned(), "no other control character"),
        ("  ".to_owned(), "must not be blank"),
    ];

    for (text, rule) in cases {
        let handled = handlers.handle(&request(
            "agent.system_prompt.set",
            &json!({"agent_id": agent_id.as_uuid_text(), "text": text}),
        ));

        let (code, message) = failure_of(&handled);
        assert_eq!(code, "invalid");
        assert!(message.contains(rule), "{message}");
        assert_eq!(handled.events.len(), 0);
    }
}

#[test]
fn a_restore_clears_the_custom_text_and_a_second_restore_sends_no_event() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);
    let _ = handlers.handle(&request(
        "agent.expert_mode.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "is_on": true}),
    ));
    let _ = handlers.handle(&request(
        "agent.system_prompt.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "text": "Mine."}),
    ));

    let first = handlers.handle(&request(
        "agent.system_prompt.restore",
        &agent_id_field(agent_id),
    ));
    let second = handlers.handle(&request(
        "agent.system_prompt.restore",
        &agent_id_field(agent_id),
    ));

    assert_eq!(result_of(&first)["source"], "default");
    assert_eq!(result_of(&first)["text"], "Role text.");
    assert_eq!(event_jsons(&first).len(), 1);
    assert_eq!(second.events.len(), 0);
}

#[test]
fn turning_expert_mode_on_twice_sends_one_event() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_new(agent_id, AgentStatus::Stopped);
    let on = json!({"agent_id": agent_id.as_uuid_text(), "is_on": true});

    let first = handlers.handle(&request("agent.expert_mode.set", &on));
    let second = handlers.handle(&request("agent.expert_mode.set", &on));

    assert_eq!(result_of(&first)["is_expert_mode"], true);
    assert_eq!(event_jsons(&first).len(), 1);
    assert_eq!(second.events.len(), 0);
}

#[test]
fn the_system_prompt_requests_refuse_an_unknown_agent_a_bad_id_and_a_field_they_do_not_take() {
    let (_agents, handlers) = single_agent_office();
    let unknown = AgentId::generate().as_uuid_text();
    let cases = [
        (
            "agent.system_prompt.get",
            json!({"agent_id": unknown}),
            "not_found",
        ),
        (
            "agent.system_prompt.set",
            json!({"agent_id": unknown, "text": "Mine."}),
            "not_found",
        ),
        (
            "agent.system_prompt.restore",
            json!({"agent_id": unknown}),
            "not_found",
        ),
        (
            "agent.expert_mode.set",
            json!({"agent_id": unknown, "is_on": true}),
            "not_found",
        ),
        (
            "agent.system_prompt.get",
            json!({"agent_id": "not-an-id"}),
            "invalid",
        ),
        ("agent.system_prompt.get", json!({}), "invalid"),
        (
            "agent.system_prompt.get",
            json!({"agent_id": unknown, "text": "x"}),
            "invalid",
        ),
        (
            "agent.system_prompt.set",
            json!({"agent_id": unknown, "text": "x", "is_expert_mode": true}),
            "invalid",
        ),
        (
            "agent.system_prompt.set",
            json!({"agent_id": unknown}),
            "invalid",
        ),
        (
            "agent.expert_mode.set",
            json!({"agent_id": unknown}),
            "invalid",
        ),
        (
            "agent.expert_mode.set",
            json!({"agent_id": unknown, "is_on": "yes"}),
            "invalid",
        ),
    ];

    for (kind, fields, code) in cases {
        let handled = handlers.handle(&request(kind, &fields));
        assert_eq!(failure_of(&handled).0, code, "{kind} {fields}");
        assert_eq!(handled.events.len(), 0);
    }
}

#[test]
fn an_archived_agent_refuses_a_change_and_still_answers_a_read() {
    let agent_id = AgentId::generate();
    let (agents, handlers) = single_agent_office();
    agents.insert_archived(agent_id);

    let read = handlers.handle(&request(
        "agent.system_prompt.get",
        &agent_id_field(agent_id),
    ));
    let switch = handlers.handle(&request(
        "agent.expert_mode.set",
        &json!({"agent_id": agent_id.as_uuid_text(), "is_on": true}),
    ));

    assert_eq!(result_of(&read)["source"], "default");
    assert_eq!(failure_of(&switch).0, "refused");
}

#[test]
fn the_guide_requests_read_save_and_reset_the_guide_of_the_office() {
    let (_, handlers) = single_agent_office();

    let first = handlers.handle(&request("ceo_guide.get", &json!({})));
    assert_eq!(result_of(&first)["source"], "default");
    assert_eq!(result_of(&first)["has_newer_default"], false);
    assert_eq!(result_of(&first)["saved_at"], Value::Null);

    let saved = handlers.handle(&request(
        "ceo_guide.save",
        &json!({ "text": "Mine\r\nOnly" }),
    ));
    assert_eq!(result_of(&saved)["source"], "custom");
    assert_eq!(result_of(&saved)["text"], "Mine\nOnly");
    assert_eq!(result_of(&saved)["length"], 9);
    assert_eq!(result_of(&saved)["default_text"], result_of(&first)["text"]);

    let reset = handlers.handle(&request("ceo_guide.reset", &json!({})));
    assert_eq!(result_of(&reset)["source"], "default");
    assert_eq!(result_of(&reset)["text"], result_of(&first)["text"]);
}

#[test]
fn a_refused_guide_save_names_the_rule_and_keeps_the_guide() {
    let (_, handlers) = single_agent_office();
    let saved = handlers.handle(&request("ceo_guide.save", &json!({ "text": "Mine" })));
    assert!(matches!(saved.response, Response::Success { .. }));

    for text in ["   ", "bell\u{7}"] {
        let handled = handlers.handle(&request("ceo_guide.save", &json!({ "text": text })));
        assert_eq!(failure_of(&handled).0, "invalid", "{text:?}");
    }
    let (_, message) = failure_of(&handlers.handle(&request(
        "ceo_guide.save",
        &json!({ "text": "a".repeat(4_001) }),
    )));
    assert_eq!(message, "A guide has at most 4,000 characters");

    let kept = handlers.handle(&request("ceo_guide.get", &json!({})));
    assert_eq!(result_of(&kept)["text"], "Mine");
}

#[test]
fn the_guide_requests_refuse_a_field_they_do_not_take() {
    let (_, handlers) = single_agent_office();

    for (kind, fields) in [
        ("ceo_guide.get", json!({ "text": "x" })),
        ("ceo_guide.reset", json!({ "force": true })),
        ("ceo_guide.save", json!({ "text": "x", "force": true })),
        ("ceo_guide.save", json!({})),
    ] {
        let handled = handlers.handle(&request(kind, &fields));

        assert_eq!(failure_of(&handled).0, "invalid", "{kind}");
    }
}
