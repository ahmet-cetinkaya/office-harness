// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::{Arc, OnceLock};

use agent_application::common::briefing_service::BriefingService;
use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::interfaces::{Clock, SessionPresence};
use agent_domain::entities::Machine;
use agent_infrastructure::persistence::{
    AgentRepository, LEDGER_TABLE, MachineRepository, PRE_MIGRATION_CHECKS, ProjectRepository,
    SCRIPTS, SessionProcessRepository, SessionRepository, SettingsRepository, SharedConnection,
};
use agent_infrastructure::services::CliSessionPresence;
use audit_application::commands::record_action::RecordActionHandler;
use audit_infrastructure::persistence::{
    ActionRepository, LEDGER_TABLE as AUDIT_LEDGER_TABLE, SCRIPTS as AUDIT_SCRIPTS,
};
use board_infrastructure::persistence::{
    LEDGER_TABLE as BOARD_LEDGER_TABLE, SCRIPTS as BOARD_SCRIPTS,
};
use gethostname::gethostname;
use hierarchy_infrastructure::persistence::migrations::{
    LEDGER_TABLE as HIERARCHY_LEDGER_TABLE, SCRIPTS as HIERARCHY_SCRIPTS,
};
use kernel::TextRedactor;
use memory_infrastructure::persistence::{
    LEDGER_TABLE as MEMORY_LEDGER_TABLE, SCRIPTS as MEMORY_SCRIPTS,
};
use notification_application::commands::needs_you::NeedsYouClearReason;
use notification_infrastructure::persistence::{
    LEDGER_TABLE as NOTIFICATION_LEDGER_TABLE, SCRIPTS as NOTIFICATION_SCRIPTS,
};
use schedule_infrastructure::persistence::{
    LEDGER_TABLE as SCHEDULE_LEDGER_TABLE, SCRIPTS as SCHEDULE_SCRIPTS,
};
use secret_application::SecretRedactor;
use secret_infrastructure::persistence::{
    LEDGER_TABLE as SECRET_LEDGER_TABLE, SCRIPTS as SECRET_SCRIPTS,
};
use template_infrastructure::persistence::{
    LEDGER_TABLE as TEMPLATE_LEDGER_TABLE, SCRIPTS as TEMPLATE_SCRIPTS,
};

use super::start_maintenance::clear_freed_text;
use super::{
    AccessServices, AgentServices, BackupServices, BoardServices, HierarchyServices, LoginSetup,
    MemoryServices, NotificationServices, ScheduleServices, SecretServices, ServerLog,
    StartupError, StorageAlerts, TemplateServices, TerminalServices, build_access_services,
    build_agent_services, build_backup_services, build_board_services, build_hierarchy_services,
    build_memory_services, build_notification_services, build_schedule_services,
    build_secret_services, build_template_services, build_terminal_services, open_database,
    refuse_memory_dumps, run_migrations,
};
use crate::bridges::{
    AgentCalls, BoardDirectory, BriefingQueueBridge, CallFolder, CallHelper, ConfinementParts,
    DataFolderGuard, DocumentIntake, GateInputs, InstructionsFiles, NeedsYouBridge,
    NotificationBridge, PersonInput, PersonLine, ProjectTeamsBridge, RedactingActionLog,
    SecretValuesBridge, SessionConfinement, StatusHookFiles, StatusHookLaunch, StoredTextsBridge,
    SystemClock, helper_launch, status_options_offer,
};
use crate::config::Config;
use crate::confine::installed_program;
use crate::server::EventHub;
use crate::sweep::{LeftoverSweep, OrphanSweep, SharedLedger};

const FALLBACK_HOST_NAME: &str = "localhost";

