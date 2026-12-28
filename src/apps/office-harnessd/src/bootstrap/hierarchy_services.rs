// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use crate::bridges::DocumentIntake;
use crate::bridges::{delete_worktrees, worktree_report};
use agent_application::commands::delete_agent::DeleteAgentHandler;
use agent_application::commands::stop_agent::StopAgentHandler;
use agent_application::common::briefing_service::BriefingService;
use agent_application::common::interfaces::{AgentStore, ContinueNames};
use agent_infrastructure::persistence::{
    AgentRepository, GivenBriefingRepository, ProjectRepository, SharedConnection,
};
use agent_infrastructure::services::CliSessionTitler;
use hierarchy_application::commands::create_role_agent::CreateRoleAgentHandler;
use hierarchy_application::commands::hold::HoldService;
use hierarchy_application::commands::send_directive::{DirectivePorts, SendDirectiveHandler};
use hierarchy_application::commands::send_report::{ReportPorts, SendReportHandler};
use hierarchy_application::commands::subtree::SubtreeHandler;
use hierarchy_application::common::interfaces::{
    ArchiveStore, HierarchyStore, HoldStore, PlaceChangeStore,
};
use hierarchy_application::common::ports::{
    AgentCreator, AnswerSessions, ArchiveAgents, ArchiveJournal, ArchivePorts, DirectiveJournal,
    DirectiveTarget, HoldClock, HoldJournal, HoldNotifier, KeptEntryStore, KeptStoreAlerts,
    NameCommands, PlaceChangeJournal, PlaceChangePorts, RateLimitSource, ReportJournal,
    SubtreeActionError, SubtreeAgentEnder, SubtreeAgentRemover, SubtreeWorktrees, TaskRegistry,
    WorktreeReport,
};
use hierarchy_application::{
    ArchiveService, ArchivingList, CreateTeamHandler, PlaceAgentHandler, PlaceChangeService,
    RenameTeamHandler, RestoreService, TreeQuery,
};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::persistence::repositories::hold_repository::HoldRepository;
use hierarchy_infrastructure::persistence::repositories::kept_entry_repository::KeptEntryRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use hierarchy_presentation::{HierarchyHandlers, HierarchyUseCases};
use kernel::{AgentId, TextRedactor};
use memory_infrastructure::persistence::MemoryRepository;
use notification_application::commands::read_agent_notifications::ReadAgentNotificationsHandler;

use super::directive_delivery::spawn_directive_delivery;
use super::{AgentServices, ServerLog, StartupError, StorageAlerts, TerminalServices};
use crate::bridges::{
    AgentCreatorBridge, AnswerOutcomesBridge, AppliedCeoGuide, ArchiveAgentsBridge,
    ArchiveJournalBridge, BriefingFactsBridge, BriefingQueueBridge, BriefingTextsBridge,
    CallFolder, CurrentSessions, DirectiveJournalBridge, DirectiveReceiptBridge,
    DirectiveTargetBridge, DirectiveWakes, DirectiveWriterBridge, HoldJournalBridge,
    HoldNotifierBridge, NameCommandWriter, NameGiverParts, NeedsYouBridge, NotificationBridge,
    OpenerServices, PendingApplyHook, PersonMessageRelay, PersonReportsBridge,
    PlaceChangeJournalBridge, ProjectsBridge, ReferenceOutcomesBridge, RoleRequestsBridge,
    ScheduleLabels, ScheduledOutcomeRelay, SessionNameGiver, SettingsRateLimits, SteadyClock,
    StructureAgentSettings, SubtreeRequestsBridge, SystemClock, TaskNameChecks, TaskRegistryBridge,
    TaskSessionOpenerBridge, TaskSessionStores, TempAgentsBridge, TempObjectiveBridge, WakeBook,
    spawn_briefing_watch, spawn_waiting_list_watch,
};
use crate::server::{EventHub, ResumeGuard};

