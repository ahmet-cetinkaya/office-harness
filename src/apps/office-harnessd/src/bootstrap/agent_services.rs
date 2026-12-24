// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::commands::change_agent_status::ChangeAgentStatusHandler;
use agent_application::commands::continue_session::ContinueSessionHandler;
use agent_application::commands::create_agent::CreateAgentHandler;
use agent_application::commands::create_project::CreateProjectHandler;
use agent_application::commands::delete_agent::DeleteAgentHandler;
use agent_application::commands::delete_project::DeleteProjectHandler;
use agent_application::commands::end_session::EndSessionHandler;
use agent_application::commands::interrupt_agents::InterruptAgentsHandler;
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
use agent_application::commands::start_new_task::StartNewTaskHandler;
use agent_application::commands::start_task_session::{
    StartTaskSessionHandler, TaskSessionServices,
};
use agent_application::commands::stop_agent::StopAgentHandler;
use agent_application::commands::update_definition::UpdateDefinitionHandler;
use agent_application::common::action_journal::ActionJournal;
use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::ceo_guide_service::CeoGuideService;
use agent_application::common::cli_check::CliCheck;
use agent_application::common::hook_options_gate::StatusOptionsOffer;
use agent_application::common::interfaces::{
    AdditionsStore, AgentStore, BriefingQueue, Briefings, CheckHost, CliAdapters, Clock,
    ContinueNames, FailureReporter, FileView, FinishedTempStore, LateBriefingQueue, LateBriefings,
    LateContinueNames, LateProjectTeams, ModelListRunner, OfficeActionRecorder, ProjectStore,
    SessionKeys, SessionNameStore, SessionPresence, SessionStore, SettingsStore, SleepGate,
    StatusCommandRunner, TaskStore, TerminalHost, WorktreeManager,
};
use agent_application::common::model_lists::ModelLists;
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
use agent_application::queries::worktrees::{WorktreeInfoHandler, WorktreeStatusHandler};
use agent_domain::value_objects::MachineId;
use agent_infrastructure::persistence::{
    AdditionsRepository, AgentRepository, CeoGuideRepository, FinishedTempRepository,
    ProjectRepository, SessionNameRepository, SessionProcessRepository, SessionRepository,
    SettingsRepository, SharedConnection, TaskRepository,
};
use agent_infrastructure::services::{AttributionTiming, CliAdapterRegistry, LocalFolderCheck};
use agent_presentation::{AgentHandlers, AgentUseCases};
use audit_application::commands::record_action::RecordActionHandler;
use audit_application::common::interfaces::ActionLog;
use audit_application::queries::list_actions::ListActionsHandler;
use audit_application::queries::list_office_actions::ListOfficeActionsHandler;
use audit_infrastructure::persistence::ActionRepository;
use audit_presentation::AuditHandlers;
use kernel::TextRedactor;

use super::{ServerLog, StorageAlerts, TerminalServices};
use crate::bridges::{
    ActionRecorderBridge, AgentCalls, CurrentSessions, IdleSleepGate, ModelListBridge,
    ProcessProbeBridge, RedactingActionLog, RedactingProcessStore, SavedOutputs, SignInWatch,
    StatusCommandBridge, StatusOrder, StoppingFlag, SystemClock, TaskOrder, TerminalHostBridge,
};

