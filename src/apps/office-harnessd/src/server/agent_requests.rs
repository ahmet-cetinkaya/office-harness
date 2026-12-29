// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock, PoisonError};

use agent_application::commands::update_definition::{DefinitionError, DefinitionSaved};
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::approval_scope::ApprovalScope;
use agent_application::common::interfaces::Clock;
use agent_application::common::session_launcher::SessionLauncher;
use agent_application::common::start_checks_scope::StartChecksScope;
use agent_domain::entities::{Agent, DefinitionChange, DefinitionField};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{
    ApprovedField, ApprovedSettings, OwnChange, PendingValue, SessionId, SettingKey,
};
use agent_presentation::{
    AgentHandlers, Handled, REQUEST_PREFIXES, agent_status_event, definition_changed_event,
};
use audit_presentation::{ACTIONS_REQUEST, AuditHandlers};
use hierarchy_application::TreeQuery;
use hierarchy_application::queries::tree::RowPlace;
use hierarchy_domain::{Hold, Role};
use hierarchy_presentation::{
    CAUSE_AGENT_PLACED, CAUSE_AGENT_UNPLACED, CAUSE_SUBTREE_DELETED, CAUSE_SUBTREE_STOPPED,
    tree_event,
};
use kernel::{Actor, AgentId};
use notification_presentation::NeedsYouUseCases;
use serde_json::Value;
use terminal_application::common::interfaces::TerminalRuntime;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Event, Request, Response};

use super::agent_call::recorded_and_published;
use super::archived_agents::fill_last_places;
use super::board_requests::BoardGateway;
use super::event_hub::EventHub;
use super::hold_requests::HoldGateway;
use super::hook_events::hook_json;
use super::idle_sleep_run::IdleSetting;
use super::keep_awake_state::{KeepAwakeStates, fill_keep_awake_states};
use super::options_retry_run::GatewayRetries;
use super::secret_requests::SecretGateway;
use super::subtree_status::{SubtreeState, subtree_entries, time_before};
use crate::bootstrap::StorageAlerts;
use crate::bridges::{
    END_CHECK_REQUEST, ENDING_MESSAGE, HookSessions, HookState, MemoryScopes, NameArrival,
    NameInCli, NeedsYouBridge, PROJECT_DELETED_REASON, PendingApplyHook, PersonRefusalJournal,
    RETRY_START_REQUEST, ScheduleBridge, SessionNameGiver, StatusOrder, StoppingFlag, SystemClock,
    TaskOrder, TempHooks, TempSnapshot, TerminalEvents, take_recorded_events, temp_changed_event,
};
use crate::sweep::{ServerStopping, SweepGate};

/// The requests that change an agent's status or its terminal. They run one
/// at a time, and apart from the status bridge, so that a delete never
/// overtakes a slow start, and a stop never races an exit.
const DELETE_REQUEST: &str = "agent.delete";
const LIST_ARCHIVED_REQUEST: &str = "agent.list_archived";
const SET_SETTING_REQUEST: &str = "settings.set";
const SWITCH_OFF_TEXT: &str = "off";
const PROJECT_DELETE_REQUEST: &str = "project.delete";

const CREATE_REQUEST: &str = "agent.create";
const STOP_REQUEST: &str = "agent.stop";

/// The requests that change a task text, which publish `agent.task` after
/// they store; they hold the task order from the store to the publish.
const TASK_REQUESTS: [&str; 2] = ["agent.task.set", "agent.new_task"];

const ORDERED_REQUESTS: [&str; 10] = [
    END_CHECK_REQUEST,
    RETRY_START_REQUEST,
    "agent.start",
    "agent.stop",
    DELETE_REQUEST,
    "agent.new_task",
    "session.continue",
    "agent.resume",
    "agent.sleep",
    "agent.wake",
];

/// The requests that start a child, which the server refuses once it stops.
const STARTING_REQUESTS: [&str; 6] = [
    RETRY_START_REQUEST,
    "agent.start",
    "agent.new_task",
    CONTINUE_REQUEST,
    "agent.resume",
    "agent.wake",
];

/// The requests that continue the agent's latest session when its CLI can.
const CONTINUING_REQUESTS: [&str; 2] = ["agent.resume", "agent.wake"];

/// The start request that names a session instead of an agent.
const CONTINUE_REQUEST: &str = "session.continue";

/// Requests the server sends itself never reach a client, so their id is
/// never matched with an answer.
const OWN_REQUEST_ID: u32 = 0;

const START_REQUEST: &str = "agent.start";

/// The person's request to clear the own change that waits for an agent to
/// stop (0074 FR-004). Only the user connection routes it.
const CANCEL_PENDING_REQUEST: &str = "agent.cancel_pending_change";
const ARCHIVED_PENDING_REASON: &str = "the agent was archived";
const CANCELLED_PENDING_REASON: &str = "the person cancelled the change";

/// The person's request for the keep-awake switch of a CEO (0088 FR-001).
const KEEP_AWAKE_REQUEST: &str = "agent.keep_awake.set";
const NOT_A_CEO_REFUSAL: &str = "only a CEO has the keep-awake switch";

/// The request that names a session, whose answer also says whether the CLI
/// shows the name (0102/FR-004).
const RENAME_REQUEST: &str = "session.rename";
const SESSION_LIST_REQUEST: &str = "session.list";

const NO_TEMPS: &str = "temps are not available";

pub(super) const STOPPING_MESSAGE: &str = "the server is stopping and starts no agent";

/// The requests whose answers carry agent rows; `project.*`, `session.*`
/// and `settings.*` answers carry other ids and get no place fields.
const AGENT_PREFIX: &str = "agent.";

/// The answer of a request and, for a temp create, the answer of the start
/// that followed it, which a schedule run reads to learn of a CLI that did
/// not start (0034/FR-005).
pub(crate) struct Ran {
    pub response: Response,
    pub start: Option<Response>,
    /// The fields that a kept `agent.update` changed.
    pub changed: Vec<DefinitionField>,
    /// Whether a kept `agent.persona.set` changed the persona.
    pub is_persona_changed: bool,
}

impl From<Response> for Ran {
    fn from(response: Response) -> Self {
        Self {
            response,
            start: None,
            changed: Vec::new(),
            is_persona_changed: false,
        }
    }
}

/// The answer of a definition or persona change by an agent, and what it
/// kept: no field and no persona change when the request kept nothing
/// (0037/FR-008).
pub(crate) struct DefinitionAnswered {
    pub response: Response,
    pub changed: Vec<DefinitionField>,
    pub is_persona_changed: bool,
}