/// The hierarchy services: the store, the use cases, and the handlers.
pub struct HierarchyServices {
    pub handlers: Arc<HierarchyHandlers>,
    /// The tree the agent-call gateway reads for the descendant rule
    /// (FR-008), the same store the use cases answer.
    pub tree: Arc<TreeQuery>,
    /// Sends one directive from a running agent to its member (FR-009). The
    /// agent-call server answers `directive.send` with it.
    pub send_directive: Arc<SendDirectiveHandler>,
    /// Sends one report from a running agent to its parent or to the person
    /// (0015). The agent-call server answers `report.send` with it.
    pub send_report: Arc<SendReportHandler>,
    /// Journals the directive attempts and the gateway's own refusals into
    /// the shared action record (FR-011).
    pub directive_journal: Arc<DirectiveJournalBridge>,
    /// The holds and the rate limits, one service for the agent-call gateway
    /// and the user's `hold.*` requests (0007).
    pub holds: Arc<HoldService>,
    /// The agents of an archive that runs now, which the agent connection
    /// refuses as it refuses an archived agent (0044 D5).
    pub archiving: ArchivingList,
    /// The hierarchy store and the agent creator, which the template create
    /// bridge joins under the same tree exclusion (0009 D5).
    pub store: Arc<dyn HierarchyStore>,
    pub creator: Arc<dyn AgentCreator>,
    /// The action record of each change of place (0040 D7).
    pub place_journal: Arc<dyn PlaceChangeJournal>,
    /// The names of schedules for the action record (0025 D7).
    pub schedule_labels: ScheduleLabels,
    /// Where the queue tells what became of a scheduled directive; the
    /// schedule bridge connects it (0025 D10).
    pub scheduled_outcomes: ScheduledOutcomeRelay,
    /// The hook checks of task session names (0052 D11); the hook status
    /// bridge hands them the prompt reports.
    pub task_name_checks: TaskNameChecks,
    /// Gives the name of a renamed session to its CLI (0102).
    pub session_names: SessionNameGiver,
    /// Applies a waiting own change before a task run starts; the server
    /// connects it with the other start points (0074 D11).
    pub pending_apply: PendingApplyHook,
    /// The agents that a bulk resume still checks; the target bridge and the
    /// resume run share it (0063/D4).
    pub resume_guard: ResumeGuard,
    /// The one wake per agent that every wake path claims or joins (0059/D2).
    pub wake_book: WakeBook,
    /// Wakes a receiver for each entry that waits for a wake; the server
    /// connects it once the wake services exist (0059/D7).
    pub directive_wakes: DirectiveWakes,
    /// The table of kept waiting entries, which the start step reads before
    /// any delivery (0063/D9).
    pub kept_store: Arc<dyn KeptEntryStore>,
    /// The task deliveries, which the start step settles for the kept and
    /// the lost task directives (0063/D9).
    pub task_registry: Arc<dyn TaskRegistry>,
    /// Writes the records of an answer from Needs you; the acceptance and
    /// the delivery share it (0055/D10).
    pub answer_outcomes: AnswerOutcomesBridge,
    /// Writes the records and the events of a references message; the send,
    /// the delivery, and the start step share it (0091/D13).
    pub reference_outcomes: ReferenceOutcomesBridge,
    pub person_messages: PersonMessageRelay,
    /// The briefing of each agent and the one it was given (0068 D7, D10).
    pub briefing: BriefingService,
}

/// One target bridge for directives and reports: both read whether the
/// receiver runs and what it is called the same way. An agent going to
/// sleep counts as asleep (0018/FR-005).
fn directive_targets(
    agents: &Arc<dyn AgentStore>,
    agent: &AgentServices,
    terminal: &TerminalServices,
    resume_guard: &ResumeGuard,
    wake_book: &WakeBook,
) -> Arc<dyn DirectiveTarget> {
    Arc::new(
        DirectiveTargetBridge::new(
            Arc::clone(agents),
            Arc::clone(&terminal.runtime),
            terminal.person_input.clone(),
        )
        .with_sleeping(agent.sleep_gate.sleeping())
        .with_hook_sessions(terminal.hook_sessions.clone())
        .with_resume_guard(resume_guard.clone())
        .with_wake_book(wake_book.clone())
        .with_continuation(Arc::new(agent.handlers.use_cases().resume_agent.clone())),
    )
}