/// The agent and audit modules, wired: the use cases behind their handlers,
/// and the handler that terminal events use to change a status.
pub struct AgentServices {
    pub handlers: Arc<AgentHandlers>,
    pub audit: AuditHandlers,
    pub change_status: ChangeAgentStatusHandler,
    /// Closes a session when its terminal reports an exit.
    pub end_session: EndSessionHandler,
    /// Ends the running agents when the server stops.
    pub interrupt_agents: InterruptAgentsHandler,
    /// Names the output file that `terminal.attach` shows for an agent that
    /// does not run.
    pub saved_outputs: SavedOutputs,
    /// Stores the process identities of running sessions (0017). The CLI
    /// identity is stored at the start; the server scans for helpers.
    pub process_recorder: SessionProcessRecorder,
    /// Orders `agent.start` before the statuses its terminal causes.
    pub status_order: StatusOrder,
    /// Orders the storing and the publishing of every task text change.
    pub task_order: TaskOrder,
    /// Set by the interrupt at stop, so no start follows it.
    pub stopping: StoppingFlag,
    /// The action record the agent use cases write. The hierarchy's
    /// directive journal shares it, so a directive is kept like any other
    /// action (FR-011).
    pub journal: ActionJournal,
    /// Writes the hold, release, and automatic-hold entries (0007 FR-010).
    pub record_action: RecordActionHandler,
    /// The office-level entries, for `office.actions`.
    pub office_actions: ListOfficeActionsHandler,
    /// The entries of one agent; the temp watcher reads who stopped a temp.
    pub actions: ListActionsHandler,
    /// Reads back an agent that another module's request created (the lead
    /// of `team.create`), so its `agent.changed` event can be sent.
    pub agent_reader: ListAgentsHandler,
    /// Decides which idle agents may sleep (0018). The services it reads are
    /// built after this module, so startup connects them later.
    pub sleep_gate: Arc<IdleSleepGate>,
    /// The settings as the use cases read them; the idle sleep task reads
    /// the idle time here on every round.
    pub settings: Arc<dyn SettingsStore>,
    /// Runs a start's sign-in check before the status order (0019 D13).
    pub sign_in_checks: SessionLauncher,
    /// The sessions as the temp rules read them: the agent of a session, and
    /// the exit result of a finished run (0020).
    pub sessions: Arc<dyn SessionStore>,
    /// The entries of the temps that ended (0020).
    pub finished_temps: Arc<dyn FinishedTempStore>,
    pub project_teams: Arc<LateProjectTeams>,
    /// The Briefing section of an agent; the host connects it after the
    /// hierarchy is built, because the briefing facts read the hierarchy.
    pub briefings: Arc<LateBriefings>,
    /// Where a start puts a typed briefing; the host connects the directive
    /// queue after the hierarchy is built (0068 D8).
    pub briefing_queue: Arc<LateBriefingQueue>,
    /// The tasks, task sessions, and task deliveries (0052).
    pub tasks: Arc<dyn TaskStore>,
    /// Opens the task session of a task directive (0052 D8); the
    /// hierarchy's delivery runs it through its task session bridge.
    pub start_task_session: StartTaskSessionHandler,
    /// Each agent's conversation, which an answer belongs to (0055 D2).
    pub current_sessions: Arc<CurrentSessions>,
    /// Asks whether a CLI still stores a session; the task session opener
    /// uses it after a submit (0053 D10).
    pub presence: Arc<dyn SessionPresence>,
    /// Held by every writer of a briefing text and by every change of a
    /// secret (0096); the host connects the secret store to it later.
    pub briefing_texts: BriefingTextGate,
    pub session_names: Arc<dyn SessionNameStore>,
    pub adapters: Arc<dyn CliAdapters>,
    /// The names that a continue passes (0102 D5c); the host connects them
    /// after the directive queue is built.
    pub continue_names: Arc<LateContinueNames>,
}

/// The stores and services that the use cases share.
struct Wiring {
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    settings: Arc<dyn SettingsStore>,
    additions: Arc<dyn AdditionsStore>,
    sessions: Arc<dyn SessionStore>,
    session_names: Arc<dyn SessionNameStore>,
    tasks: Arc<dyn TaskStore>,
    adapters: Arc<dyn CliAdapters>,
    clock: Arc<dyn Clock>,
    terminals: Arc<dyn TerminalHost>,
    status_commands: Arc<dyn StatusCommandRunner>,
    check_host: Arc<dyn CheckHost>,
    model_list_runner: Arc<dyn ModelListRunner>,
    journal: ActionJournal,
    alerts: StorageAlerts,
    worktrees: Arc<dyn WorktreeManager>,
    process_recorder: SessionProcessRecorder,
    file_view: Arc<dyn FileView>,
    sleep_gate: Arc<dyn SleepGate>,
    current_sessions: Arc<CurrentSessions>,
    presence: Arc<dyn SessionPresence>,
    /// The briefing service, which the host connects after the hierarchy is
    /// built.
    briefings: Arc<LateBriefings>,
    briefing_queue: Arc<LateBriefingQueue>,
    continue_names: Arc<LateContinueNames>,
    status_options: StatusOptionsOffer,
    redactor: Arc<dyn TextRedactor>,
    briefing_texts: BriefingTextGate,
    ceo_guide: CeoGuideService,
}