/// The own change that waits for an agent to stop: the pending command and
/// folder, each with the item that asked for it.
pub(crate) struct WaitingChange {
    pub command: Option<PendingValue>,
    pub folder: Option<PendingValue>,
}

/// The reason of a definition error in words that name fields, never values.
pub(crate) fn refusal_text(error: &DefinitionError) -> String {
    match error {
        DefinitionError::Invalid(failures) | DefinitionError::Refused(failures) => failures
            .iter()
            .map(|failure| format!("{}: {}", failure.field.as_str(), failure.message))
            .collect::<Vec<_>>()
            .join("; "),
        DefinitionError::Failed(error) => error.to_string(),
    }
}

/// Runs the `agent.*`, `project.*`, `session.*`, and `settings.*` requests. The use cases
/// block, so each call runs on a blocking thread. The events that a request
/// causes go to every client, and a failed disk raises `storage.error`.
#[derive(Clone)]
pub struct AgentGateway {
    agents: Arc<AgentHandlers>,
    audit: AuditHandlers,
    events: EventHub,
    storage_alerts: StorageAlerts,
    status_order: StatusOrder,
    task_order: TaskOrder,
    stopping: StoppingFlag,
    terminals: TerminalEvents,
    runtime: Arc<dyn TerminalRuntime>,
    hierarchy: Arc<TreeQuery>,
    holds: HoldGateway,
    needs_you: NeedsYouBridge,
    /// The sweep of 0017 that the starting requests wait for.
    sweep_gate: SweepGate,
    /// Runs the sign-in check of a start before the status order (0019).
    sign_in: Option<SessionLauncher>,
    /// What the gateway does around a request because of temps (0020).
    temps: Option<Arc<TempHooks>>,
    /// What the reports of `claude` sessions say, merged into each agent's
    /// answer as `hook` (0024).
    hooks: Option<HookSessions>,
    /// The keep-awake state of each CEO, merged into each agent's answer as
    /// `keep_awake_state` (0088/FR-005).
    keep_awake_states: Option<KeepAwakeStates>,
    /// The schedule bridge, which the server connects after it built the
    /// gateway that the bridge wakes agents through (0025 D13).
    schedules: Arc<OnceLock<ScheduleBridge>>,
    /// Drops the grants of deleted agents (0026/FR-009).
    secrets: Option<SecretGateway>,
    /// Clears the board cards' links to a deleted agent or project (0029).
    board: Option<Arc<BoardGateway>>,
    memory: Option<Arc<MemoryScopes>>,
    /// Records a temp create of the person that is refused (0020/FR-001).
    person_refusals: Option<PersonRefusalJournal>,
    /// The idle setting of the idle sleep task, which a kept change of the
    /// idle time reaches at once (0018/FR-001).
    idle_setting: Arc<OnceLock<IdleSetting>>,
    /// The starts that wait for their retry without the status options
    /// (0057 D11), which a start, a delete, and the retry itself take.
    retries: Option<Arc<GatewayRetries>>,
    /// Applies a waiting own change before a start (0074 D11).
    pending_apply: PendingApplyHook,
    /// Gives the name of a renamed session to its CLI (0102).
    session_names: Option<SessionNameGiver>,
}

impl AgentGateway {
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "the gateway joins the agent, audit, terminal, hierarchy, and access services"
    )]
    pub fn new(
        agents: Arc<AgentHandlers>,
        audit: AuditHandlers,
        events: EventHub,
        storage_alerts: StorageAlerts,
        status_order: StatusOrder,
        task_order: TaskOrder,
        stopping: StoppingFlag,
        terminals: TerminalEvents,
        runtime: Arc<dyn TerminalRuntime>,
        hierarchy: Arc<TreeQuery>,
        holds: HoldGateway,
        needs_you: NeedsYouBridge,
    ) -> Self {
        Self {
            agents,
            audit,
            events,
            storage_alerts,
            status_order,
            task_order,
            stopping,
            terminals,
            runtime,
            hierarchy,
            holds,
            needs_you,
            sweep_gate: SweepGate::default(),
            sign_in: None,
            temps: None,
            hooks: None,
            keep_awake_states: None,
            schedules: Arc::default(),
            secrets: None,
            board: None,
            memory: None,
            person_refusals: None,
            idle_setting: Arc::default(),
            retries: None,
            pending_apply: PendingApplyHook::default(),
            session_names: None,
        }
    }

    /// The hook that applies a waiting own change before each start. Every
    /// clone of the gateway shares it.
    pub(crate) fn pending_apply(&self) -> &PendingApplyHook {
        &self.pending_apply
    }

    /// Lets the gateway own the pending retries of 0057 D11.
    #[must_use]
    pub fn with_options_retries(mut self, retries: GatewayRetries) -> Self {
        self.retries = Some(Arc::new(retries));
        self
    }

    /// Connects the idle setting of the idle sleep task, so a kept change of
    /// the idle time applies at once. Every clone of the gateway shares it.
    pub fn connect_idle_setting(&self, setting: IdleSetting) {
        // The server connects once; a second call has nothing to change.
        let _ = self.idle_setting.set(setting);
    }

    /// Connects the schedule bridge, which switches the schedules of a
    /// removed agent off after each delete (0025/FR-010). Every clone of the
    /// gateway shares the connection.
    pub fn connect_schedules(&self, schedules: ScheduleBridge) {
        // The server connects once; a second call has nothing to change.
        let _ = self.schedules.set(schedules);
    }

    /// Attaches the temp hooks: the refusal of a start while a temp ends, the
    /// end check, the start and objective of a new temp, and the finished
    /// entry of a temp the person deletes (0020).
    #[must_use]
    pub fn with_temps(mut self, temps: TempHooks) -> Self {
        self.temps = Some(Arc::new(temps));
        self
    }

    /// Lets a rename of a session reach its CLI (0102).
    #[must_use]
    pub fn with_session_names(mut self, names: SessionNameGiver) -> Self {
        self.session_names = Some(names);
        self
    }

    /// Puts the `hook` object of 0024 into every agent answer.
    #[must_use]
    pub fn with_hook_sessions(mut self, hooks: HookSessions) -> Self {
        self.hooks = Some(hooks);
        self
    }

    /// Puts the `keep_awake_state` of 0088 into every agent answer.
    #[must_use]
    pub fn with_keep_awake_states(mut self, states: KeepAwakeStates) -> Self {
        self.keep_awake_states = Some(states);
        self
    }

    /// Lets a delete drop the secret grants of the agents it removed (0026).
    #[must_use]
    pub fn with_secrets(mut self, secrets: SecretGateway) -> Self {
        self.secrets = Some(secrets);
        self
    }

    /// Lets a delete of a project, or of an archived lead with its team, take
    /// the memory along (0100/FR-007).
    #[must_use]
    pub fn with_memory(mut self, memory: Arc<MemoryScopes>) -> Self {
        self.memory = Some(memory);
        self
    }

    /// Lets a delete of an agent or a project clear the board cards' links to
    /// what it removed (0029/FR-003).
    #[must_use]
    pub fn with_board(mut self, board: BoardGateway) -> Self {
        self.board = Some(Arc::new(board));
        self
    }

    /// Lets a refused temp create of the person reach the action record.
    #[must_use]
    pub fn with_person_refusals(mut self, journal: PersonRefusalJournal) -> Self {
        self.person_refusals = Some(journal);
        self
    }

    /// Makes the requests that start a child wait until the sweep of 0017 is
    /// over (FR-007).
    #[must_use]
    pub fn with_sweep_gate(mut self, sweep_gate: SweepGate) -> Self {
        self.sweep_gate = sweep_gate;
        self
    }

    /// Runs each start's sign-in check before the start takes its turn in
    /// the status order, so no other request waits for a status command
    /// (0019/FR-009, D13).
    #[must_use]
    pub fn with_sign_in_checks(mut self, launcher: SessionLauncher) -> Self {
        self.sign_in = Some(launcher);
        self
    }

    /// True for the requests that this gateway answers: the whole of
    /// `agent.`, `project.`, `session.`, and `settings.`, except the
    /// `agent.` requests that change the tree, which the hierarchy answers.
    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        !hierarchy_presentation::AGENT_REQUESTS.contains(&kind)
            && REQUEST_PREFIXES
                .iter()
                .any(|prefix| kind.starts_with(prefix))
    }

    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        // Before the status order: a waiting start must not hold it. A temp
        // create starts its CLI at once, so it waits too (0017/FR-007).
        let starts_cli =
            STARTING_REQUESTS.contains(&request.kind.as_str()) || is_temp_create(&request);
        if starts_cli && self.sweep_gate.wait_until_done().await.is_err() {
            return Response::failure(id, ErrorCode::Stopping, STOPPING_MESSAGE);
        }
        let gateway = self.clone();
        // Only the window reaches this entrance, so its saves are the person's
        // approved values (0074 D10); agents enter through `run` and
        // `handle_as`, outside the approval.
        spawn_blocking(move || {
            let _approval = ApprovalScope::enter();
            gateway.run(&request)
        })
        .await
        .unwrap_or_else(|error| {
            Response::failure(
                id,
                ErrorCode::Internal,
                format!("the request task failed: {error}"),
            )
        })
    }
}

