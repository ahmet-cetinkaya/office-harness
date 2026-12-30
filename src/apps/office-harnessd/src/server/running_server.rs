// SPDX-License-Identifier: AGPL-3.0-or-later

use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use access_application::common::interfaces::NonceSource;
use access_infrastructure::services::RandomNonceSource;
use axum::Router;
use schedule_application::common::interfaces::AgentCapSource;
use schedule_application::services::{ScheduleService, ScheduleServicePorts};
use schedule_presentation::ScheduleHandlers;
use tokio::net::TcpListener;
use tokio::sync::{Semaphore, watch};

use super::agent_call::recorded_and_published;
use super::agent_requests::AgentGateway;
use super::answer_requests::AnswerGateway;
use super::archive_guard::ArchiveGuard;
use super::board_requests::BoardGateway;
use super::dispatcher::Dispatcher;
use super::event_hub::EventHub;
use super::hierarchy_requests::HierarchyGateway;
use super::hold_requests::HoldGateway;
use super::hook_events::hook_changed_event;
use super::hook_requests::{HookGateway, HookReportSink};
use super::idle_sleep_run::IdleSleeper;
use super::keep_awake_ends::KeepAwakeEnds;
use super::keep_awake_rules::Timing;
use super::keep_awake_run::{KeepAwakeLoop, now_millis};
use super::keep_awake_state::KeepAwakeStates;
use super::meaning_run::spawn_meaning_run;
use super::memory_check_run::MemoryChecker;
use super::memory_review_run::spawn_review_watch;
use super::notification_requests::NotificationGateway;
use super::office_backup_requests::OfficeBackupGateway;
use super::options_retry_run::{GatewayRetries, spawn_options_retries};
use super::pending_own_change::apply_pending_own_change;
use super::process_scan::spawn_process_scan;
use super::protection_requests::ProtectionGateway;
use super::references_requests::ReferencesGateway;
use super::restart_signal::RestartSignal;
use super::resume_requests::ResumeGateway;
use super::resume_run::{OfficeLabels, OfficeStarts, ResumeContext};
use super::router::build_router;
use super::schedule_reach::TreeScheduleReach;
use super::schedule_requests::ScheduleGateway;
use super::schedule_run::{RunnerParts, ScheduleRunner};
use super::secret_requests::SecretGateway;
use super::server_error::ServerError;
use super::server_file::write_server_file;
use super::server_options::ServerOptions;
use super::server_state::ServerState;
use super::startup_report::StartupReporter;
use super::temp_requests::TempGateway;
use super::temp_run::{QuietBoard, TempWatcher, WatcherParts};
use super::template_requests::TemplateGateway;
use super::terminal_requests::TerminalGateway;
use super::waiting_requests::WaitingGateway;
use crate::bootstrap::{
    AgentCommandCheck, ServerLog, Services, TreeParentCheck, restore_kept_entries,
};
use crate::bridges::{
    AgentLineBridge, AgentStatusBridge, AnswerBridge, AnswerServices, AnswerWake, BoardJournal,
    DefinitionAgentSettings, DirectiveWakeServices, DirectiveWakeSettler, HookStatusBridge,
    OptionsRetry, PersonRefusalJournal, ReferencesBridge, ReferencesServices, ReviewServices,
    ReviewedMemoriesBridge, ScheduleBridge, ScheduleParts, ScheduleTime, ScreenAsks, SecretJournal,
    SharedScheduleTime, StructureAgentSettings, SystemClock, SystemScheduleTime, TempEnder,
    TempEndings, TempHooks, TempLedger, WakeRecorder,
};
use crate::config::Config;
use crate::sweep::SweepGate;
use notification_presentation::DocumentHandlers;

/// The loopback WebSocket server, bound and announced in `server.json` but
/// not yet serving.
pub struct Server {
    listener: TcpListener,
    address: SocketAddr,
    state: ServerState,
    shutdown: watch::Sender<bool>,
    announcement_path: PathBuf,
}