/// The recorder of the processes of each session; its probe knows the shim
/// steps, so it records the program of the session, not a step (0080 D7).
fn process_recorder_of(
    connection: &SharedConnection,
    terminal: &TerminalServices,
    sessions: &Arc<dyn SessionStore>,
    journal: &ActionJournal,
    alerts: &StorageAlerts,
    agent_calls: &AgentCalls,
) -> SessionProcessRecorder {
    SessionProcessRecorder::new(
        Arc::clone(sessions),
        Arc::new(RedactingProcessStore::new(
            Arc::new(SessionProcessRepository::new(connection.clone())),
            Arc::clone(&terminal.redactor),
        )),
        Arc::new(ProcessProbeBridge::new(
            Arc::clone(&terminal.runtime),
            Arc::clone(&terminal.inspector),
            agent_calls.confinement.shim_program(),
        )),
        journal.clone(),
        Arc::new(alerts.clone()),
    )
}

/// The action record, whose texts hold no secret value.
fn action_log_of(connection: &SharedConnection, terminal: &TerminalServices) -> Arc<dyn ActionLog> {
    Arc::new(RedactingActionLog::new(
        Arc::new(ActionRepository::new(connection.handle())),
        Arc::clone(&terminal.redactor),
    ))
}

/// The service that keeps the one CEO guide of the office and records each
/// change of it.
fn ceo_guide_of(
    connection: &SharedConnection,
    recorder: &Arc<ActionRecorderBridge>,
    clock: &Arc<dyn Clock>,
    briefing_texts: &BriefingTextGate,
) -> CeoGuideService {
    CeoGuideService::new(
        Arc::new(CeoGuideRepository::new(connection.clone())),
        Arc::clone(recorder) as Arc<dyn OfficeActionRecorder>,
        Arc::clone(clock),
        briefing_texts.clone(),
    )
}