/// The adapters and use-case services that request handlers will use.
pub struct Services {
    /// The one connection to the office database. Only a test uses it here:
    /// it ends the writes of a server that it stopped in its own process.
    pub database: SharedConnection,
    pub machine: Machine,
    pub agents: AgentRepository,
    pub projects: ProjectRepository,
    pub settings: SettingsRepository,
    pub storage_alerts: StorageAlerts,
    pub events: EventHub,
    pub access: AccessServices,
    pub terminal: TerminalServices,
    pub agent: AgentServices,
    pub hierarchy: HierarchyServices,
    pub notification: NotificationServices,
    pub template: TemplateServices,
    pub schedule: ScheduleServices,
    pub board: BoardServices,
    pub memory: MemoryServices,
    /// The data folder as an agent may not reach it through the server
    /// (0080/FR-001).
    pub data_folder: DataFolderGuard,
    /// Takes the files that agents name as documents (0107).
    pub documents: Arc<DocumentIntake>,
    pub backup: BackupServices,
    pub secret: SecretServices,
    /// The briefing of each agent and the one it was given (0068 D7, D10).
    pub briefing: BriefingService,
    /// Writes the notification rows; the hold notifier shares it with the
    /// status stream (0007 D7).
    pub notification_bridge: NotificationBridge,
    /// Changes the Needs you queue and tells the clients; every hook of
    /// 0008 D2 goes through it.
    pub needs_you_bridge: NeedsYouBridge,
    /// The agent store as the bridge reads it, for the agent name a
    /// notification copies at creation.
    pub agent_bridge_store: Arc<dyn agent_application::common::interfaces::AgentStore>,
    /// The sweep of the processes that an unclean stop left (0017). It holds
    /// the gate that the starting requests wait on.
    pub orphan_sweep: OrphanSweep,
    /// The stored process identities, read for the sweep finding of
    /// `resume.plan` (0017/D8).
    pub session_processes: Arc<SessionProcessRepository>,
    /// Takes the status-hook reports that passed the endpoint's checks
    /// (0024) in place of the status bridge. Only a test sets it, before the
    /// server binds.
    /// Makes and ends the secrets, and the settings files of `claude`
    /// sessions, of the status hooks (0024, 0057).
    pub hook_launch: StatusHookLaunch,
    /// The instructions files of the running sessions (0106/FR-002).
    pub instructions: InstructionsFiles,
    /// What each running session got: hidden from the private files or
    /// not (0080).
    pub confinement: Arc<SessionConfinement>,
    pub hook_reports: Option<Arc<dyn crate::server::HookReportSink>>,
}

/// Runs each module's migrations, every module on its own ledger, the
/// hierarchy's included. The one place that knows every ledger, so a test sees
/// the same tables as a start.
///
/// # Errors
/// The first migration that fails.
pub fn migrate_all(connection: &mut rusqlite::Connection) -> Result<(), StartupError> {
    run_migrations(connection, LEDGER_TABLE, SCRIPTS, PRE_MIGRATION_CHECKS)?;
    run_migrations(connection, AUDIT_LEDGER_TABLE, AUDIT_SCRIPTS, &[])?;
    run_migrations(
        connection,
        NOTIFICATION_LEDGER_TABLE,
        NOTIFICATION_SCRIPTS,
        &[],
    )?;
    run_migrations(connection, TEMPLATE_LEDGER_TABLE, TEMPLATE_SCRIPTS, &[])?;
    run_migrations(connection, SCHEDULE_LEDGER_TABLE, SCHEDULE_SCRIPTS, &[])?;
    run_migrations(connection, SECRET_LEDGER_TABLE, SECRET_SCRIPTS, &[])?;
    run_migrations(connection, BOARD_LEDGER_TABLE, BOARD_SCRIPTS, &[])?;
    run_migrations(connection, MEMORY_LEDGER_TABLE, MEMORY_SCRIPTS, &[])?;
    // The hierarchy ledger guards no hand-edited data, so it needs no checks.
    run_migrations(connection, HIERARCHY_LEDGER_TABLE, HIERARCHY_SCRIPTS, &[])?;
    Ok(())
}

/// Startup steps 3 to 6 with the user's real login shell.
///
/// # Errors
/// Any database, migration, or persistence failure.
pub fn start(config: &Config, log: &ServerLog) -> Result<Services, StartupError> {
    start_with(config, log, LoginSetup::detect())
}