/// Starts the tasks that turn terminal events into statuses, lines, and
/// notifications.
fn spawn_terminal_bridges(
    services: &Services,
    events: &EventHub,
    log: &ServerLog,
) -> Arc<dyn HookReportSink> {
    let screen_asks = ScreenAsks {
        change_status: services.agent.change_status.clone(),
        runtime: Arc::clone(&services.terminal.runtime),
        hub: events.clone(),
        alerts: services.storage_alerts.clone(),
        hooks: services.terminal.hook_sessions.clone(),
        waits: services.terminal.person_input.wait_tracker().clone(),
        notices: Arc::new(services.notification_bridge.clone()),
    };
    // Built first: the terminal bridge applies program status reports through it.
    let hook_bridge = HookStatusBridge {
        change_status: services.agent.change_status.clone(),
        runtime: Arc::clone(&services.terminal.runtime),
        hub: events.clone(),
        order: Arc::clone(&services.agent.status_order),
        alerts: services.storage_alerts.clone(),
        hooks: services.terminal.hook_sessions.clone(),
        notifications: services.notification_bridge.clone(),
        screen_asks: screen_asks.clone(),
        name_checks: services.hierarchy.task_name_checks.clone(),
    };
    let hook_queue = hook_bridge
        .clone()
        .spawn(services.terminal.person_input.wait_tracker());
    AgentStatusBridge {
        change_status: services.agent.change_status.clone(),
        end_session: services.agent.end_session.clone(),
        runtime: Arc::clone(&services.terminal.runtime),
        hub: events.clone(),
        order: Arc::clone(&services.agent.status_order),
        alerts: services.storage_alerts.clone(),
        log: log.clone(),
        calls: services.access.agent_calls.clone(),
        sign_in_ends: services.terminal.sign_in_ends.clone(),
        journal: services.agent.journal.clone(),
        waits: services.terminal.person_input.wait_tracker().clone(),
        hooks: services.terminal.hook_sessions.clone(),
        hook_launch: services.hook_launch.clone(),
        instructions: services.instructions.clone(),
        program_status: Arc::new(hook_bridge),
        screen_asks,
        options_retry: Some(OptionsRetry {
            pending: services.terminal.pending_retries.clone(),
            agents: Arc::clone(&services.agent_bridge_store),
            sessions: Arc::clone(&services.agent.sessions),
            gate: services.agent.sign_in_checks.hook_options().clone(),
            briefing_option: services.agent.sign_in_checks.briefing_option().clone(),
            runtime: Arc::clone(&services.terminal.runtime),
            stopping: Arc::clone(&services.agent.stopping),
            person_input: services.terminal.person_input.clone(),
        }),
        briefing_gifts: Some(services.agent.sign_in_checks.briefing_gifts().clone()),
    }
    .spawn(services.terminal.events.subscribe());
    services
        .confinement
        .follow_session_ends(services.terminal.events.subscribe());
    AgentLineBridge::new(services.terminal.events.clone(), events.clone())
        .spawn(services.terminal.events.subscribe_lines());
    services.notification_bridge.clone().spawn(
        services.events.subscribe(),
        services.terminal.events.subscribe(),
    );
    let hook_events = events.clone();
    services
        .terminal
        .hook_sessions
        .on_change(move |agent_id, state| {
            hook_events.publish(&hook_changed_event(agent_id, state.as_ref()));
        });
    hook_queue
}

/// What the agent gateway needs to own the retries without the status
/// options (0057 D11).
fn gateway_retries(services: &Services) -> GatewayRetries {
    GatewayRetries {
        pending: services.terminal.pending_retries.clone(),
        change_status: services.agent.change_status.clone(),
        gate: services.agent.sign_in_checks.hook_options().clone(),
        briefing_option: services.agent.sign_in_checks.briefing_option().clone(),
        agents: Arc::clone(&services.agent_bridge_store),
        sessions: Arc::clone(&services.agent.sessions),
    }
}

/// What a bulk resume and a wake need after their request was answered: they
/// start through the agent gateway, so every start keeps the status order and
/// the action record.
fn resume_context(
    services: &Services,
    agents: &AgentGateway,
    events: &EventHub,
    check_period: Duration,
) -> ResumeContext {
    let recorder = wake_recorder(services, events);
    ResumeContext {
        agents: agents.clone(),
        store: Arc::clone(&services.agent_bridge_store),
        processes: Arc::clone(&services.session_processes),
        holds: Arc::clone(&services.hierarchy.holds),
        events: events.clone(),
        alerts: services.storage_alerts.clone(),
        check_period,
        labels: services.hierarchy.schedule_labels.clone(),
        guard: services.hierarchy.resume_guard.clone(),
        book: services.hierarchy.wake_book.clone(),
        settler: Arc::new(DirectiveWakeSettler::new(
            &services.hierarchy.send_directive,
            recorder.clone(),
        )),
        sessions: Arc::clone(&services.agent.sessions),
        recorder,
        office_labels: OfficeLabels::default(),
        office_starts: OfficeStarts::default(),
    }
}