/// Joins the agent use cases to the SQLite stores, the terminal, the clock,
/// and the action record. Every store uses the one `connection`.
#[must_use]
#[allow(
    clippy::too_many_arguments,
    reason = "one service or timing per argument, wired once at startup"
)]
pub fn build_agent_services(
    connection: &SharedConnection,
    machine_id: MachineId,
    terminal: &TerminalServices,
    alerts: &StorageAlerts,
    attribution: AttributionTiming,
    presence: Arc<dyn SessionPresence>,
    log: &ServerLog,
    agent_calls: AgentCalls,
) -> AgentServices {
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let action_log = action_log_of(connection, terminal);
    let record_action = RecordActionHandler::new(Arc::clone(&action_log));
    let recorder = Arc::new(ActionRecorderBridge::new(
        record_action.clone(),
        alerts.clone(),
    ));
    let sessions: Arc<dyn SessionStore> = Arc::new(SessionRepository::new(connection.clone()));
    let briefing_texts = BriefingTextGate::new(Arc::clone(&terminal.redactor));
    let ceo_guide = ceo_guide_of(connection, &recorder, &clock, &briefing_texts);
    let journal = ActionJournal::new(recorder, Arc::clone(&clock));
    let process_recorder = process_recorder_of(
        connection,
        terminal,
        &sessions,
        &journal,
        alerts,
        &agent_calls,
    );
    let sleep_gate = Arc::new(IdleSleepGate::default());
    let agents: Arc<dyn AgentStore> = Arc::new(AgentRepository::new(connection.clone()));
    let current_sessions = Arc::new(current_sessions_of(&*agents, &*sessions, alerts));
    let status_options = agent_calls.hook_launch.option_offer();
    let status_bridge = status_bridge(terminal);
    let wiring = Wiring {
        agents,
        projects: Arc::new(ProjectRepository::new(connection.clone())),
        settings: Arc::new(SettingsRepository::new(connection.clone())),
        additions: Arc::new(AdditionsRepository::new(connection.clone())),
        sessions,
        session_names: Arc::new(SessionNameRepository::new(connection.clone())),
        tasks: Arc::new(TaskRepository::new(connection.clone())),
        adapters: Arc::new(CliAdapterRegistry::new(attribution)),
        model_list_runner: model_list_runner_of(terminal, &agent_calls),
        terminals: Arc::new(terminal_bridge(terminal, log, agent_calls)),
        status_commands: Arc::clone(&status_bridge) as Arc<dyn StatusCommandRunner>,
        check_host: status_bridge,
        journal,
        process_recorder,
        alerts: alerts.clone(),
        clock,
        worktrees: Arc::clone(&terminal.worktrees),
        file_view: Arc::clone(&terminal.file_view),
        sleep_gate: Arc::clone(&sleep_gate) as Arc<dyn SleepGate>,
        current_sessions,
        presence,
        briefings: Arc::new(LateBriefings::default()),
        briefing_queue: Arc::new(LateBriefingQueue::default()),
        continue_names: Arc::new(LateContinueNames::default()),
        status_options,
        redactor: Arc::clone(&terminal.redactor),
        briefing_texts,
        ceo_guide,
    };
    let project_teams = Arc::new(LateProjectTeams::default());
    // One launcher, so every start sees the tracking that a run holds until
    // its submit (amendment A1).
    let launcher = launcher_of(&wiring);
    terminal
        .person_input
        .set_line_listener(Box::new(launcher.first_line_listener()));
    AgentServices {
        handlers: Arc::new(AgentHandlers::new(use_cases(
            &wiring,
            &launcher,
            machine_id,
            Arc::clone(&project_teams),
        ))),
        audit: AuditHandlers::new(ListActionsHandler::new(Arc::clone(&action_log))),
        actions: ListActionsHandler::new(Arc::clone(&action_log)),
        office_actions: ListOfficeActionsHandler::new(action_log),
        record_action,
        agent_reader: ListAgentsHandler::new(Arc::clone(&wiring.agents)),
        sign_in_checks: launcher.clone(),
        presence: Arc::clone(&wiring.presence),
        briefing_texts: wiring.briefing_texts.clone(),
        start_task_session: task_session_handler(&wiring, launcher),
        current_sessions: Arc::clone(&wiring.current_sessions),
        change_status: ChangeAgentStatusHandler::new(Arc::clone(&wiring.agents)),
        end_session: EndSessionHandler::new(
            Arc::clone(&wiring.sessions),
            Arc::clone(&wiring.clock),
        ),
        interrupt_agents: interrupt_handler(&wiring),
        sessions: Arc::clone(&wiring.sessions),
        finished_temps: Arc::new(FinishedTempRepository::new(connection.clone())),
        tasks: Arc::clone(&wiring.tasks),
        process_recorder: wiring.process_recorder.clone(),
        saved_outputs: SavedOutputs::new(wiring.sessions),
        status_order: StatusOrder::default(),
        task_order: TaskOrder::default(),
        stopping: StoppingFlag::default(),
        journal: wiring.journal.clone(),
        sleep_gate,
        settings: Arc::clone(&wiring.settings),
        project_teams,
        briefings: Arc::clone(&wiring.briefings),
        briefing_queue: Arc::clone(&wiring.briefing_queue),
        session_names: Arc::clone(&wiring.session_names),
        adapters: Arc::clone(&wiring.adapters),
        continue_names: Arc::clone(&wiring.continue_names),
    }
}