impl AgentGateway {
    /// Runs an `agent.update` for `actor` on a blocking thread, through the
    /// same `run` as the person's, so the handler builds
    /// `agent.definition.changed`, the record entry names `actor`, and every
    /// window hears the change. The agent route calls it after its own checks
    /// (0037 D9).
    pub(crate) async fn handle_as(&self, request: Request, actor: Actor) -> DefinitionAnswered {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || gateway.run_definition_as(&request, actor))
            .await
            .unwrap_or_else(|error| DefinitionAnswered {
                response: Response::failure(
                    id,
                    ErrorCode::Internal,
                    format!("the request task failed: {error}"),
                ),
                changed: Vec::new(),
                is_persona_changed: false,
            })
    }

    /// The person-approved values and agent-change marks of `agent` (0074
    /// FR-010), or `None` when it is gone.
    ///
    /// # Errors
    /// The text of a failed read.
    pub(crate) fn approved_settings(
        &self,
        agent: AgentId,
    ) -> Result<Option<ApprovedSettings>, String> {
        self.agents
            .use_cases()
            .update_definition
            .approved_settings(agent)
            .map_err(|error| error.to_string())
    }

    /// Saves the current command and folder of `agent` as the person's
    /// approved values; the accept of a grant item calls it (0074 FR-010).
    ///
    /// # Errors
    /// The text of a failed write.
    pub(crate) fn approve_current(&self, agent: AgentId) -> Result<(), String> {
        self.agents
            .use_cases()
            .update_definition
            .approve_current(agent)
            .map_err(|error| error.to_string())
    }

    /// Checks `change` against the stored agent as a save would, and writes
    /// nothing (0074 D8).
    pub(crate) fn check_definition(
        &self,
        agent: AgentId,
        change: &DefinitionChange,
    ) -> Result<Agent, DefinitionError> {
        self.agents
            .use_cases()
            .update_definition
            .check(agent, change)
    }

    /// Whether the status of `agent` keeps its command and folder now.
    ///
    /// # Errors
    /// The text of a failed read.
    pub(crate) fn locks_definition(&self, agent: AgentId) -> Result<bool, String> {
        self.agents
            .use_cases()
            .update_definition
            .locks_definition(agent)
            .map_err(|error| refusal_text(&error))
    }

    /// Saves `change` as the person's own save: the changed values become
    /// the approved ones. The accept of an own change item and the apply of a
    /// waiting one call it.
    pub(crate) fn save_approved(
        &self,
        agent: AgentId,
        change: &DefinitionChange,
    ) -> Result<DefinitionSaved, DefinitionError> {
        let _scope = ActorScope::enter(Actor::User);
        let saved = self
            .agents
            .use_cases()
            .update_definition
            .handle_approved_if_named(agent, change, None)?;
        self.publish_definition_changed(&saved);
        Ok(saved)
    }

    /// Tells every client of a kept definition change that no request
    /// carries the answer of, as a change of the person does.
    fn publish_definition_changed(&self, saved: &DefinitionSaved) {
        if saved.changed.is_empty() {
            return;
        }
        let task = self
            .agents
            .use_cases()
            .current_task
            .handle(saved.agent.id)
            .ok()
            .flatten();
        self.events
            .publish(&definition_changed_event(&saved.agent, task.as_ref()));
    }

    /// Keeps an accepted own change, whole or not at all, until `agent` stops.
    ///
    /// # Errors
    /// The text of a failed write.
    pub(crate) fn set_pending(
        &self,
        agent: AgentId,
        change: OwnChange<'_>,
        item_id: &str,
    ) -> Result<(), String> {
        self.agents
            .use_cases()
            .update_definition
            .set_pending(agent, change, item_id)
            .map_err(|error| error.to_string())
    }

    /// Takes the waiting command and folder of `agent`, which clears them.
    ///
    /// # Errors
    /// The text of a failed write.
    pub(crate) fn take_pending(&self, agent: AgentId) -> Result<WaitingChange, String> {
        let update = &self.agents.use_cases().update_definition;
        let take = |field| {
            update
                .take_pending(agent, field)
                .map_err(|error| error.to_string())
        };
        Ok(WaitingChange {
            command: take(ApprovedField::Command)?,
            folder: take(ApprovedField::WorkingFolder)?,
        })
    }

    /// Clears the waiting change of `agent` and records `reason`; returns
    /// whether there was one.
    ///
    /// # Errors
    /// The text of a failed write.
    pub(crate) fn drop_pending(&self, agent: AgentId, reason: &str) -> Result<bool, String> {
        self.agents
            .use_cases()
            .update_definition
            .drop_pending(agent, reason)
            .map_err(|error| error.to_string())
    }

    /// Records that a change that was already taken was dropped.
    pub(crate) fn note_pending_dropped(&self, agent: AgentId, reason: &str) {
        let noted = self
            .agents
            .use_cases()
            .update_definition
            .note_pending_dropped(agent, reason);
        if let Err(error) = noted {
            self.raise(Some(&error.to_string()));
        }
    }

    /// The agent that a start request names, or `None` for a request that
    /// names none.
    fn started_agent(&self, request: &Request) -> Option<AgentId> {
        let text = |name: &str| request.fields.get(name).and_then(Value::as_str);
        if request.kind == CONTINUE_REQUEST {
            let session_id = SessionId::from_str(text("session_id")?).ok()?;
            return self
                .agents
                .use_cases()
                .continue_session
                .agent_of(session_id)
                .ok()?;
        }
        AgentId::from_str(text("agent_id")?).ok()
    }

    /// Before a start, under the status order: the own change that waited
    /// for the agent to stop goes in now, so the session starts with it.
    fn apply_pending_before_start(&self, request: &Request) {
        if !STARTING_REQUESTS.contains(&request.kind.as_str()) {
            return;
        }
        if let Some(agent) = self.started_agent(request) {
            self.pending_apply.apply(agent);
            self.publish_recorded();
        }
    }

    /// Tells every client of the record entries that this thread wrote
    /// outside the handler of a request.
    fn publish_recorded(&self) {
        for event in take_recorded_events() {
            self.events.publish(&event);
        }
    }

    /// `agent.cancel_pending_change {agent_id}`: the person clears the own
    /// change that waits for the agent to stop.
    fn cancel_pending_change(&self, request: &Request) -> Response {
        let Some(agent) = request
            .fields
            .get("agent_id")
            .and_then(Value::as_str)
            .and_then(AgentId::from_uuid_text)
        else {
            return Response::failure(request.id, ErrorCode::Invalid, "agent_id is not valid");
        };
        let dropped = self.drop_pending(agent, CANCELLED_PENDING_REASON);
        self.publish_recorded();
        match dropped {
            Ok(was_pending) => {
                Response::success(request.id, serde_json::json!({ "cancelled": was_pending }))
            }
            Err(error) => Response::failure(request.id, ErrorCode::Internal, error),
        }
    }

    /// Clears the waiting change of archived agents, which an archive takes
    /// out of the active office (0074 D14).
    pub(crate) fn forget_pending_of(&self, agents: &[AgentId]) {
        for agent in agents {
            if let Err(error) = self.drop_pending(*agent, ARCHIVED_PENDING_REASON) {
                self.raise(Some(&error));
            }
        }
        self.publish_recorded();
    }

    /// Whether `agent` has an environment variable among its office
    /// additions (0037/FR-008).
    ///
    /// # Errors
    /// The text of a failed read of the additions.
    pub(crate) fn has_environment_additions(&self, agent: AgentId) -> Result<bool, String> {
        self.agents
            .use_cases()
            .get_office_additions
            .handle(agent)
            .map(|view| !view.record.additions.env().is_empty())
            .map_err(|error| error.to_string())
    }

    /// The stored status of each agent. Empty when the read fails, so that a
    /// failed read announces nothing extra.
    fn agent_statuses(&self) -> HashMap<AgentId, AgentStatus> {
        self.agents
            .use_cases()
            .list_agents
            .handle()
            .map_or_default(|agents| {
                agents
                    .into_iter()
                    .map(|agent| (agent.id, agent.status))
                    .collect()
            })
    }

    /// The status events of agents whose stored status changed since
    /// `before`. A start that fails can still leave an agent `failed`, for
    /// example when its session cannot be stored; it has no answer to carry
    /// the event, so a window would show `starting` until it reloads.
    fn status_events_since(&self, before: &HashMap<AgentId, AgentStatus>) -> Vec<Event> {
        self.agent_statuses()
            .into_iter()
            .filter(|(id, status)| before.get(id).is_some_and(|was| was != status))
            .map(|(id, status)| agent_status_event(id, status, None))
            .collect()
    }

    fn run_definition_as(&self, request: &Request, actor: Actor) -> DefinitionAnswered {
        let _scope = ActorScope::enter(actor);
        let Ran {
            response,
            changed,
            is_persona_changed,
            ..
        } = self.run_detailed(request);
        DefinitionAnswered {
            response,
            changed,
            is_persona_changed,
        }
    }

    /// The answer, and the events it causes, of one request on the
    /// blocking pool it always runs on. The agent-call gateway forwards a
    /// checked request here, so both entrances share one handler and one
    /// ordering.
    pub(crate) fn run(&self, request: &Request) -> Response {
        if request.kind == CANCEL_PENDING_REQUEST {
            return self.cancel_pending_change(request);
        }
        self.run_detailed(request).response
    }

    /// Waits until the sweep of 0017 is over, as each request that starts a
    /// CLI does; `Err` when the server stops first.
    pub(crate) async fn wait_for_sweep(&self) -> Result<(), ServerStopping> {
        self.sweep_gate.wait_until_done().await
    }

    /// Drops what deleted agents left behind: their holds (0007 D10), their
    /// Needs you items (0008 D2) and the confirmation items of a deleted
    /// asker or target (0074 D14), the schedules that sent to them (0025
    /// D13), their secret grants (0026/FR-009), and their pending retries
    /// with their marks (0057 D11).
    fn forget_deleted_agents(&self) {
        self.holds.forget_deleted_agents();
        self.needs_you.forget_deleted_agents();
        self.needs_you.stale_confirmations_of_deleted_agents();
        if let Some(schedules) = self.schedules.get() {
            schedules.forget_removed_targets();
        }
        if let Some(secrets) = &self.secrets {
            secrets.forget_deleted_agents();
        }
        self.forget_deleted_retries();
    }

    /// As `run`, and keeps the answer of the start that a temp create makes.
    pub(crate) fn run_detailed(&self, request: &Request) -> Ran {
        if request.kind == ACTIONS_REQUEST {
            let (response, disk_failure) = self.audit.handle(request);
            self.raise(disk_failure.as_deref());
            return response.into();
        }
        if request.kind == KEEP_AWAKE_REQUEST
            && let Some(refusal) = self.keep_awake_refusal(request)
        {
            return refusal.into();
        }
        // Held to the end of the request, which includes the start of a new
        // temp, so the watcher never judges the temp before its start.
        let _creating = self
            .temps
            .as_ref()
            .filter(|_| is_temp_create(request))
            .map(|temps| temps.endings.begin_create());
        // Held to the end of the request, which is where the start reads it.
        let _checks = self.check_starts_ahead(request);
        let _turn = ORDERED_REQUESTS.contains(&request.kind.as_str()).then(|| {
            self.status_order
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        });
        if let Some(response) = self.temp_answer(request) {
            return response.into();
        }
        if refused_while_stopping(&request.kind, self.stopping.load(Ordering::SeqCst)) {
            return Response::failure(request.id, ErrorCode::Stopping, STOPPING_MESSAGE).into();
        }
        self.apply_pending_before_start(request);
        if let Some(response) = self.run_office_retry(request) {
            return response.into();
        }
        let taken_retry = self.take_retry_for_start(request);
        // Taken after the status order and held to the end of the function,
        // which is after the events are published.
        let _task_turn = TASK_REQUESTS.contains(&request.kind.as_str()).then(|| {
            self.task_order
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        });
        // Drop what an earlier request on this thread left behind.
        drop(take_recorded_events());
        let had_place = self.has_place(request);
        let deleting = self.temps_before_delete(request);
        let statuses_before = fills_in_status_events(&request.kind).then(|| self.agent_statuses());
        let memory = self
            .memory
            .as_ref()
            .map(|memory| memory.begin_delete(request));
        let memory = match memory.transpose() {
            Ok(memory) => memory,
            Err(refusal) => return refusal.into(),
        };
        let Handled {
            mut response,
            mut events,
            disk_failure,
            changed,
            is_persona_changed,
        } = self.agents.handle(request);
        drop(memory);
        self.raise(disk_failure.as_deref());
        if let Some(before) = statuses_before
            && matches!(response, Response::Failure { .. })
        {
            events.extend(self.status_events_since(&before));
            self.publish_taken_retry_failure(request, taken_retry.as_ref());
        }
        if request.kind == DELETE_REQUEST {
            // A subtree delete takes the same path. It runs on failure too,
            // because a subtree delete that fails part way keeps the agents it
            // already deleted, and each cleanup is idempotent.
            self.forget_deleted_agents();
        }
        self.record_refused_person_create(request, &response);
        self.apply_kept_settings(request, &response);
        if request.kind == PROJECT_DELETE_REQUEST && matches!(response, Response::Success { .. }) {
            self.stale_project_items(request);
            // The weekly review of its memory goes too (0101/FR-010).
            if let Some(schedules) = self.schedules.get() {
                schedules.forget_removed_targets();
            }
        }
        if request.kind == DELETE_REQUEST || request.kind == PROJECT_DELETE_REQUEST {
            // The board cards that named the agent, a temp that ended
            // included, or the project lose that link (0029/FR-003). It is
            // idempotent, so it also runs when the delete failed.
            if let Some(board) = &self.board {
                board.forget_gone_links();
            }
        }
        self.add_what_the_host_knows(request, &mut response);
        // The agent's own events go first, so a client knows a new agent
        // before the tree names it.
        let tree_change = tree_cause(request, &response, had_place).map(tree_event);
        for event in events
            .iter()
            .chain(&tree_change)
            .chain(&take_recorded_events())
        {
            self.events.publish(event);
        }
        self.release_hold_of_started_ceo(request, &response);
        let start = self.after_temp_request(request, &response, &deleting);
        self.give_new_name(request, &mut response);
        Ran {
            response,
            start,
            changed,
            is_persona_changed,
        }
    }

    /// The person's start of a CEO also ends the hold that the office put on
    /// it (0118/FR-001). Without this the CEO would run while every request of
    /// it and of the agents below it is still refused.
    fn release_hold_of_started_ceo(&self, request: &Request, response: &Response) {
        if !is_accepted_start_by_person(request, response, ActorScope::current()) {
            return;
        }
        let Some(agent) = self.started_agent(request) else {
            return;
        };
        match self.is_ceo(agent) {
            Ok(true) => self.holds.release_after_start(agent),
            Ok(false) => {}
            Err(message) => self.raise(Some(&message)),
        }
    }

    /// Whether the tree gives `agent` the CEO role; the agent store has no
    /// role.
    ///
    /// # Errors
    /// The text of a failed read.
    fn is_ceo(&self, agent: AgentId) -> Result<bool, String> {
        let rows = self
            .hierarchy
            .store_snapshot()
            .map_err(|error| error.to_string())?;
        Ok(rows
            .iter()
            .any(|row| row.agent_id == agent && matches!(row.role, Some(Role::Ceo))))
    }

    /// The fields of the agents in an answer that no store of the agent module
    /// holds.
    fn add_what_the_host_knows(&self, request: &Request, response: &mut Response) {
        self.add_last_lines(response);
        self.add_hook_states(response);
        self.add_keep_awake_states(response);
        self.add_name_arrivals(request, response);
        if request.kind.starts_with(AGENT_PREFIX) {
            self.add_places(response);
        }
        if request.kind == LIST_ARCHIVED_REQUEST {
            self.add_last_places(response);
        }
    }

    /// Gives the name of a kept rename to the CLI and says in the answer
    /// whether the CLI shows it. The events of the rename are published by
    /// now, because this can take 10 seconds.
    fn give_new_name(&self, request: &Request, response: &mut Response) {
        let Some(names) = self
            .session_names
            .as_ref()
            .filter(|_| request.kind == RENAME_REQUEST)
        else {
            return;
        };
        let Response::Success { result, .. } = response else {
            return;
        };
        let agent_id = result["agent_id"]
            .as_str()
            .and_then(|text| AgentId::from_str(text).ok());
        let (Some(agent_id), Some(fields)) = (agent_id, result.as_object_mut()) else {
            return;
        };
        let (state, reason) = match names.give(agent_id, ActorScope::current()) {
            NameInCli::Shown => ("shown", None),
            NameInCli::Waiting => ("waiting", None),
            NameInCli::OfficeOnly(reason) => ("office_only", Some(reason)),
        };
        fields.insert("cli".to_owned(), Value::from(state));
        if let Some(reason) = reason {
            fields.insert("reason".to_owned(), Value::from(reason));
        }
    }

    /// Says on each `session.list` line with a name that the CLI does not show
    /// when the CLI gets it, if it does (0109). A session that ended gets it at
    /// the next continue only while it can be continued.
    fn add_name_arrivals(&self, request: &Request, response: &mut Response) {
        let (Some(names), Response::Success { result, .. }) = (&self.session_names, response)
        else {
            return;
        };
        if request.kind != SESSION_LIST_REQUEST {
            return;
        }
        for line in result.as_array_mut().into_iter().flatten() {
            if line["name_in_cli"] != Value::Bool(false) {
                continue;
            }
            let agent_id = line["agent_id"].as_str().map(AgentId::from_str);
            let (Some(Ok(agent_id)), Some(session)) = (agent_id, line["id"].as_str()) else {
                continue;
            };
            let can_continue = line["ended_at"].is_null() || line["can_continue"] == true;
            let arrival = names
                .arrival(agent_id, session)
                .filter(|arrival| can_continue || *arrival != NameArrival::AtNextContinue);
            if let Some(arrival) = arrival {
                line["name_arrival"] = Value::from(arrival.as_str());
            }
        }
    }

    /// A kept setting that applies at once: the idle time, and the switch of
    /// the schedules that agents made.
    fn apply_kept_settings(&self, request: &Request, response: &Response) {
        if let Some(minutes) = kept_idle_minutes(request, response) {
            // The change applies at once, not at the next round (0018/FR-001).
            if let Some(setting) = self.idle_setting.get() {
                setting.apply(minutes);
            }
        }
        if switched_agent_schedules_off(request, response) {
            // Every agent-made schedule that is on goes off with the setting
            // (0035/FR-008); the setting is already stored, so a request of an
            // agent that follows is refused.
            if let Some(schedules) = self.schedules.get() {
                schedules.switch_off_agent_schedules();
            }
        }
    }

    /// The open items that asked to delete the project become stale.
    fn stale_project_items(&self, request: &Request) {
        if let Some(project_id) = request.fields.get("project_id").and_then(Value::as_str) {
            self.needs_you
                .stale_confirmations_of_target(project_id, PROJECT_DELETED_REASON);
        }
    }

    /// The refusal of a keep-awake switch for an agent that is no CEO of the
    /// tree. An id that is missing or not valid goes on to the handler, which
    /// names it.
    fn keep_awake_refusal(&self, request: &Request) -> Option<Response> {
        let agent = AgentId::from_uuid_text(request.fields.get("agent_id")?.as_str()?)?;
        match self.is_ceo(agent) {
            Ok(true) => None,
            Ok(false) => Some(Response::failure(
                request.id,
                ErrorCode::Invalid,
                NOT_A_CEO_REFUSAL,
            )),
            Err(message) => {
                self.raise(Some(&message));
                Some(Response::failure(request.id, ErrorCode::Internal, message))
            }
        }
    }

    /// A temp create of the person that fails makes no agent, so the refusal
    /// goes to the office's record. A create of an agent or a schedule has its
    /// own record.
    fn record_refused_person_create(&self, request: &Request, response: &Response) {
        let Response::Failure { message, .. } = response else {
            return;
        };
        if is_temp_create(request)
            && ActorScope::current() == Actor::User
            && let Some(journal) = &self.person_refusals
        {
            journal.temp_create_refused(message);
        }
    }

    /// The answer of a request that the temp rules decide before it runs: the
    /// end check, or the start of a temp that ends (0020 D7).
    fn temp_answer(&self, request: &Request) -> Option<Response> {
        if request.kind == END_CHECK_REQUEST {
            return Some(self.temps.as_ref().map_or_else(
                || Response::failure(request.id, ErrorCode::NotFound, NO_TEMPS),
                |temps| temps.endings.end_check(request),
            ));
        }
        let ending = self
            .temps
            .as_ref()
            .is_some_and(|temps| temps.endings.refuses(request));
        ending.then(|| Response::failure(request.id, ErrorCode::Conflict, ENDING_MESSAGE))
    }

    /// The temps that a delete by the person removes, read before it runs.
    fn temps_before_delete(&self, request: &Request) -> Vec<TempSnapshot> {
        let Some(temps) = self
            .temps
            .as_ref()
            .filter(|_| request.kind == DELETE_REQUEST)
        else {
            return Vec::new();
        };
        match self.hierarchy.store_snapshot() {
            Ok(rows) => temps.before_delete(&rows, request),
            Err(error) => {
                self.raise(Some(&error.to_string()));
                Vec::new()
            }
        }
    }

    /// The work after a request that concerns temps: the finished entries of
    /// deleted temps, and the start and objective of a new temp.
    fn after_temp_request(
        &self,
        request: &Request,
        response: &Response,
        deleting: &[TempSnapshot],
    ) -> Option<Response> {
        let temps = self.temps.as_ref()?;
        if request.kind == DELETE_REQUEST {
            temps.after_delete(deleting, request, response);
        } else if request.kind == CREATE_REQUEST {
            return self.start_new_temp(temps, response);
        }
        None
    }

    /// D5: starts the temp as its creator, then queues its objective at the
    /// head of its queue. A start that fails leaves the temp failed, which
    /// the watcher ends.
    fn start_new_temp(&self, temps: &TempHooks, response: &Response) -> Option<Response> {
        let Response::Success { result, .. } = response else {
            return None;
        };
        let objective = result.pointer("/temp/objective").and_then(Value::as_str);
        let (agent_id, objective) = result
            .get("id")
            .and_then(Value::as_str)
            .and_then(AgentId::from_uuid_text)
            .zip(objective)?;
        let mut fields = serde_json::Map::new();
        fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
        let started = self.run(&Request {
            id: OWN_REQUEST_ID,
            kind: START_REQUEST.to_owned(),
            fields,
        });
        // A temp that a schedule run creates gets its objective from the run,
        // which settles its history from what the queue does with the text
        // (0034/FR-002). A refusal is journaled by the handler itself.
        if !matches!(ActorScope::current(), Actor::Schedule(_)) {
            let _ = recorded_and_published(&self.events, || {
                temps
                    .directives
                    .queue_objective(agent_id, objective, ActorScope::current())
            });
        }
        self.events.publish(&temp_changed_event());
        Some(started)
    }

    /// The sign-in, version, and presence checks of the agent that a start
    /// request names, or of the session's agent for a continue. A request it
    /// cannot read gets no check here; the start then checks in place.
    fn check_starts_ahead(&self, request: &Request) -> Option<StartChecksScope> {
        let launcher = self.sign_in.as_ref()?;
        // A stopping server refuses the start anyway.
        let is_stopping = self.stopping.load(Ordering::SeqCst);
        if is_stopping || !STARTING_REQUESTS.contains(&request.kind.as_str()) {
            return None;
        }
        let text = |name: &str| request.fields.get(name).and_then(Value::as_str);
        if request.kind == CONTINUE_REQUEST {
            let session_id = SessionId::from_str(text("session_id")?).ok()?;
            return launcher.check_starts_ahead_of_session(session_id);
        }
        let agent_id = AgentId::from_str(text("agent_id")?).ok()?;
        // A retry without the status options never asks their gate. A retry
        // without the briefing keeps them, so it is checked as any start.
        if request.kind == RETRY_START_REQUEST && self.retries_without_status_options(agent_id) {
            return launcher.check_retry_ahead(agent_id);
        }
        // The one new session after a refused continue (`after_session`)
        // continues nothing.
        let continues_latest = CONTINUING_REQUESTS.contains(&request.kind.as_str())
            && !request.fields.contains_key("after_session");
        if continues_latest {
            return launcher.check_starts_ahead_of_latest_session(agent_id);
        }
        launcher.check_starts_ahead(agent_id)
    }

    /// True when the agent that a delete names holds a place in the tree
    /// before the delete runs; after it, the place is gone. A failed read
    /// raises the storage alert and counts as no place.
    ///
    /// The read runs outside the tree exclusion, which the delete takes
    /// inside the hierarchy module. A place change by another client between
    /// the read and the delete can pick the wrong cause or skip the event.
    /// That costs one missing or one extra re-read of the tree, which is
    /// harmless, and a bridge to hold the exclusion across both steps would
    /// cost more than the re-read it saves.
    fn has_place(&self, request: &Request) -> bool {
        if request.kind != DELETE_REQUEST {
            return false;
        }
        let Some(agent_id) = request
            .fields
            .get("agent_id")
            .and_then(Value::as_str)
            .and_then(|id| AgentId::from_str(id).ok())
        else {
            return false;
        };
        match self.hierarchy.row_places() {
            Ok(places) => places
                .get(&agent_id)
                .is_some_and(|place| place.role.is_some()),
            Err(error) => {
                self.raise(Some(&error.to_string()));
                false
            }
        }
    }

    /// Fills `last_line` into every agent object the response carries, so
    /// `agent.list` shows the text the panel shows. The live updates arrive
    /// as `agent.line` events, so the events of this response need nothing.
    fn add_last_lines(&self, response: &mut Response) {
        let Response::Success { result, .. } = response else {
            return;
        };
        fill_last_lines(result, &|agent_id| {
            self.runtime
                .current_run(agent_id)
                .and_then(|run| self.terminals.last_line(agent_id, run))
        });
    }

    /// Fills `hook` into every agent object the response carries, so that
    /// `agent.list` shows the status source (0024/FR-019). The live updates
    /// arrive as `hook.changed` events.
    fn add_hook_states(&self, response: &mut Response) {
        let (Some(hooks), Response::Success { result, .. }) = (&self.hooks, response) else {
            return;
        };
        fill_hook_states(result, &|agent_id| hooks.state(agent_id));
    }

    /// Fills `keep_awake_state` into every agent object the response
    /// carries (0088/FR-005). The live updates arrive as `keep_awake.changed`
    /// events.
    fn add_keep_awake_states(&self, response: &mut Response) {
        let (Some(states), Response::Success { result, .. }) = (&self.keep_awake_states, response)
        else {
            return;
        };
        fill_keep_awake_states(result, &|agent_id| states.get(agent_id));
    }

    /// Fills `archive.last_place` into every archived agent object the
    /// response carries, read from the hierarchy at answer time. A failed
    /// read raises the storage alert and leaves each place null.
    fn add_last_places(&self, response: &mut Response) {
        let Response::Success { result, .. } = response else {
            return;
        };
        let places = self.hierarchy.last_places().unwrap_or_else(|error| {
            self.raise(Some(&error.to_string()));
            HashMap::new()
        });
        fill_last_places(result, &places);
    }

    /// Fills `role` and `team` into every agent object the response
    /// carries, read from the hierarchy at answer time, so a rename or a
    /// placement shows in the next answer (hierarchy-protocol.md: `team` is
    /// the team's display name, never a key). A failed read raises the
    /// storage alert and leaves both fields null.
    fn add_places(&self, response: &mut Response) {
        let Response::Success { result, .. } = response else {
            return;
        };
        let places = self.hierarchy.row_places().unwrap_or_else(|error| {
            self.raise(Some(&error.to_string()));
            HashMap::new()
        });
        fill_places(result, &places);
    }

    /// The state of the caller's descendants for `agent.subtree` (0014). It
    /// reads stored state and each running session's quiet time, and takes
    /// neither the status order, nor the task order, nor the tree exclusion,
    /// so a read blocks no change of the office (spec A11, plan D10).
    ///
    /// # Errors
    /// The text of a failed read of the tree, the agents, or Needs you; the
    /// failure also raises the storage alert, as the other reads here do.
    pub(crate) fn subtree_status(&self, caller: AgentId, holds: &[Hold]) -> Result<Value, String> {
        let read_failed = |error: &dyn std::fmt::Display| {
            let message = error.to_string();
            self.raise(Some(&message));
            message
        };
        let rows = self
            .hierarchy
            .store_snapshot()
            .map_err(|error| read_failed(&error))?;
        let agents = self
            .agents
            .use_cases()
            .list_agents
            .handle()
            .map_err(|error| read_failed(&error))?;
        let waiting: HashSet<AgentId> = self
            .needs_you
            .list()
            .map_err(|error| read_failed(&error))?
            .iter()
            .map(|item| item.agent_id)
            .collect();
        let state = SubtreeState {
            rows: &rows,
            agents: &agents,
            waiting: &waiting,
            holds,
        };
        let now = SystemClock.now();
        let last_output_at = |agent_id| {
            self.runtime
                .quiet_for(agent_id)
                .map(|quiet| time_before(now, quiet))
        };
        Ok(Value::Array(subtree_entries(
            &state,
            caller,
            &last_output_at,
        )))
    }

    pub(super) fn retries(&self) -> Option<&GatewayRetries> {
        self.retries.as_deref()
    }

    /// The ids of every stored agent; `None`, with the alert raised, when
    /// the list cannot be read.
    pub(super) fn agent_ids(&self) -> Option<HashSet<AgentId>> {
        match self.agents.use_cases().list_agents.handle() {
            Ok(agents) => Some(agents.into_iter().map(|agent| agent.id).collect()),
            Err(error) => {
                self.raise(Some(&error.to_string()));
                None
            }
        }
    }

    pub(super) fn agents_handle(&self, request: &Request) -> Handled {
        self.agents.handle(request)
    }

    pub(super) fn raise_disk_failure(&self, disk_failure: Option<&str>) {
        self.raise(disk_failure);
    }

    pub(super) fn publish_status(
        &self,
        agent_id: AgentId,
        status: AgentStatus,
        detail: Option<&str>,
    ) {
        self.events
            .publish(&agent_status_event(agent_id, status, detail));
    }

    pub(super) fn publish_event(&self, event: &Event) {
        self.events.publish(event);
    }

    pub(super) fn status_order(&self) -> &StatusOrder {
        &self.status_order
    }

    pub(super) fn stopping_flag(&self) -> &StoppingFlag {
        &self.stopping
    }

    fn raise(&self, disk_failure: Option<&str>) {
        if let Some(message) = disk_failure {
            self.storage_alerts.report_disk_failure(message);
        }
    }
}