/// Gives the names of renamed sessions to their CLIs (0102).
fn session_name_giver(
    agent: &AgentServices,
    terminal: &TerminalServices,
    stores: TaskSessionStores,
    name_checks: TaskNameChecks,
    tree: Arc<TreeQuery>,
    log: &ServerLog,
) -> SessionNameGiver {
    SessionNameGiver::new(NameGiverParts {
        stores,
        names: Arc::clone(&agent.session_names),
        adapters: Arc::clone(&agent.adapters),
        launcher: agent.sign_in_checks.clone(),
        titler: Arc::new(CliSessionTitler::new(terminal.helpers.clone())),
        writer: NameCommandWriter::new(
            Arc::clone(&terminal.runtime),
            terminal.person_input.clone(),
        ),
        hooks: terminal.hook_sessions.clone(),
        name_checks,
        texts: agent.briefing_texts.clone(),
        switch: StructureAgentSettings::new(Arc::clone(&agent.settings), log.clone()),
        tree,
    })
}

/// The create-team use case: new leads come from the agent module and a new
/// team takes the wall clock as its creation time.
fn team_creation(
    store: &Arc<dyn HierarchyStore>,
    archive: &Arc<dyn ArchiveStore>,
    creator: &Arc<dyn AgentCreator>,
    agent: &AgentServices,
) -> CreateTeamHandler {
    let projects = ProjectsBridge::new(agent.handlers.use_cases().list_projects.clone());
    CreateTeamHandler::new(Arc::clone(store), Arc::new(SystemClock))
        .with_projects(Arc::new(projects))
        .with_creator(Arc::clone(creator))
        .with_archive(Arc::clone(archive))
}