/// The loop that keeps each CEO with the switch on awake (0088).
fn keep_awake_loop(
    services: &Services,
    context: &ResumeContext,
    resume: &ResumeGateway,
    sweep_gate: &SweepGate,
    log: &ServerLog,
    options: &ServerOptions,
    states: KeepAwakeStates,
) -> KeepAwakeLoop {
    KeepAwakeLoop::new(
        context.clone(),
        resume.clone(),
        Arc::clone(&services.hierarchy.tree),
        services.notification_bridge.clone(),
        sweep_gate.clone(),
        options.keep_awake_tick,
        Timing {
            waits: *options.keep_awake_waits,
            healthy_run: options.keep_awake_healthy_run,
            check_period: options.resume_check_period,
        },
        log.clone(),
        states,
        StartupReporter::new(
            Arc::clone(&services.hierarchy.send_directive),
            services.secret.redactor.clone(),
            Arc::clone(&services.agent.tasks),
            Arc::clone(&services.hierarchy.tree),
            kernel::Timestamp::from_unix_millis(now_millis()),
        ),
    )
}

/// Writes the wake entries that the agent module does not write (0059/D10).
fn wake_recorder(services: &Services, events: &EventHub) -> WakeRecorder {
    WakeRecorder {
        journal: services.agent.journal.clone(),
        events: events.clone(),
        alerts: services.storage_alerts.clone(),
        labels: services.hierarchy.schedule_labels.clone(),
    }
}

/// Connects the runner that wakes a receiver for a directive or a report: the
/// queue was built before the services that start a wake.
fn connect_directive_wakes(services: &Services, context: &ResumeContext, events: &EventHub) {
    services
        .hierarchy
        .directive_wakes
        .connect(DirectiveWakeServices {
            resume: context.clone(),
            handler: &services.hierarchy.send_directive,
            tree: Arc::clone(&services.hierarchy.tree),
            sleeping: services.agent.sleep_gate.sleeping(),
            recorder: wake_recorder(services, events),
        });
}

/// The reviews of the memories, over the queue and the wakes (0101/FR-009).
fn connect_reviews(services: &Services, context: &ResumeContext, time: &'static dyn ScheduleTime) {
    let hierarchy = &services.hierarchy;
    let reviews = &services.memory.reviews;
    hierarchy.person_messages.connect_reviews(reviews.clone());
    reviews.connect(ReviewServices {
        handler: Arc::clone(&hierarchy.send_directive),
        agents: Arc::clone(&services.agent_bridge_store),
        status_order: Arc::clone(&services.agent.status_order),
        sleeping: services.agent.sleep_gate.sleeping(),
        wakes: hierarchy.wake_book.clone(),
        wake: AnswerWake::new(
            context.clone(),
            Arc::clone(&hierarchy.send_directive),
            services.needs_you_bridge.clone(),
        ),
        journal: hierarchy.directive_journal.as_ref().clone(),
        time,
    });
}

/// The bulk resume of 0013 over `context`.
fn resume_gateway(services: &Services, context: ResumeContext) -> ResumeGateway {
    ResumeGateway::new(context, Arc::clone(&services.hierarchy.tree))
}