/// The `hierarchy.changed` cause of a successful agent request that
/// changes the tree: a create with a `role` places the agent, a delete
/// removes its place (or a whole subtree), a stop of a subtree changes the
/// states the tree shows. A failed request changed nothing, and neither
/// did a delete of an agent that had no place.
fn tree_cause(request: &Request, response: &Response, had_place: bool) -> Option<&'static str> {
    if !matches!(response, Response::Success { .. }) {
        return None;
    }
    let covers_subtree = request
        .fields
        .get("include_descendants")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    match request.kind.as_str() {
        CREATE_REQUEST => request
            .fields
            .get("role")
            .is_some_and(|role| !role.is_null())
            .then_some(CAUSE_AGENT_PLACED),
        DELETE_REQUEST if !had_place => None,
        DELETE_REQUEST if covers_subtree => Some(CAUSE_SUBTREE_DELETED),
        DELETE_REQUEST => Some(CAUSE_AGENT_UNPLACED),
        STOP_REQUEST => covers_subtree.then_some(CAUSE_SUBTREE_STOPPED),
        _ => None,
    }
}

/// Writes `last_line` into every agent object of a response result: the list
/// is an array of agents, every other agent response is one agent.
fn fill_last_lines(result: &mut Value, last_line: &dyn Fn(AgentId) -> Option<String>) {
    for agent in agent_objects(result) {
        let Some(id) = agent.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Ok(agent_id) = AgentId::from_str(id) else {
            continue;
        };
        let line = last_line(agent_id).map_or(Value::Null, Value::String);
        if let Some(agent) = agent.as_object_mut() {
            agent.insert("last_line".to_owned(), line);
        }
    }
}