/// Startup steps 3 to 6: run each module's migrations, mark the agents of an
/// unclean stop as `interrupted` (FR-004), and build the adapters, the office
/// token and the terminal runtime included. `login` says how a launched
/// agent gets its environment.
///
/// # Errors
/// Any database, migration, or persistence failure.
#[allow(
    clippy::too_many_lines,
    reason = "the startup steps run in one order, and each builds what the next one needs"
)]
pub fn start_with(
    config: &Config,
    log: &ServerLog,
    login: LoginSetup,
) -> Result<Services, StartupError> {
    if let Err(reason) = refuse_memory_dumps() {
        log.error(&format!(
            "warning: the OS was not asked to refuse a memory dump of the server: {reason}"
        ));
    }
    // Before any agent starts: a stop sends Ctrl+C first, and a server that a
    // parent started in a new process group would pass "ignore Ctrl+C" on to
    // every agent. The forced end after the grace period stays the fallback.
    if let Err(reason) = console_control::enable_interrupt_for_children() {
        log.error(&format!(
            "warning: Ctrl+C stays off for the agents; a stop waits for the grace period: {reason}"
        ));
    }
    let mut connection = open_database(&config.database_path())?;
    migrate_all(&mut connection)?;

    let connection = SharedConnection::new(connection);
    let agents = AgentRepository::new(connection.clone());
    let interrupted = agents.mark_running_as_interrupted()?;
    SessionRepository::new(connection.clone()).mark_running_as_interrupted(SystemClock.now())?;
    log.info(&format!(
        "agents marked interrupted at start: {interrupted}"
    ));
    clear_freed_text(&connection, log);

    let machine = MachineRepository::new(connection.clone()).ensure_local(&host_name())?;
    let settings = SettingsRepository::new(connection.clone());
    let attribution = login.attribution;
    let status_options = login.status_options.clone();
    let session_shim = login.session_shim.clone();
    // Filled below, once the runtime that the hiding reports to exists.
    let confinement_slot = Arc::new(OnceLock::new());
    let helpers = helper_launch(Arc::clone(&confinement_slot));
    let presence: Arc<dyn SessionPresence> = login
        .session_presence
        .clone()
        .unwrap_or_else(|| Arc::new(CliSessionPresence::new(helpers.clone())));
    let startup_settings = settings.load()?;
    let storage_alerts = StorageAlerts::new(log.clone());
    let redactor = Arc::new(SecretRedactor::new());
    let terminal = build_terminal_services(
        config,
        &startup_settings,
        login,
        &storage_alerts,
        Arc::clone(&redactor) as Arc<dyn TextRedactor>,
        helpers.clone(),
    )?;
    let events = EventHub::new();
    let access = build_access_services(config)?;
    let hook_launch = StatusHookLaunch::new(
        StatusHookFiles::new(config.hooks_folder_path(), log.clone(), helpers),
        access.hook_secrets.clone(),
        Arc::new(SettingsRepository::new(connection.clone())),
        log.clone(),
        status_options.unwrap_or_else(status_options_offer),
    );
    let briefing_texts = BriefingTextGate::new(Arc::clone(&terminal.redactor));
    let instructions = InstructionsFiles::new(
        config.instructions_folder_path(),
        briefing_texts.clone(),
        log.clone(),
    );
    let server_program = std::env::current_exe().map_err(StartupError::ServerPath)?;
    let confinement = Arc::new(SessionConfinement::new(ConfinementParts {
        server_program: session_shim.unwrap_or_else(|| {
            installed_program::shim_program(
                &server_program,
                Path::new(installed_program::INSTALLED_PROGRAM),
            )
        }),
        data_folder: config.data_folder.clone(),
        hooks_folder: config.hooks_folder_path(),
        instructions_folder: config.instructions_folder_path(),
        layout: config.layout,
        runtime: Arc::clone(&terminal.runtime),
        record: RecordActionHandler::new(Arc::new(RedactingActionLog::new(
            Arc::new(ActionRepository::new(connection.handle())),
            Arc::clone(&terminal.redactor),
        ))),
        hub: events.clone(),
        alerts: storage_alerts.clone(),
        log: log.clone(),
    }));
    // No session runs yet, so no file in the folder belongs to one.
    // Set once here; the slot is empty until now.
    let _ = confinement_slot.set(Arc::clone(&confinement));
    hook_launch.sweep_stale();
    instructions.sweep_stale();
    confinement.sweep_stale();
    let call_folder = Arc::new(CallFolder::open(
        config.call_folder_path(),
        server_program.clone(),
        log.clone(),
    ));
    let agent_calls = AgentCalls {
        store: access.agent_calls.clone(),
        helper: CallHelper {
            server_binary: server_program.display().to_string(),
            server_file: config.server_file_path().display().to_string(),
            call_folder: Arc::clone(&call_folder),
        },
        hook_launch: hook_launch.clone(),
        instructions: instructions.clone(),
        briefing_texts: briefing_texts.clone(),
        confinement: Arc::clone(&confinement),
    };
    let agent = build_agent_services(
        &connection,
        machine.id,
        &terminal,
        &storage_alerts,
        attribution,
        presence,
        log,
        agent_calls,
    );
    // The bridges read the agent name through the agent module's own store
    // adapter; the repository is only a handle on the connection.
    let agent_bridge_store: Arc<dyn agent_application::common::interfaces::AgentStore> =
        Arc::new(AgentRepository::new(connection.clone()));
    let notification = build_notification_services(
        connection.handle(),
        Arc::clone(&agent_bridge_store),
        config.documents_folder_path(),
        log,
    )?;
    let needs_you_bridge = NeedsYouBridge::new(
        notification.needs_you.clone(),
        Arc::clone(&agent_bridge_store),
        events.clone(),
        storage_alerts.clone(),
        log.clone(),
        Arc::clone(&agent.current_sessions),
        notification.documents.clone(),
    );
    // Items of agents deleted while the server was down would never clear.
    needs_you_bridge.forget_deleted_agents();
    prune_decided_confirmations(&notification.confirmations, log);
    needs_you_bridge.connect_confirmations(notification.confirmations.clone());
    clear_questions_at_person_lines(&terminal.person_input, needs_you_bridge.clone());
    let notification_bridge = NotificationBridge::new(
        notification.create.clone(),
        Arc::clone(&agent_bridge_store),
        Arc::clone(&terminal.runtime),
        Arc::new(SystemClock),
        startup_settings.quiet_period_ms,
        needs_you_bridge.clone(),
        terminal.person_input.wait_tracker().clone(),
        events.clone(),
        storage_alerts.clone(),
        log.clone(),
    );
    let orphan_sweep = prepare_orphan_sweep(
        &connection,
        &settings,
        &terminal,
        &notification_bridge,
        (&events, &storage_alerts, log),
    )?;
    let data_folder = DataFolderGuard::open(&config.data_folder);
    let documents = Arc::new(DocumentIntake::new(
        agent.handlers.use_cases().file_view.clone(),
        data_folder.clone(),
        agent.briefing_texts.clone(),
        notification.documents.clone(),
        (storage_alerts.clone(), log.clone()),
    ));
    let hierarchy = build_hierarchy_services(
        &connection,
        &agent,
        &terminal,
        &storage_alerts,
        log,
        &events,
        &notification_bridge,
        &needs_you_bridge,
        &notification.read_agent,
        &(Arc::clone(&redactor) as Arc<dyn TextRedactor>),
        &documents,
        call_folder,
    )?;
    agent
        .project_teams
        .connect(Arc::new(ProjectTeamsBridge::new(Arc::clone(
            &hierarchy.tree,
        ))));
    let template = build_template_services(
        &connection,
        Arc::clone(&agent_bridge_store),
        &hierarchy,
        Arc::clone(&terminal.worktrees),
        &storage_alerts,
    );
    let briefing = hierarchy.briefing.clone();
    agent.briefings.connect(Arc::new(briefing.clone()));
    agent
        .briefing_queue
        .connect(Arc::new(BriefingQueueBridge::new(
            &hierarchy.send_directive,
        )));
    let memory = build_memory_services(
        &connection,
        (Arc::clone(&hierarchy.tree), Arc::clone(&agent_bridge_store)),
        agent.briefing_texts.clone(),
        (storage_alerts.clone(), log),
        &events,
    );
    let secret = build_secret_services(
        &connection,
        config,
        Arc::clone(&agent_bridge_store),
        redactor,
        Arc::new(StoredTextsBridge::new(
            (briefing_texts, instructions.clone()),
            &connection,
            Arc::clone(&agent_bridge_store),
            Arc::clone(&agent.handlers),
            (
                needs_you_bridge.clone(),
                Arc::clone(&memory.replace_values),
                memory.news.clone(),
            ),
            events.clone(),
            (storage_alerts.clone(), log.clone()),
        )),
    );
    agent
        .briefing_texts
        .connect(Arc::new(SecretValuesBridge::new(
            &secret.service,
            Arc::clone(&secret.redactor),
            storage_alerts.clone(),
        )));
    let session_processes = Arc::new(SessionProcessRepository::new(connection.clone()));
    let schedule = build_schedule_services(&connection, Arc::clone(&agent.settings), log);
    let board_directory = BoardDirectory::new(
        Arc::clone(&agent_bridge_store),
        Arc::new(ProjectRepository::new(connection.clone())),
    );
    let board = build_board_services(
        connection.handle(),
        Arc::new(board_directory),
        config.attachments_folder_path(),
        log,
    )?;
    let backup = build_backup_services(
        &connection,
        (Arc::clone(&hierarchy.holds), memory.texts.clone()),
        Arc::clone(&agent_bridge_store),
        Arc::clone(&template.templates),
        agent.record_action.clone(),
        &events,
        &storage_alerts,
    );
    let services = Services {
        database: connection.clone(),
        machine,
        agents,
        projects: ProjectRepository::new(connection),
        settings,
        storage_alerts,
        events,
        access,
        terminal,
        agent,
        hierarchy,
        notification,
        template,
        schedule,
        board,
        memory,
        data_folder,
        documents,
        secret,
        briefing,
        backup,
        notification_bridge,
        needs_you_bridge,
        agent_bridge_store,
        orphan_sweep,
        session_processes,
        hook_launch,
        instructions,
        confinement,
        hook_reports: None,
    };
    connect_sleep_gate(&services);
    Ok(services)
}