/// The scheduler, the run executor, and the user's `schedule.*` requests
/// (0025). The executor wakes and removes agents through the agent gateway,
/// which tells it about each delete.
#[allow(
    clippy::too_many_arguments,
    reason = "the schedule wiring joins the agent, hierarchy, notification, and sweep services"
)]
fn schedule_gateway(
    services: &Services,
    agents: &AgentGateway,
    hierarchy: &HierarchyGateway,
    context: ResumeContext,
    sweep_gate: &SweepGate,
    events: &EventHub,
    log: &ServerLog,
    options: &ServerOptions,
    stopping: &watch::Receiver<bool>,
) -> ScheduleGateway {
    let time: &'static dyn ScheduleTime = options.schedule_time.unwrap_or(&SystemScheduleTime);
    let store = Arc::clone(&services.schedule.store);
    let memories = Arc::new(ReviewedMemoriesBridge::new(
        Arc::clone(&services.memory.reach),
        Arc::clone(&services.agent_bridge_store),
    ));
    let bridge = ScheduleBridge::new(ScheduleParts {
        store: Arc::clone(&store),
        agents: Arc::clone(&services.agent_bridge_store),
        tree: Arc::clone(&services.hierarchy.tree),
        holds: Arc::clone(&services.hierarchy.holds),
        directives: Arc::clone(&services.hierarchy.send_directive),
        resume: context,
        worktrees: Arc::clone(&services.terminal.worktrees),
        sleeping: services.agent.sleep_gate.sleeping(),
        journal: services.agent.journal.clone(),
        notifications: services.notification_bridge.clone(),
        events: events.clone(),
        alerts: services.storage_alerts.clone(),
        labels: services.hierarchy.schedule_labels.clone(),
        cap: Arc::clone(&services.schedule.cap),
        agent_cap: Arc::clone(&services.schedule.agent_settings) as Arc<dyn AgentCapSource>,
        agent_settings: Arc::clone(&services.schedule.agent_settings),
        parents: Arc::new(TreeParentCheck::new(
            Arc::clone(&services.hierarchy.tree),
            Arc::clone(&services.agent_bridge_store),
        )),
        commands: Arc::new(AgentCommandCheck),
        memories: Arc::clone(&memories),
        reviews: Arc::clone(&services.memory.reviews),
        memory_news: services.memory.news.clone(),
        time,
        stopping: stopping.clone(),
        runtime: tokio::runtime::Handle::current(),
        log: log.clone(),
    });
    services
        .hierarchy
        .scheduled_outcomes
        .connect(Arc::new(bridge.clone()));
    agents.connect_schedules(bridge.clone());
    hierarchy.connect_schedules(bridge.clone());
    // After the bridge can settle runs and before the runner or any request
    // can start one: the kept entries and their runs are settled once here.
    recorded_and_published(events, || {
        restore_kept_entries(services, &bridge, events, log);
    });
    // The askers hear of these through their queues, so this waits for the
    // kept entries: a line queued earlier would be restored a second time.
    services.needs_you_bridge.stale_interrupted_confirmations();
    services
        .needs_you_bridge
        .stale_confirmations_of_deleted_agents();
    // A delete or a move that the last run missed switches its schedules off now.
    bridge.forget_removed_targets();
    ScheduleRunner::new(RunnerParts {
        bridge: bridge.clone(),
        store: Arc::clone(&store),
        cap: Arc::clone(&services.schedule.cap),
        notifications: services.notification_bridge.clone(),
        time,
        gate: sweep_gate.clone(),
        tick: options.schedule_tick,
        log: log.clone(),
    })
    .spawn(stopping.clone());
    let service = ScheduleService::new(ScheduleServicePorts {
        store: Arc::clone(&store),
        clock: Arc::new(SharedScheduleTime(time)),
        cap: Arc::clone(&services.schedule.cap),
        agent_cap: Arc::clone(&services.schedule.agent_settings) as Arc<dyn AgentCapSource>,
        reach: Arc::new(TreeScheduleReach::new(Arc::clone(&services.hierarchy.tree))),
        targets: Arc::new(bridge.clone()),
        parents: Arc::new(TreeParentCheck::new(
            Arc::clone(&services.hierarchy.tree),
            Arc::clone(&services.agent_bridge_store),
        )),
        commands: Arc::new(AgentCommandCheck),
        memories,
        zone: Arc::new(SharedScheduleTime(time)),
    });
    ScheduleGateway::new(
        Arc::new(ScheduleHandlers::new(service, Arc::new(bridge.clone()))),
        bridge,
        store,
        Arc::clone(&services.agent_bridge_store),
        services.agent.journal.clone(),
        events.clone(),
        services.storage_alerts.clone(),
    )
}

/// The idle sleep task of 0018: it sleeps through the agent gateway, so
/// every sleep keeps the status order and the action record.
fn idle_sleeper(
    services: &Services,
    agents: &AgentGateway,
    log: &ServerLog,
    options: &ServerOptions,
) -> IdleSleeper {
    IdleSleeper::new(
        Arc::clone(&services.agent.sleep_gate),
        Arc::clone(&services.agent.settings),
        Arc::clone(&services.agent_bridge_store),
        agents.clone(),
        options.idle_sleep_tick,
        options.idle_sleep_minute,
        log.clone(),
    )
}

/// What the agent gateway and the temp ender share (0020): the ending set,
/// the ledger of finished entries, and the stores they read.
fn temp_hooks(services: &Services, events: &EventHub) -> TempHooks {
    TempHooks {
        endings: TempEndings::new(
            Arc::clone(&services.agent_bridge_store),
            Arc::clone(&services.agent.sessions),
        ),
        ledger: TempLedger::new(
            Arc::clone(&services.agent.finished_temps),
            services.agent.journal.clone(),
            Arc::new(SystemClock),
            events.clone(),
            services.storage_alerts.clone(),
        ),
        directives: Arc::clone(&services.hierarchy.send_directive),
        agents: Arc::clone(&services.agent_bridge_store),
    }
}