/// Writes `hook` into every agent object of a response result.
fn fill_hook_states(result: &mut Value, state_of: &dyn Fn(AgentId) -> Option<HookState>) {
    for agent in agent_objects(result) {
        let Some(agent_id) = agent
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| AgentId::from_str(id).ok())
        else {
            continue;
        };
        if let Some(agent) = agent.as_object_mut() {
            agent.insert("hook".to_owned(), hook_json(state_of(agent_id).as_ref()));
        }
    }
}

/// Writes `role` and `team` into every agent object of a response result;
/// an agent outside the hierarchy gets null for both. An object without an
/// agent `id` is not an agent (the worktree answers of 0010) and stays as
/// it is.
pub(super) fn fill_places(result: &mut Value, places: &HashMap<AgentId, RowPlace>) {
    for agent in agent_objects(result) {
        let Some(agent_id) = agent
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| AgentId::from_str(id).ok())
        else {
            continue;
        };
        let place = places.get(&agent_id);
        let role = place
            .and_then(|place| place.role)
            .map_or(Value::Null, |role| Value::from(role.as_str()));
        let team = place
            .and_then(|place| place.team_name.clone())
            .map_or(Value::Null, Value::String);
        if let Some(agent) = agent.as_object_mut() {
            agent.insert("role".to_owned(), role);
            agent.insert("team".to_owned(), team);
        }
    }
}