/// Builds its services. The subtree ports
/// call the agent module's own stop and delete use cases, so a subtree stop
/// or delete behaves exactly like the single-agent one (FR-006, FR-007). The
/// directive use case writes through the terminal runtime and journals into
/// the agent module's action record (FR-009, FR-011).
///
/// The hold service reads the stored holds and drops those of agents that
/// no longer exist (0007 D10).
///
/// # Errors
/// Holds that cannot be read.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "the hierarchy joins the agent, terminal, notification, and queue services, and each step builds what the next one needs"
)]
pub fn build_hierarchy_services(
    connection: &SharedConnection,
    agent: &AgentServices,
    terminal: &TerminalServices,
    alerts: &StorageAlerts,
    log: &ServerLog,
    events: &EventHub,
    notifications: &NotificationBridge,
    needs_you: &NeedsYouBridge,
    read_agent: &ReadAgentNotificationsHandler,
    redactor: &Arc<dyn TextRedactor>,
    documents: &Arc<DocumentIntake>,
    call_folder: Arc<CallFolder>,
) -> Result<HierarchyServices, StartupError> {
    let repository = open_repository(connection, log);
    let store: Arc<dyn HierarchyStore> = Arc::clone(&repository) as Arc<dyn HierarchyStore>;
    // The agent handlers and the hierarchy handlers each hold a subtree use
    // case over the same store and the same agent ports, so both answers
    // read the same tree and end agents the same way.
    let archive: Arc<dyn ArchiveStore> = Arc::clone(&repository) as Arc<dyn ArchiveStore>;
    let agents: Arc<dyn AgentStore> = Arc::new(AgentRepository::new(connection.clone()));
    let briefing = BriefingService::new(
        Arc::new(BriefingFactsBridge::new(
            Arc::clone(&store),
            Arc::clone(&agents),
            Arc::new(ProjectRepository::new(connection.clone())),
            Arc::clone(&agent.settings),
            Arc::new(MemoryRepository::new(connection.handle())),
            Arc::new(AppliedCeoGuide(
                agent.handlers.use_cases().ceo_guide.clone(),
            )),
            call_folder,
            log.clone(),
        )),
        Arc::new(GivenBriefingRepository::new(connection.clone())),
        Arc::clone(redactor),
    )
    .with_option(agent.sign_in_checks.briefing_option().clone());
    let briefing_gifts = agent.sign_in_checks.briefing_gifts();
    let subtree = || {
        SubtreeHandler::new(
            Arc::clone(&store),
            Arc::new(StopAgentPort::new(&agent.handlers.use_cases().stop_agent)),
            Arc::new(DeleteAgentPort::new(
                &agent.handlers.use_cases().delete_agent,
            )),
        )
        .with_archive(
            Arc::clone(&archive),
            Arc::new(TempAgentsBridge::new(Arc::clone(&agents))),
        )
    };
    agent
        .handlers
        .with_subtree(Arc::new(SubtreeRequestsBridge::new(subtree())));
    // The role bridge is the `agent.create` route for a request that carries
    // a `role` object: the hierarchy's one-step create-and-place (0002,
    // FR-003). The creator port calls the agent module's own create and
    // delete use cases, so a seeded create answers exactly like
    // `agent.create` and a refused place leaves no agent behind.
    let creator: Arc<dyn AgentCreator> = Arc::new(AgentCreatorBridge::new(
        agent.handlers.use_cases().create_agent.clone(),
        agent.handlers.use_cases().delete_agent.clone(),
    ));
    let place_journal = place_change_journal(agent, events, alerts);
    agent.handlers.with_roles(Arc::new(RoleRequestsBridge::new(
        CreateRoleAgentHandler::new(Arc::clone(&store), Arc::clone(&creator))
            .with_archive(Arc::clone(&archive))
            .with_journal(Arc::clone(&place_journal)),
        Arc::clone(&store),
    )));
    let holds = build_hold_service(
        connection,
        agent,
        alerts,
        log,
        events,
        notifications,
        needs_you,
    )?;
    prune_holds(&holds, agents.as_ref(), log);
    let tree = Arc::new(TreeQuery::new(Arc::clone(&store)).with_archive(Arc::clone(&archive)));
    let archive_use_case = archive_service(&repository, &holds, &agents, agent, events, alerts);
    let archiving = archive_use_case.archiving();
    let handlers = Arc::new(HierarchyHandlers::new(HierarchyUseCases {
        tree: Arc::clone(&tree),
        create_team: team_creation(&store, &archive, &creator, agent),
        place_change: place_change_service(
            &repository,
            &holds,
            &agents,
            agent,
            Arc::clone(&place_journal),
        ),
        archive: archive_use_case,
        restore: restore_service(&repository, &agents, agent, events, alerts),
        rename_team: RenameTeamHandler::new(Arc::clone(&store), repository),
        place_agent: PlaceAgentHandler::new(Arc::clone(&store)),
        subtree: subtree(),
    }));
    let schedule_labels = ScheduleLabels::default();
    let scheduled_outcomes = ScheduledOutcomeRelay::default();
    let directive_journal = Arc::new(
        DirectiveJournalBridge::new(agent.journal.clone(), alerts.clone())
            .with_schedule_labels(schedule_labels.clone()),
    );
    let resume_guard = ResumeGuard::default();
    let wake_book = WakeBook::new(log.clone(), Arc::clone(&agent.stopping));
    let targets = directive_targets(&agents, agent, terminal, &resume_guard, &wake_book);
    let directive_wakes = DirectiveWakes::default();
    let task_stores = TaskSessionStores {
        agents: Arc::clone(&agents),
        sessions: Arc::clone(&agent.sessions),
        tasks: Arc::clone(&agent.tasks),
        clock: Arc::new(SystemClock),
        journal: agent.journal.clone(),
        events: events.clone(),
        alerts: alerts.clone(),
    };
    let task_name_checks = TaskNameChecks::new(task_stores.clone());
    let pending_apply = PendingApplyHook::default();
    let kept_store: Arc<dyn KeptEntryStore> =
        Arc::new(KeptEntryRepository::new(connection.handle()));
    let task_registry: Arc<dyn TaskRegistry> = Arc::new(TaskRegistryBridge::new(
        Arc::clone(&agent.tasks),
        Arc::new(SystemClock),
        alerts.clone(),
    ));
    let answer_outcomes = AnswerOutcomesBridge::new(
        directive_journal.as_ref().clone(),
        needs_you.clone(),
        read_agent.clone(),
    );
    let reference_outcomes = ReferenceOutcomesBridge::new(
        directive_journal.as_ref().clone(),
        events.clone(),
        agent.actions.clone(),
    );
    let person_messages = PersonMessageRelay::new(Arc::new(reference_outcomes.clone()));
    let session_names = session_name_giver(
        agent,
        terminal,
        task_stores.clone(),
        task_name_checks.clone(),
        Arc::clone(&tree),
        log,
    );
    let names: Arc<SessionNameGiver> = Arc::new(session_names.clone());
    let send_directive = Arc::new(
        SendDirectiveHandler::new(DirectivePorts {
            store: Arc::clone(&store),
            targets: Arc::clone(&targets),
            writer: Arc::new(DirectiveWriterBridge::new(
                Arc::clone(&terminal.runtime),
                terminal.person_input.clone(),
            )),
            journal: Arc::clone(&directive_journal) as Arc<dyn DirectiveJournal>,
            receipt: Arc::new(DirectiveReceiptBridge::new(
                Arc::clone(&agents),
                events.clone(),
                alerts.clone(),
                Arc::clone(&agent.task_order),
            )),
            clock: Arc::new(SteadyClock::default()),
            kept_store: Arc::clone(&kept_store),
            kept_alerts: Arc::new(KeptStoreAlertsBridge(alerts.clone())),
            briefing_texts: Some(Arc::new(BriefingTextsBridge::new(
                briefing.clone(),
                Arc::clone(&agents),
                Arc::new(SystemClock),
                agent.journal.clone(),
                alerts.clone(),
                briefing_gifts.clone(),
            ))),
        })
        .with_hold_guard(Arc::clone(&holds))
        .with_archiving(archiving.clone())
        .with_report_journal(Arc::clone(&directive_journal) as Arc<dyn ReportJournal>)
        .with_receiver_wakes(Arc::new(directive_wakes.clone()))
        .with_scheduled_outcomes(Arc::new(scheduled_outcomes.clone()))
        .with_answer_outcomes(Arc::new(answer_outcomes.clone()))
        .with_person_message_outcomes(Arc::new(person_messages.clone()))
        .with_answer_sessions(Arc::clone(&agent.current_sessions) as Arc<dyn AnswerSessions>)
        .with_temp_objectives(Arc::new(TempObjectiveBridge::new(
            Arc::clone(&agents),
            events.clone(),
            alerts.clone(),
        )))
        .with_task_registry(Arc::clone(&task_registry))
        .with_name_commands(Arc::clone(&names) as Arc<dyn NameCommands>)
        .with_task_opener(Arc::new(TaskSessionOpenerBridge::new(
            agent.start_task_session.clone(),
            task_stores,
            OpenerServices {
                person_input: terminal.person_input.clone(),
                status_order: Arc::clone(&agent.status_order),
                stopping: Arc::clone(&agent.stopping),
                titler: Arc::new(CliSessionTitler::new(terminal.helpers.clone())),
                presence: Arc::clone(&agent.presence),
                name_checks: task_name_checks.clone(),
                pending_retries: terminal.pending_retries.clone(),
                pending_apply: pending_apply.clone(),
            },
        ))),
    );
    session_names.connect_queue(&send_directive);
    // The queue keeps the names alive, so the weak link of the starts holds.
    let continue_names: Arc<dyn ContinueNames> = names;
    agent.continue_names.connect(&continue_names);
    needs_you.connect_queue(&send_directive);
    withdraw_answers_on_session_change(&agent.current_sessions, &send_directive);
    republish_items_on_session_change(&agent.current_sessions, needs_you);
    spawn_directive_delivery(&send_directive, events.clone(), log.clone());
    spawn_waiting_list_watch(
        &send_directive,
        events.clone(),
        vec![Arc::new(needs_you.clone())],
    );
    briefing.connect_sessions(Arc::new(BriefingQueueBridge::new(&send_directive)));
    spawn_briefing_watch(
        &send_directive,
        briefing.clone(),
        briefing_gifts.clone(),
        Arc::clone(&agents),
        events.clone(),
        log.clone(),
    );
    let send_report = Arc::new(
        SendReportHandler::new(ReportPorts {
            store: Arc::clone(&store),
            targets,
            journal: Arc::clone(&directive_journal) as Arc<dyn ReportJournal>,
            person: Arc::new(PersonReportsBridge::new(
                notifications.clone(),
                needs_you.clone(),
                Arc::clone(documents),
            )),
            parent_delivery: Arc::clone(&send_directive),
        })
        .with_hold_guard(Arc::clone(&holds)),
    );
    Ok(HierarchyServices {
        handlers,
        tree,
        send_directive,
        send_report,
        directive_journal,
        holds,
        archiving,
        store,
        creator,
        place_journal,
        schedule_labels,
        scheduled_outcomes,
        task_name_checks,
        session_names,
        pending_apply,
        resume_guard,
        wake_book,
        directive_wakes,
        kept_store,
        task_registry,
        answer_outcomes,
        reference_outcomes,
        person_messages,
        briefing,
    })
}

