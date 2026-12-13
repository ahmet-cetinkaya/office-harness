// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::interfaces::{Clock, TaskStore};
use agent_application::common::models::AgentAction;
use agent_domain::entities::{DeliveryEnd, Machine, TaskDelivery};
use agent_infrastructure::persistence::{
    AgentRepository, LEDGER_TABLE, MachineRepository, PRE_MIGRATION_CHECKS, ProjectRepository,
    SCRIPTS, SessionProcessRepository, SessionRepository, SettingsRepository, SharedConnection,
};
use audit_infrastructure::persistence::{
    LEDGER_TABLE as AUDIT_LEDGER_TABLE, SCRIPTS as AUDIT_SCRIPTS,
};
use board_infrastructure::persistence::{
    LEDGER_TABLE as BOARD_LEDGER_TABLE, SCRIPTS as BOARD_SCRIPTS,
};
use gethostname::gethostname;
use kernel::{Actor, TextRedactor};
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

use usage_application::common::interfaces::{AgentNames, UsageStore};
use usage_infrastructure::persistence::{
    LEDGER_TABLE as USAGE_LEDGER_TABLE, SCRIPTS as USAGE_SCRIPTS, UsageRepository,
};

use super::start_maintenance::clear_freed_text;
use super::{
    AccessServices, AgentServices, BoardServices, HierarchyServices, LoginSetup,
    NotificationServices, ScheduleServices, SecretServices, ServerLog, StartupError, StorageAlerts,
    TemplateServices, TerminalServices, build_access_services, build_agent_services,
    build_board_services, build_hierarchy_services, build_notification_services,
    build_schedule_services, build_secret_services, build_template_services,
    build_terminal_services, open_database, refuse_memory_dumps, run_migrations,
};
use crate::bridges::{
    AgentCalls, BoardDirectory, CallHelper, GateInputs, NeedsYouBridge, NotificationBridge,
    ProjectTeamsBridge, StatusHookFiles, StoreAgentNames, SystemClock, UsageService,
    UsageServiceParts,
};
use crate::config::Config;
use crate::server::{EventHub, usage_changed_event};
use crate::sweep::{LeftoverSweep, OrphanSweep, SharedLedger};

const FALLBACK_HOST_NAME: &str = "localhost";

/// The adapters and use-case services that request handlers will use.
pub struct Services {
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
    pub secret: SecretServices,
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
    /// Makes and removes the office settings files of `claude` sessions
    /// (0024).
    pub hook_files: StatusHookFiles,
    pub hook_reports: Option<Arc<dyn crate::server::HookReportSink>>,
    /// Takes the status line bodies that passed the endpoint's checks (0054).
    /// The usage service sets it; until then they are dropped.
    pub status_line_sink: Option<Arc<dyn crate::server::StatusLineSink>>,
    /// The usage service: reads, state, and the reading interface (0054).
    pub usage: UsageService,
    /// The current agent names, for the usage requests (0054).
    pub usage_agent_names: Arc<dyn AgentNames>,
    /// The usage history, for the usage requests (0054).
    pub usage_store: Arc<dyn UsageStore>,
}

/// Ends the task deliveries that a crash left open and records the cut-off in
/// the sender's and the target's action records (0052 D13, FR-010). It runs
/// before any agent starts. A failure goes to the log and the server starts
/// anyway.
fn cut_off_open_deliveries(tasks: &dyn TaskStore, journal: &ActionJournal, log: &ServerLog) {
    let open = match tasks.open_deliveries() {
        Ok(open) => open,
        Err(error) => {
            log.error(&format!("could not read the open task deliveries: {error}"));
            return;
        }
    };
    let cut_off = open
        .iter()
        .filter(|delivery| cut_off_delivery(tasks, journal, delivery, log))
        .count();
    log.info(&format!("task deliveries cut off at start: {cut_off}"));
}

/// True when the row ended with `cut_off` and both records say so.
fn cut_off_delivery(
    tasks: &dyn TaskStore,
    journal: &ActionJournal,
    delivery: &TaskDelivery,
    log: &ServerLog,
) -> bool {
    match tasks.end_delivery(delivery.id, DeliveryEnd::CutOff, SystemClock.now()) {
        Ok(true) => {}
        Ok(false) => return false,
        Err(error) => {
            log.error(&format!(
                "could not end the task delivery of {}: {error}",
                delivery.task_id
            ));
            return false;
        }
    }
    let _actor = ActorScope::enter(Actor::Agent(delivery.sender_id));
    let detail = format!("task {}", delivery.task_id);
    for agent_id in [delivery.sender_id, delivery.target_id] {
        if let Err(error) =
            journal.record_detailed(agent_id, AgentAction::TaskCutOff, None, Some(&detail))
        {
            log.error(&format!(
                "could not record the cut-off of task {}: {error}",
                delivery.task_id
            ));
        }
    }
    true
}