/// Gives the idle sleep gate the services its checks read, which are built
/// after the agent module that holds it (0018).
fn connect_sleep_gate(services: &Services) {
    services.agent.sleep_gate.connect(GateInputs {
        agents: Arc::clone(&services.agent_bridge_store),
        tree: Arc::clone(&services.hierarchy.tree),
        holds: Arc::clone(&services.hierarchy.holds),
        needs_you: services.needs_you_bridge.clone(),
        directives: Arc::clone(&services.hierarchy.send_directive),
        person_input: services.terminal.person_input.clone(),
        runtime: Arc::clone(&services.terminal.runtime),
        hooks: services.terminal.hook_sessions.clone(),
    });
}

/// The sweep over the identities that the unclean stop left open. It reads
/// the `lost` sessions that startup just marked.
fn prepare_orphan_sweep(
    connection: &SharedConnection,
    settings: &SettingsRepository,
    terminal: &TerminalServices,
    notifications: &NotificationBridge,
    (events, alerts, log): (&EventHub, &StorageAlerts, &ServerLog),
) -> Result<OrphanSweep, StartupError> {
    let sweep = LeftoverSweep {
        inspector: Arc::clone(&terminal.inspector),
        ledger: Arc::new(SharedLedger::new(connection.handle())),
        notifier: Arc::new(notifications.clone()),
        clock: Arc::new(SystemClock),
        events: events.clone(),
        alerts: alerts.clone(),
        log: log.clone(),
    };
    Ok(OrphanSweep::prepare(
        &SessionProcessRepository::new(connection.clone()),
        &SessionRepository::new(connection.clone()),
        settings,
        sweep,
    )?)
}