/// Withdraws the waiting answers of an agent when its conversation changes
/// (0055/D6). The listener runs after the session map lock is released, so
/// it may take the locks of the handler.
fn withdraw_answers_on_session_change(
    sessions: &CurrentSessions,
    send_directive: &Arc<SendDirectiveHandler>,
) {
    let handler = Arc::downgrade(send_directive);
    sessions.on_change(Arc::new(move |change| {
        if let Some(handler) = handler.upgrade() {
            handler.session_changed(change.agent_id);
        }
    }));
}

/// Shows an agent's item again when its conversation changes, because the
/// offer to answer follows the conversation (0055/D9). It is added after the
/// withdrawal above, so the list that it sends already shows the withdrawal.
fn republish_items_on_session_change(sessions: &CurrentSessions, needs_you: &NeedsYouBridge) {
    let needs_you = needs_you.clone();
    sessions.on_change(Arc::new(move |change| {
        needs_you.republish_for(change.agent_id);
    }));
}

/// The one use case of every change of place (0040 D4), over the same
/// repository, holds, and agent store as the rest of the hierarchy.
fn place_change_service(
    repository: &Arc<HierarchyRepository>,
    holds: &Arc<HoldService>,
    agents: &Arc<dyn AgentStore>,
    agent: &AgentServices,
    journal: Arc<dyn PlaceChangeJournal>,
) -> PlaceChangeService {
    let projects = ProjectsBridge::new(agent.handlers.use_cases().list_projects.clone());
    PlaceChangeService::new(
        Arc::clone(repository) as Arc<dyn HierarchyStore>,
        Arc::clone(repository) as Arc<dyn PlaceChangeStore>,
        Arc::clone(holds),
        PlaceChangePorts {
            temps: Arc::new(TempAgentsBridge::new(Arc::clone(agents))),
            projects: Arc::new(projects),
            journal,
        },
    )
}