/// The agent objects of a response result: the list is an array of
/// agents, every other agent response is one agent.
pub(super) fn agent_objects(result: &mut Value) -> Vec<&mut Value> {
    match result {
        Value::Array(agents) => agents.iter_mut().collect(),
        agent @ Value::Object(_) => vec![agent],
        _ => Vec::new(),
    }
}

/// True for an `agent.create` that makes a temp.
fn is_temp_create(request: &Request) -> bool {
    request.kind == CREATE_REQUEST && request.fields.get("temp") == Some(&Value::Bool(true))
}

/// Whether a failed request of this kind may leave a stored status that no
/// answer carries: a start that failed, or a refused delete whose stop ended
/// a run that waited for its retry (0057 D11).
fn fills_in_status_events(kind: &str) -> bool {
    STARTING_REQUESTS.contains(&kind) || kind == DELETE_REQUEST
}

/// True for a start request once the server is stopping. Checked after the
/// status lock is taken, which the interrupt holds while it sets the flag.
fn refused_while_stopping(kind: &str, stopping: bool) -> bool {
    stopping && STARTING_REQUESTS.contains(&kind)
}

/// True for a start, a continue, a wake, or a new task that the person asked
/// for and that the office accepted.
fn is_accepted_start_by_person(request: &Request, response: &Response, actor: Actor) -> bool {
    actor == Actor::User
        && STARTING_REQUESTS.contains(&request.kind.as_str())
        && matches!(response, Response::Success { .. })
}

/// The stored idle time of a kept `settings.set` of idle sleep, in minutes.
fn kept_idle_minutes(request: &Request, response: &Response) -> Option<u32> {
    let Response::Success { result, .. } = response else {
        return None;
    };
    if request.kind != SET_SETTING_REQUEST
        || result.get("key").and_then(Value::as_str) != Some(SettingKey::IdleSleepMinutes.as_str())
    {
        return None;
    }
    result.get("value")?.as_str()?.parse().ok()
}

/// True for a kept `settings.set` that leaves the agent schedule switch off.
/// The answer holds the stored value, so any spelling of off counts.
fn switched_agent_schedules_off(request: &Request, response: &Response) -> bool {
    let Response::Success { result, .. } = response else {
        return false;
    };
    request.kind == SET_SETTING_REQUEST
        && result.get("key").and_then(Value::as_str)
            == Some(SettingKey::AgentsManageSchedules.as_str())
        && result.get("value").and_then(Value::as_str) == Some(SWITCH_OFF_TEXT)
}

#[cfg(test)]
#[path = "agent_requests.tests.rs"]
mod tests;