/// The temp watcher of 0020: it ends temps through the ender, which runs
/// every stop and delete through the agent gateway.
fn temp_watcher(
    services: &Services,
    ender: &TempEnder,
    hooks: &TempHooks,
    board: &QuietBoard,
    log: &ServerLog,
    options: &ServerOptions,
) -> TempWatcher {
    TempWatcher::new(WatcherParts {
        agents: Arc::clone(&services.agent_bridge_store),
        sessions: Arc::clone(&services.agent.sessions),
        settings: Arc::clone(&services.agent.settings),
        actions: services.agent.actions.clone(),
        status_order: Arc::clone(&services.agent.status_order),
        gate: Arc::clone(&services.agent.sleep_gate),
        endings: hooks.endings.clone(),
        ender: ender.clone(),
        board: board.clone(),
        tick: options.temp_tick,
        minute: options.temp_minute,
        log: log.clone(),
    })
}

/// The temp watcher and the user's `temp.*` requests (0020): both end temps
/// through one ender, which runs every stop and delete through the agent
/// gateway.
fn temp_gateway(
    services: &Services,
    agents: &AgentGateway,
    hooks: &TempHooks,
    log: &ServerLog,
    options: &ServerOptions,
    stopping: &watch::Receiver<bool>,
) -> TempGateway {
    let ender = TempEnder::new(
        agents.clone(),
        hooks.clone(),
        Arc::clone(&services.hierarchy.tree),
        Arc::clone(&services.terminal.worktrees),
        services.notification_bridge.clone(),
        log.clone(),
    );
    let board = QuietBoard::default();
    temp_watcher(services, &ender, hooks, &board, log, options).spawn(stopping.clone());
    TempGateway::new(
        ender,
        Arc::clone(&services.agent_bridge_store),
        Arc::clone(&services.agent.finished_temps),
        Arc::new(hooks.ledger.clone()),
        Arc::clone(&services.hierarchy.tree),
        board,
        services.storage_alerts.clone(),
    )
}

/// The terminal requests of a user client, over the terminal services.
fn terminal_gateway(services: &Services) -> Arc<TerminalGateway> {
    Arc::new(TerminalGateway::new(
        services.terminal.handlers.clone(),
        services.agent.saved_outputs.clone(),
        services.terminal.person_input.clone(),
        archive_guard(services),
    ))
}

fn archive_guard(services: &Services) -> ArchiveGuard {
    ArchiveGuard::new(
        services.hierarchy.archiving.clone(),
        services.agent.agent_reader.clone(),
        Arc::clone(&services.hierarchy.tree),
    )
}

/// The user's `notification.*` and `needs_you.*` requests.
fn notification_gateway(services: &Services) -> NotificationGateway {
    NotificationGateway::new(
        Arc::new(services.notification.handlers.clone()),
        services.needs_you_bridge.clone(),
        DocumentHandlers::new(
            services.notification.documents.clone(),
            services.secret.redactor.clone(),
        ),
    )
}

/// The user's `needs_you.answer` request.
fn answer_gateway(services: &Services, log: &ServerLog, context: ResumeContext) -> AnswerGateway {
    let sleeping = services.agent.sleep_gate.sleeping();
    let wake = AnswerWake::new(
        context,
        Arc::clone(&services.hierarchy.send_directive),
        services.needs_you_bridge.clone(),
    );
    AnswerGateway::new(AnswerBridge::new(AnswerServices {
        handler: Arc::clone(&services.hierarchy.send_directive),
        needs_you: services.needs_you_bridge.clone(),
        sessions: Arc::clone(&services.agent.current_sessions),
        agents: Arc::clone(&services.agent_bridge_store),
        status_order: Arc::clone(&services.agent.status_order),
        outcomes: services.hierarchy.answer_outcomes.clone(),
        wake,
        sleeping,
        alerts: services.storage_alerts.clone(),
        log: log.clone(),
    }))
}

/// The user's `agent.references.send` request.
fn references_gateway(
    services: &Services,
    log: &ServerLog,
    context: ResumeContext,
) -> ReferencesGateway {
    let wake = AnswerWake::new(
        context,
        Arc::clone(&services.hierarchy.send_directive),
        services.needs_you_bridge.clone(),
    );
    ReferencesGateway::new(ReferencesBridge::new(ReferencesServices {
        handler: Arc::clone(&services.hierarchy.send_directive),
        agents: Arc::clone(&services.agent_bridge_store),
        file_view: services.agent.handlers.use_cases().file_view.clone(),
        status_order: Arc::clone(&services.agent.status_order),
        outcomes: services.hierarchy.reference_outcomes.clone(),
        wake,
        sleeping: services.agent.sleep_gate.sleeping(),
        log: log.clone(),
    }))
}