/// The person's entries for each change of place (0040 D7).
fn place_change_journal(
    agent: &AgentServices,
    events: &EventHub,
    alerts: &StorageAlerts,
) -> Arc<dyn PlaceChangeJournal> {
    Arc::new(PlaceChangeJournalBridge::new(
        agent.record_action.clone(),
        ProjectsBridge::new(agent.handlers.use_cases().list_projects.clone()),
        events.clone(),
        alerts.clone(),
    ))
}

/// The archive use case (0044 D5): the same repository and holds as the place
/// change, the agent module's stop, and the person's entries in the record.
fn archive_service(
    repository: &Arc<HierarchyRepository>,
    holds: &Arc<HoldService>,
    agents: &Arc<dyn AgentStore>,
    agent: &AgentServices,
    events: &EventHub,
    alerts: &StorageAlerts,
) -> ArchiveService {
    ArchiveService::new(
        Arc::clone(repository) as Arc<dyn HierarchyStore>,
        Arc::clone(repository) as Arc<dyn ArchiveStore>,
        Arc::clone(holds),
        ArchivePorts {
            agents: archive_agents(agents, agent),
            temps: Arc::new(TempAgentsBridge::new(Arc::clone(agents))),
            journal: archive_journal(agent, events, alerts),
        },
    )
}