fn interrupt_handler(wiring: &Wiring) -> InterruptAgentsHandler {
    InterruptAgentsHandler::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.settings),
        Arc::clone(&wiring.sessions),
        Arc::clone(&wiring.terminals),
        Arc::clone(&wiring.clock),
    )
}

/// The terminal host the agent use cases start and stop CLIs through.
fn terminal_bridge(
    terminal: &TerminalServices,
    log: &ServerLog,
    agent_calls: AgentCalls,
) -> TerminalHostBridge {
    TerminalHostBridge::new(
        terminal.launcher.clone(),
        Arc::clone(&terminal.runtime),
        terminal.events.clone(),
        log.clone(),
        agent_calls,
    )
    .with_person_input(terminal.person_input.clone())
    .with_hook_sessions(terminal.hook_sessions.clone())
    .with_pending_retries(terminal.pending_retries.clone())
    .with_sign_in_watch(SignInWatch {
        runtime: Arc::clone(&terminal.runtime),
        person_input: terminal.person_input.clone(),
        ends: terminal.sign_in_ends.clone(),
        timing: terminal.sign_in_timing,
        log: log.clone(),
    })
}

fn task_session_handler(wiring: &Wiring, launcher: SessionLauncher) -> StartTaskSessionHandler {
    StartTaskSessionHandler::new(TaskSessionServices {
        agents: Arc::clone(&wiring.agents),
        sessions: Arc::clone(&wiring.sessions),
        tasks: Arc::clone(&wiring.tasks),
        projects: Arc::clone(&wiring.projects),
        adapters: Arc::clone(&wiring.adapters),
        launcher,
        ender: session_ender(wiring),
        journal: wiring.journal.clone(),
        clock: Arc::clone(&wiring.clock),
    })
}

fn launcher_of(wiring: &Wiring) -> SessionLauncher {
    SessionLauncher::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.projects),
        Arc::clone(&wiring.additions),
        Arc::clone(&wiring.sessions),
        LauncherServices {
            terminals: Arc::clone(&wiring.terminals),
            adapters: Arc::clone(&wiring.adapters),
            clock: Arc::clone(&wiring.clock),
            failures: Arc::new(wiring.alerts.clone()),
            processes: wiring.process_recorder.clone(),
            status_commands: Arc::clone(&wiring.status_commands),
            sign_in_timeout: SIGN_IN_TIMEOUT,
            session_keys: Arc::clone(&wiring.current_sessions) as Arc<dyn SessionKeys>,
            presence: Arc::clone(&wiring.presence),
            briefings: Arc::clone(&wiring.briefings) as Arc<dyn Briefings>,
            journal: wiring.journal.clone(),
            settings: Arc::clone(&wiring.settings),
            status_options: wiring.status_options.clone(),
        },
    )
    .with_briefing_queue(Arc::clone(&wiring.briefing_queue) as Arc<dyn BriefingQueue>)
    .with_continue_names(Arc::clone(&wiring.continue_names) as Arc<dyn ContinueNames>)
}

/// Keys that cannot be read leave every agent with no conversation, so no
/// kept answer is typed into a session it was not written for.
fn current_sessions_of(
    agents: &dyn AgentStore,
    sessions: &dyn SessionStore,
    alerts: &StorageAlerts,
) -> CurrentSessions {
    let read = agents.list().and_then(|listed| {
        CurrentSessions::read_from(listed.iter().map(|agent| agent.id), sessions)
    });
    read.unwrap_or_else(|error| {
        alerts.report(&error);
        CurrentSessions::default()
    })
}

fn continue_handler(
    wiring: &Wiring,
    ender: &SessionEnder,
    launcher: &SessionLauncher,
    journal: &ActionJournal,
) -> ContinueSessionHandler {
    ContinueSessionHandler::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.sessions),
        Arc::clone(&wiring.adapters),
        Arc::clone(&wiring.tasks),
        ender.clone(),
        launcher.clone(),
        journal.clone(),
    )
}