fn hierarchy_gateway(services: &Services, events: &EventHub) -> HierarchyGateway {
    HierarchyGateway::new(
        Arc::clone(&services.hierarchy.handlers),
        services.agent.agent_reader.clone(),
        Arc::clone(&services.hierarchy.holds),
        Arc::clone(&services.hierarchy.tree),
        events.clone(),
        (
            services.storage_alerts.clone(),
            Arc::clone(&services.memory.scopes),
        ),
    )
    .with_archive_effects(
        Arc::clone(&services.agent.status_order),
        services.needs_you_bridge.clone(),
        Arc::clone(&services.hierarchy.send_directive),
    )
}

/// The report endpoint of 0024: the sink of the terminal bridges, unless a
/// test brings its own.
fn hook_gateway(services: &Services, sink: Arc<dyn HookReportSink>) -> HookGateway {
    HookGateway::new(
        services.access.hook_secrets.clone(),
        services.hook_reports.clone().unwrap_or(sink),
    )
}

/// The `secret.*` requests of the person and of agents (0026). Grants of
/// agents that were deleted while the server was down go at once.
fn secret_gateway(services: &Services, events: &EventHub) -> SecretGateway {
    let gateway = SecretGateway::new(
        Arc::clone(&services.secret.service),
        SecretJournal::new(
            services.agent.record_action.clone(),
            events.clone(),
            services.storage_alerts.clone(),
        ),
        events.clone(),
        (
            Arc::clone(&services.hierarchy.holds),
            Arc::clone(&services.hierarchy.tree),
        ),
        Arc::clone(&services.secret.redactor),
        services.storage_alerts.clone(),
    );
    gateway.forget_deleted_agents();
    gateway
}

/// Writes the deletes of cards by agents into the action record (0030).
fn board_journal(services: &Services) -> Arc<BoardJournal> {
    Arc::new(BoardJournal::new(
        services.agent.record_action.clone(),
        services.events.clone(),
        services.storage_alerts.clone(),
    ))
}

/// The user's `template.*` requests, over the template services.
fn template_gateway(services: &Services) -> TemplateGateway {
    TemplateGateway::new(
        Arc::clone(&services.template.handlers),
        Arc::clone(&services.template.create),
        services.events.clone(),
        services.storage_alerts.clone(),
    )
}

/// The user's `board.*` requests, over the board services. A crash between
/// a delete and its clear leaves a link behind, so the gateway clears the
/// links to what is gone once at start (0029/FR-003).
fn board_gateway(services: &Services, log: &ServerLog) -> BoardGateway {
    let gateway = BoardGateway::new(
        Arc::clone(&services.board.handlers),
        Arc::clone(&services.board.files),
        services.data_folder.clone(),
        services.events.clone(),
        services.storage_alerts.clone(),
        log.clone(),
    );
    gateway.forget_gone_links();
    gateway
}

impl Server {
    /// Startup steps 7 and 8: binds `127.0.0.1` on a free port and writes
    /// `server.json`. The server never binds another interface.
    ///
    /// # Errors
    /// The bind, the start nonce, or the file write failed.
    pub async fn bind(
        config: &Config,
        services: &Services,
        log: &ServerLog,
        options: ServerOptions,
    ) -> Result<Self, ServerError> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(ServerError::Bind)?;
        let address = listener.local_addr().map_err(ServerError::Bind)?;
        let port = address.port();
        services.hook_launch.set_port(port);
        let start_nonce = RandomNonceSource
            .next_nonce()
            .map_err(ServerError::StartNonce)?;
        let announcement_path = config.server_file_path();
        write_server_file(
            &announcement_path,
            port,
            start_nonce.as_str(),
            config.layout,
        )
        .map_err(ServerError::ServerFile)?;