fn archive_agents(agents: &Arc<dyn AgentStore>, agent: &AgentServices) -> Arc<dyn ArchiveAgents> {
    Arc::new(ArchiveAgentsBridge::new(
        Arc::clone(agents),
        agent.handlers.use_cases().stop_agent.clone(),
    ))
}

fn archive_journal(
    agent: &AgentServices,
    events: &EventHub,
    alerts: &StorageAlerts,
) -> Arc<dyn ArchiveJournal> {
    Arc::new(ArchiveJournalBridge::new(
        agent.record_action.clone(),
        events.clone(),
        alerts.clone(),
    ))
}

/// The restore use case (0044 D8): the same repository and agent reads as the
/// archive, with no stop and no hold.
fn restore_service(
    repository: &Arc<HierarchyRepository>,
    agents: &Arc<dyn AgentStore>,
    agent: &AgentServices,
    events: &EventHub,
    alerts: &StorageAlerts,
) -> RestoreService {
    RestoreService::new(
        Arc::clone(repository) as Arc<dyn HierarchyStore>,
        Arc::clone(repository) as Arc<dyn ArchiveStore>,
        archive_agents(agents, agent),
        archive_journal(agent, events, alerts),
    )
}

/// Opens the repository over the shared connection, with the parentless
/// leads of an old office repaired. The tables exist: `migrate_all` ran.
fn open_repository(connection: &SharedConnection, log: &ServerLog) -> Arc<HierarchyRepository> {
    let repository = HierarchyRepository::new(connection.handle(), AgentPlaces::new());
    repair_parentless_places(&repository, log);
    Arc::new(repository)
}

fn build_hold_service(
    connection: &SharedConnection,
    agent: &AgentServices,
    alerts: &StorageAlerts,
    log: &ServerLog,
    events: &EventHub,
    notifications: &NotificationBridge,
    needs_you: &NeedsYouBridge,
) -> Result<Arc<HoldService>, StartupError> {
    let store: Arc<dyn HoldStore> = Arc::new(HoldRepository::new(connection.handle()));
    let limits: Arc<dyn RateLimitSource> = Arc::new(SettingsRateLimits::new(
        agent.handlers.use_cases().get_settings.clone(),
        log.clone(),
    ));
    let journal: Arc<dyn HoldJournal> = Arc::new(HoldJournalBridge::new(
        agent.record_action.clone(),
        needs_you.clone(),
        events.clone(),
        alerts.clone(),
    ));
    let notifier: Arc<dyn HoldNotifier> = Arc::new(HoldNotifierBridge::new(
        notifications.clone(),
        Arc::clone(&store),
        Arc::new(AgentRepository::new(connection.clone())),
        events.clone(),
        alerts.clone(),
    ));
    let service = HoldService::new(
        store,
        limits,
        journal,
        notifier,
        Arc::new(SteadyClock::default()) as Arc<dyn HoldClock>,
    )
    .map_err(|error| StartupError::Holds(error.to_string()))?;
    Ok(Arc::new(service))
}