fn host_name() -> String {
    let name = gethostname().to_string_lossy().trim().to_owned();
    if name.is_empty() {
        FALLBACK_HOST_NAME.to_owned()
    } else {
        name
    }
}

/// A message that the person sends to an agent in its terminal answers the
/// question that the agent's item holds (0008/FR-004).
fn clear_questions_at_person_lines(person_input: &PersonInput, needs_you: NeedsYouBridge) {
    person_input.set_person_line_listener(Box::new(move |agent_id, line| {
        let reason = match line {
            PersonLine::Own => NeedsYouClearReason::MessageSent,
            PersonLine::OfOffice => NeedsYouClearReason::OfficeTextSent,
        };
        needs_you.clear(agent_id, reason);
    }));
}

/// How long a decided confirmation item stays readable for its asker's
/// status read (0074 data model).
const DECIDED_CONFIRMATION_KEPT_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// Deletes the confirmation items decided more than seven days ago. A failed
/// prune keeps them a little longer, which harms nothing, so it is logged.
fn prune_decided_confirmations(
    confirmations: &notification_application::commands::confirmations::ConfirmationService,
    log: &ServerLog,
) {
    let now = Clock::now(&SystemClock).as_unix_millis();
    if let Err(error) = confirmations.prune(now - DECIDED_CONFIRMATION_KEPT_MS) {
        log.error(&format!(
            "the decided confirmation items were kept: {error}"
        ));
    }
}