        Ok(Self::assemble(
            listener,
            address,
            announcement_path,
            services,
            log,
            options,
        ))
    }

    /// Everything after the bind: the gateways, the watchers, and the state
    /// that every connection shares. It blocks on nothing, so it stays out of
    /// the future of `bind`.
    #[allow(
        clippy::too_many_lines,
        reason = "it wires every gateway of the server into one state"
    )]
    fn assemble(
        listener: TcpListener,
        address: SocketAddr,
        announcement_path: PathBuf,
        services: &Services,
        log: &ServerLog,
        options: ServerOptions,
    ) -> Self {
        services
            .terminal
            .person_input
            .wait_tracker()
            .set_work_bound_extra(options.work_bound_extra);
        services
            .terminal
            .person_input
            .set_typing_pause(options.person_typing_pause);
        services
            .terminal
            .hook_sessions
            .set_silent_channel_gives_up(options.silent_status_channel_gives_up);
        let events = services.events.clone();
        events.forward_storage_alerts(services.storage_alerts.subscribe(), log.clone());
        let hook_sink = spawn_terminal_bridges(services, &events, log);
        let temp_hooks = temp_hooks(services, &events);
        let holds = HoldGateway::new(
            Arc::clone(&services.hierarchy.holds),
            Arc::clone(&services.agent_bridge_store),
            services.agent.office_actions.clone(),
            events.clone(),
            services.storage_alerts.clone(),
        );
        let secrets = secret_gateway(services, &events);
        let board = board_gateway(services, log);
        let sweep_gate = services.orphan_sweep.gate();
        let keep_awake_states = KeepAwakeStates::default();
        events.connect_keep_awake_states(keep_awake_states.clone());
        let agents = AgentGateway::new(
            Arc::clone(&services.agent.handlers),
            services.agent.audit.clone(),
            events.clone(),
            services.storage_alerts.clone(),
            Arc::clone(&services.agent.status_order),
            Arc::clone(&services.agent.task_order),
            Arc::clone(&services.agent.stopping),
            services.terminal.events.clone(),
            Arc::clone(&services.terminal.runtime),
            Arc::clone(&services.hierarchy.tree),
            holds.clone(),
            services.needs_you_bridge.clone(),
        )
        .with_secrets(secrets.clone())
        .with_board(board.clone())
        .with_memory(Arc::clone(&services.memory.scopes))
        .with_person_refusals(PersonRefusalJournal::new(
            services.agent.record_action.clone(),
            events.clone(),
            services.storage_alerts.clone(),
        ))
        .with_sweep_gate(sweep_gate.clone())
        .with_sign_in_checks(services.agent.sign_in_checks.clone())
        .with_session_names(services.hierarchy.session_names.clone())
        .with_temps(temp_hooks.clone())
        .with_hook_sessions(services.terminal.hook_sessions.clone())
        .with_keep_awake_states(keep_awake_states.clone())
        .with_options_retries(gateway_retries(services));
        spawn_options_retries(
            agents.clone(),
            gateway_retries(services),
            Arc::clone(&services.terminal.runtime),
        );
        let hierarchy = hierarchy_gateway(services, &events).with_pending_changes(agents.clone());
        let context = resume_context(services, &agents, &events, options.resume_check_period);
        connect_directive_wakes(services, &context, &events);
        services
            .notification_bridge
            .connect_retried_ends(Arc::new(KeepAwakeEnds::new(
                &context,
                Arc::clone(&services.hierarchy.tree),
                log.clone(),
            )));
        let resume = resume_gateway(services, context.clone()).with_sweep_gate(sweep_gate.clone());
        let (shutdown, stopping) = watch::channel(false);
        spawn_process_scan(
            services.agent.process_recorder.clone(),
            stopping.clone(),
            log.clone(),
        );
        services.orphan_sweep.spawn(&events);
        let sleeper = idle_sleeper(services, &agents, log, &options);
        agents.connect_idle_setting(sleeper.setting());
        services.backup.idle_time.connect(sleeper.setting());
        sleeper.spawn(stopping.clone());
        let time = options.schedule_time.unwrap_or(&SystemScheduleTime);
        MemoryChecker::new(&services.memory, time, log.clone())
            .spawn(options.memory_check_tick, stopping.clone());
        let meaning = &services.memory.meaning;
        meaning.connect_options(options.meaning);
        spawn_meaning_run(Arc::clone(meaning), events.subscribe(), stopping.clone());
        connect_reviews(services, &context, time);
        spawn_review_watch(
            Arc::clone(&services.memory.reviews),
            events.subscribe(),
            stopping.clone(),
        );
        keep_awake_loop(
            services,
            &context,
            &resume,
            &sweep_gate,
            log,
            &options,
            keep_awake_states.clone(),
        )
        .spawn(stopping.clone());
        let temps = temp_gateway(services, &agents, &temp_hooks, log, &options, &stopping);
        let schedules = schedule_gateway(
            services,
            &agents,
            &hierarchy,
            context.clone(),
            &sweep_gate,
            &events,
            log,
            &options,
            &stopping,
        );
        let max_handshakes = options.max_concurrent_handshakes;
        let state = ServerState {
            port: address.port(),
            options,
            authentication: services.access.authentication.clone(),
            agent_authentication: services.access.agent_authentication.clone(),
            dispatcher: Arc::new(Dispatcher::new(services.access.handlers.clone())),
            terminals: terminal_gateway(services),
            agents,
            hierarchy,
            holds,
            hold_service: Arc::clone(&services.hierarchy.holds),
            send_directive: Arc::clone(&services.hierarchy.send_directive),
            send_report: Arc::clone(&services.hierarchy.send_report),
            hierarchy_tree: Arc::clone(&services.hierarchy.tree),
            briefing: services.briefing.clone(),
            archive_guard: archive_guard(services),
            agent_files: services.agent.handlers.use_cases().file_view.clone(),
            directive_journal: Arc::clone(&services.hierarchy.directive_journal),
            hooks: hook_gateway(services, hook_sink),
            session_names: services.hierarchy.session_names.clone(),
            notification: notification_gateway(services),
            answer: answer_gateway(services, log, context.clone()),
            references: references_gateway(services, log, context.clone()),
            office_backup: OfficeBackupGateway::new(
                Arc::clone(&services.backup.handlers),
                services.storage_alerts.clone(),
            ),
            protection: ProtectionGateway::new(Arc::clone(&services.confinement)),
            secrets,
            redactor: Arc::clone(&services.terminal.redactor),
            templates: template_gateway(services),
            resume,
            temps,
            documents: Arc::clone(&services.documents),
            schedules,
            schedule_agent_settings: Arc::clone(&services.schedule.agent_settings),
            definition_agent_settings: Arc::new(DefinitionAgentSettings::new(
                Arc::clone(&services.agent.settings),
                log.clone(),
            )),
            structure_agent_settings: Arc::new(StructureAgentSettings::new(
                Arc::clone(&services.agent.settings),
                log.clone(),
            )),
            definition_turn: Arc::default(),
            notifications: Arc::new(services.notification_bridge.clone()),
            needs_you: Arc::new(services.needs_you_bridge.clone()),
            board,
            memory: services.memory.clone(),
            waiting: WaitingGateway::new(
                Arc::clone(&services.hierarchy.send_directive),
                Arc::clone(&services.agent_bridge_store),
                events.clone(),
            ),
            board_journal: board_journal(services),
            events,
            restart: RestartSignal::default(),
            token_generations: services.access.token_store.subscribe(),
            shutdown: stopping,
            handshake_permits: Arc::new(Semaphore::new(max_handshakes)),
            log: log.clone(),
        };
        // The apply needs the whole state, which the gateway is part of.
        let applying = state.clone();
        let apply: Arc<dyn Fn(kernel::AgentId) + Send + Sync> =
            Arc::new(move |agent| apply_pending_own_change(&applying, agent));
        state.agents.pending_apply().connect(Arc::clone(&apply));
        services.hierarchy.pending_apply.connect(apply);
        Self {
            listener,
            address,
            state,
            shutdown,
            announcement_path,
        }
    }

    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    #[must_use]
    pub fn port(&self) -> u16 {
        self.address.port()
    }

    /// Completes when a client sent `server.restart`. Take it before `serve`.
    #[must_use]
    pub fn restart_signal(&self) -> RestartSignal {
        self.state.restart.clone()
    }

    /// The routes of this server, for tests that call them without a socket.
    pub fn router(&self) -> Router {
        build_router(self.state.clone())
    }

    /// Serves until `stop` completes, then closes every connection with code
    /// 1001, removes `server.json`, and returns.
    ///
    /// # Errors
    /// `Serve` when the listener fails.
    pub async fn serve(
        self,
        stop: impl Future<Output = ()> + Send + 'static,
    ) -> Result<(), ServerError> {
        let Self {
            listener,
            state,
            shutdown,
            announcement_path,
            ..
        } = self;
        let app = build_router(state).into_make_service_with_connect_info::<SocketAddr>();
        let stopping = async move {
            stop.await;
            shutdown.send_replace(true);
        };
        let outcome = axum::serve(listener, app)
            .with_graceful_shutdown(stopping)
            .await;
        // A stale file would point clients at a port that nobody serves.
        let _ = std::fs::remove_file(&announcement_path);
        outcome.map_err(ServerError::Serve)
    }
}