/// Runs each module's migrations, every module on its own ledger.
///
/// # Errors
/// The first migration that fails.
fn migrate_modules(connection: &mut rusqlite::Connection) -> Result<(), StartupError> {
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
    run_migrations(connection, USAGE_LEDGER_TABLE, USAGE_SCRIPTS, &[])?;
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
    migrate_modules(&mut connection)?;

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
    let startup_settings = settings.load()?;
    let storage_alerts = StorageAlerts::new(log.clone());
    let redactor = Arc::new(SecretRedactor::new());
    let terminal = build_terminal_services(
        config,
        &startup_settings,
        login,
        &storage_alerts,
        Arc::clone(&redactor) as Arc<dyn TextRedactor>,
    )?;
    let events = EventHub::new();
    let access = build_access_services(config)?;
    let (usage, usage_store) = start_usage_service(&connection, &storage_alerts, &events);
    let hook_files = StatusHookFiles::new(
        config.hooks_folder_path(),
        access.hook_secrets.clone(),
        Arc::new(SettingsRepository::new(connection.clone())),
        log.clone(),
    );
    // No session runs yet, so no file in the folder belongs to one.
    hook_files.sweep_stale();
    let agent_calls = AgentCalls {
        store: access.agent_calls.clone(),
        helper: CallHelper {
            server_binary: std::env::current_exe()
                .map_err(StartupError::ServerPath)?
                .display()
                .to_string(),
            server_file: config.server_file_path().display().to_string(),
        },
        hook_files: hook_files.clone(),
        usage: usage.clone(),
    };
    let agent = build_agent_services(
        &connection,
        machine.id,
        &terminal,
        &storage_alerts,
        attribution,
        log,
        agent_calls,
    );
    cut_off_open_deliveries(&*agent.tasks, &agent.journal, log);
    // The bridges read the agent name through the agent module's own store
    // adapter; the repository is only a handle on the connection.
    let agent_bridge_store: Arc<dyn agent_application::common::interfaces::AgentStore> =
        Arc::new(AgentRepository::new(connection.clone()));
    let notification =
        build_notification_services(connection.handle(), Arc::clone(&agent_bridge_store));
    let needs_you_bridge = NeedsYouBridge::new(
        notification.needs_you.clone(),
        Arc::clone(&agent_bridge_store),
        events.clone(),
        storage_alerts.clone(),
        log.clone(),
    );
    // Items of agents deleted while the server was down would never clear.
    needs_you_bridge.forget_deleted_agents();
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
    let hierarchy = build_hierarchy_services(
        &connection,
        &agent,
        &terminal,
        &storage_alerts,
        log,
        &events,
        &notification_bridge,
        &needs_you_bridge,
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
    let secret = build_secret_services(
        &connection,
        config,
        Arc::clone(&agent_bridge_store),
        redactor,
    );
    let session_processes = Arc::new(SessionProcessRepository::new(connection.clone()));
    let schedule = build_schedule_services(&connection, Arc::clone(&agent.settings), log);
    let board_directory = BoardDirectory::new(
        Arc::clone(&agent_bridge_store),
        Arc::new(ProjectRepository::new(connection.clone())),
    );
    let board = build_board_services(connection.handle(), Arc::new(board_directory));
    let services = Services {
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
        secret,
        notification_bridge,
        needs_you_bridge,
        usage_agent_names: Arc::new(StoreAgentNames::new(Arc::clone(&agent_bridge_store))),
        agent_bridge_store,
        orphan_sweep,
        session_processes,
        hook_files,
        hook_reports: None,
        status_line_sink: Some(Arc::new(usage.clone())),
        usage,
        usage_store,
    };
    connect_sleep_gate(&services);
    Ok(services)
}

/// Starts the usage service over the shared database and returns it with its
/// store. A store failure goes to the storage alerts, and a change reaches
/// the clients as `usage.changed`.
fn start_usage_service(
    connection: &SharedConnection,
    alerts: &StorageAlerts,
    events: &EventHub,
) -> (UsageService, Arc<dyn UsageStore>) {
    let hub = events.clone();
    let store = Arc::new(UsageRepository::new(connection.handle()));
    // Before the worker: no session of the last server is still running.
    if let Err(error) = store.close_open_sessions() {
        alerts.report_disk_failure(&format!("open usage sessions cannot be closed: {error}"));
    }
    let alerts = alerts.clone();
    let service = UsageService::start(UsageServiceParts::new(
        Arc::clone(&store) as Arc<dyn UsageStore>,
        Arc::new(SystemClock),
        Arc::new(move |agent_id| hub.publish(&usage_changed_event(agent_id))),
        Arc::new(move |message| alerts.report_disk_failure(message)),
    ));
    (service, store)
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