fn sleep_handler(wiring: &Wiring, ender: SessionEnder) -> SleepAgentHandler {
    SleepAgentHandler::new(
        Arc::clone(&wiring.agents),
        ender,
        wiring.journal.clone(),
        Arc::clone(&wiring.sleep_gate),
    )
}

fn session_ender(wiring: &Wiring) -> SessionEnder {
    SessionEnder::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.settings),
        Arc::clone(&wiring.sessions),
        Arc::clone(&wiring.terminals),
        Arc::clone(&wiring.clock),
    )
}

fn definition_updater(wiring: &Wiring) -> UpdateDefinitionHandler {
    UpdateDefinitionHandler::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.projects),
        wiring.journal.clone(),
    )
}

fn cli_check_of(wiring: &Wiring) -> CliCheck {
    CliCheck::new(
        Arc::clone(&wiring.adapters),
        Arc::clone(&wiring.status_commands),
        Arc::clone(&wiring.check_host),
        SIGN_IN_TIMEOUT,
    )
}

fn model_list_runner_of(
    terminal: &TerminalServices,
    agent_calls: &AgentCalls,
) -> Arc<dyn ModelListRunner> {
    Arc::new(ModelListBridge::new(
        terminal.launcher.clone(),
        Arc::clone(&agent_calls.confinement),
    ))
}

fn model_lists_of(wiring: &Wiring) -> ModelLists {
    ModelLists::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.additions),
        Arc::clone(&wiring.model_list_runner),
        Arc::clone(&wiring.clock),
    )
}

fn sessions_lister(wiring: &Wiring) -> ListSessionsHandler {
    ListSessionsHandler::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.projects),
        Arc::clone(&wiring.sessions),
        Arc::clone(&wiring.adapters),
        Arc::clone(&wiring.tasks),
        Arc::clone(&wiring.session_names),
    )
}

fn session_renamer(wiring: &Wiring) -> RenameSessionHandler {
    RenameSessionHandler::new(
        RenameSessionStores {
            agents: Arc::clone(&wiring.agents),
            projects: Arc::clone(&wiring.projects),
            sessions: Arc::clone(&wiring.sessions),
            tasks: Arc::clone(&wiring.tasks),
            names: Arc::clone(&wiring.session_names),
        },
        Arc::clone(&wiring.adapters),
        wiring.journal.clone(),
        wiring.briefing_texts.clone(),
    )
}