/// An office saved before 0002 A5 was fixed can hold a CEO and leads with
/// no parent; they move under the CEO at start. A failure is logged and
/// leaves the tree as it was, because the tree still shows those teams.
fn repair_parentless_places(repository: &HierarchyRepository, log: &ServerLog) {
    match repository.repair_parentless_places() {
        Ok(0) => {}
        Ok(moved) => log.info(&format!("{moved} agents moved under the CEO (0002 A5)")),
        Err(error) => log.error(&format!(
            "the team leads were not moved under the CEO: {error}"
        )),
    }
}

/// A hold of an agent that was deleted while the server was down would never
/// show in the panel; it goes at start. A failed read or write leaves the
/// holds as they are and is logged, because a stale hold only waits.
fn prune_holds(holds: &HoldService, agents: &dyn AgentStore, log: &ServerLog) {
    let existing = match agents.list() {
        Ok(listed) => listed.iter().map(|agent| agent.id).collect(),
        Err(error) => return log.error(&format!("the stale holds were not pruned: {error}")),
    };
    if let Err(error) = holds.prune(&existing) {
        log.error(&format!("the stale holds were not pruned: {error}"));
    }
}

/// Raises a storage alert for a failed write of a kept waiting entry
/// (0063/D3); the store message goes to the log and the alert only.
struct KeptStoreAlertsBridge(StorageAlerts);

impl KeptStoreAlerts for KeptStoreAlertsBridge {
    fn store_failed(&self, message: &str) {
        self.0.report_disk_failure(message);
    }
}

/// Bridges one agent stop to the agent module's own handler.
struct StopAgentPort {
    stop: StopAgentHandler,
}

impl StopAgentPort {
    fn new(stop: &StopAgentHandler) -> Self {
        Self { stop: stop.clone() }
    }
}

impl SubtreeAgentEnder for StopAgentPort {
    fn stop(&self, agent_id: AgentId) -> Result<(), SubtreeActionError> {
        self.stop
            .handle(agent_id)
            .map(|_| ())
            .map_err(|error| SubtreeActionError(error.to_string()))
    }
}

/// Bridges one agent delete to the agent module's own handler.
struct DeleteAgentPort {
    delete: DeleteAgentHandler,
}

impl DeleteAgentPort {
    fn new(delete: &DeleteAgentHandler) -> Self {
        Self {
            delete: delete.clone(),
        }
    }
}

impl SubtreeAgentRemover for DeleteAgentPort {
    fn check(
        &self,
        agent_id: AgentId,
        worktrees: &SubtreeWorktrees,
    ) -> Result<(), SubtreeActionError> {
        self.delete
            .check(agent_id, &delete_worktrees(worktrees))
            .map_err(|error| SubtreeActionError(error.to_string()))
    }

    fn prepare(
        &self,
        agent_id: AgentId,
        worktrees: &SubtreeWorktrees,
    ) -> Result<(), SubtreeActionError> {
        self.delete
            .stop_and_check(agent_id, &delete_worktrees(worktrees))
            .map_err(|error| SubtreeActionError(error.to_string()))
    }

    fn delete(
        &self,
        agent_id: AgentId,
        worktrees: &SubtreeWorktrees,
    ) -> Result<WorktreeReport, SubtreeActionError> {
        self.delete
            .handle(agent_id, &delete_worktrees(worktrees))
            .map(worktree_report)
            .map_err(|error| SubtreeActionError(error.to_string()))
    }
}