#[allow(
    clippy::too_many_lines,
    reason = "one struct literal wires every use case of the agent module"
)]
fn use_cases(
    wiring: &Wiring,
    launcher: &SessionLauncher,
    machine_id: MachineId,
    project_teams: Arc<LateProjectTeams>,
) -> AgentUseCases {
    let ender = session_ender(wiring);
    let journal = &wiring.journal;
    AgentUseCases {
        create_agent: CreateAgentHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.projects),
            Arc::clone(&wiring.additions),
            Arc::clone(&wiring.clock),
            Arc::clone(&wiring.settings),
            journal.clone(),
            machine_id,
            wiring.briefing_texts.clone(),
        )
        .with_worktrees(Arc::clone(&wiring.worktrees)),
        delete_agent: DeleteAgentHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.settings),
            Arc::clone(&wiring.terminals),
            journal.clone(),
        )
        .with_worktrees(Arc::clone(&wiring.worktrees)),
        start_agent: StartAgentHandler::new(
            Arc::clone(&wiring.agents),
            launcher.clone(),
            journal.clone(),
        ),
        stop_agent: StopAgentHandler::new(
            Arc::clone(&wiring.agents),
            ender.clone(),
            journal.clone(),
        ),
        start_new_task: StartNewTaskHandler::new(
            Arc::clone(&wiring.agents),
            ender.clone(),
            launcher.clone(),
            journal.clone(),
        ),
        continue_session: continue_handler(wiring, &ender, launcher, journal),
        resume_agent: ResumeAgentHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.sessions),
            Arc::clone(&wiring.adapters),
            launcher.clone(),
            journal.clone(),
        ),
        sleep_agent: sleep_handler(wiring, ender),
        set_office_additions: SetOfficeAdditionsHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.additions),
            Arc::clone(&wiring.clock),
        ),
        set_task_text: SetTaskTextHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.clock),
            journal.clone(),
        ),
        set_keep_awake: SetKeepAwakeHandler::new(Arc::clone(&wiring.agents), journal.clone()),
        set_persona: SetPersonaHandler::new(
            Arc::clone(&wiring.agents),
            journal.clone(),
            wiring.briefing_texts.clone(),
        ),
        set_expert_mode: SetExpertModeHandler::new(Arc::clone(&wiring.agents), journal.clone()),
        set_system_prompt: SetSystemPromptHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.briefings) as Arc<dyn Briefings>,
            journal.clone(),
            wiring.briefing_texts.clone(),
        ),
        restore_system_prompt: RestoreSystemPromptHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.briefings) as Arc<dyn Briefings>,
            journal.clone(),
            wiring.briefing_texts.clone(),
        ),
        update_definition: definition_updater(wiring),
        get_office_additions: GetOfficeAdditionsHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.additions),
        ),
        ceo_guide: wiring.ceo_guide.clone(),
        get_briefing: GetBriefingHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.briefings) as Arc<dyn Briefings>,
        ),
        get_system_prompt: GetSystemPromptHandler::new(
            Arc::clone(&wiring.agents),
            Arc::clone(&wiring.briefings) as Arc<dyn Briefings>,
            Arc::clone(&wiring.redactor),
        ),
        list_sessions: sessions_lister(wiring),
        rename_session: session_renamer(wiring),
        current_task: CurrentTaskHandler::new(
            Arc::clone(&wiring.sessions),
            Arc::clone(&wiring.tasks),
        ),
        list_agents: ListAgentsHandler::new(Arc::clone(&wiring.agents)),
        create_project: CreateProjectHandler::new(Arc::clone(&wiring.projects)),
        rename_project: RenameProjectHandler::new(Arc::clone(&wiring.projects)),
        set_project_folder: SetProjectFolderHandler::new(
            Arc::clone(&wiring.projects),
            Arc::clone(&wiring.agents),
            Arc::new(LocalFolderCheck),
            wiring.journal.clone(),
        ),
        project_folder_state: ProjectFolderStateHandler::new(
            Arc::clone(&wiring.projects),
            Arc::new(LocalFolderCheck),
        ),
        delete_project: DeleteProjectHandler::new(Arc::clone(&wiring.projects))
            .with_teams(project_teams),
        list_projects: ListProjectsHandler::new(Arc::clone(&wiring.projects)),
        cli_check: cli_check_of(wiring),
        model_lists: model_lists_of(wiring),
        set_setting: SetSettingHandler::new(Arc::clone(&wiring.settings)),
        get_settings: GetSettingsHandler::new(Arc::clone(&wiring.settings)),
        worktree_info: WorktreeInfoHandler::new(
            Arc::clone(&wiring.projects),
            Some(Arc::clone(&wiring.worktrees)),
        )
        .with_settings(Arc::clone(&wiring.settings)),
        worktree_status: WorktreeStatusHandler::new(
            Arc::clone(&wiring.agents),
            Some(Arc::clone(&wiring.worktrees)),
        ),
        file_view: file_view_handler(wiring),
    }
}

fn file_view_handler(wiring: &Wiring) -> FileViewHandler {
    FileViewHandler::new(
        Arc::clone(&wiring.agents),
        Arc::clone(&wiring.projects),
        Arc::clone(&wiring.sessions),
        Arc::clone(&wiring.file_view),
    )
}

fn status_bridge(terminal: &TerminalServices) -> Arc<StatusCommandBridge> {
    Arc::new(StatusCommandBridge::new(
        terminal.launcher.clone(),
        terminal.helpers.clone(),
    ))
}
