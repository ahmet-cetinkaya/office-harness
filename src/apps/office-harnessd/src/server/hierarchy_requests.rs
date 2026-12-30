// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock, PoisonError};

use agent_application::common::actor_scope::ActorScope;
use agent_application::common::approval_scope::ApprovalScope;
use agent_application::queries::list_agents::ListAgentsHandler;
use agent_presentation::mappings::agent_changed_event;
use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use hierarchy_application::{HoldService, TreeQuery};
use hierarchy_presentation::{AGENT_REQUESTS, HierarchyHandlers, REQUEST_PREFIXES};
use kernel::{Actor, AgentId};
use serde_json::Value;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Event, Request, Response};

use super::agent_requests::AgentGateway;
use super::archived_agents::{archived_event, restored_event};
use super::event_hub::EventHub;
use super::hold_requests::{hold_changed_event, without_archived};
use crate::bootstrap::StorageAlerts;
use crate::bridges::{
    ARCHIVED_REASON, MemoryScopes, NeedsYouBridge, ScheduleBridge, StatusOrder,
    TEAM_DELETED_REASON, take_recorded_events,
};

/// The request whose `lead` object creates an agent (0002 contract).
const TEAM_CREATE_REQUEST: &str = "team.create";
/// The request that unplaces a team's agents, so they lose their role and
/// leave the subtrees above them. A request that changes the tree in any
/// other way, a new lead of a placed member included, shows in its events.
const TEAM_DELETE_REQUEST: &str = "team.delete";
const ARCHIVE_REQUEST: &str = "agent.archive";
const RESTORE_REQUEST: &str = "agent.restore";

/// Runs the `team.*` and `hierarchy.*` requests, and the `agent.*` requests
/// that change the tree. The use cases block, so each call runs on a
/// blocking thread. The events that a request causes go to every client.
#[derive(Clone)]
pub struct HierarchyGateway {
    handlers: Arc<HierarchyHandlers>,
    agents: ListAgentsHandler,
    holds: Arc<HoldService>,
    tree: Arc<TreeQuery>,
    events: EventHub,
    storage_alerts: StorageAlerts,
    schedules: Arc<OnceLock<ScheduleBridge>>,
    /// What an archive cleans up besides the tree (0044 D7).
    archive_effects: Option<ArchiveEffects>,
    /// Drops the own change that waits for an archived agent (0074 D14).
    pending_changes: Option<Arc<AgentGateway>>,
    /// The memory that a deleted team takes along (0100/FR-007).
    memory: Arc<MemoryScopes>,
}

/// What the host does around an archive: the order it keeps with starts, and
/// the items and queue entries of the agents it archived.
#[derive(Clone)]
struct ArchiveEffects {
    status_order: StatusOrder,
    needs_you: NeedsYouBridge,
    directives: Arc<SendDirectiveHandler>,
}

impl HierarchyGateway {
    #[must_use]
    pub fn new(
        handlers: Arc<HierarchyHandlers>,
        agents: ListAgentsHandler,
        holds: Arc<HoldService>,
        tree: Arc<TreeQuery>,
        events: EventHub,
        (storage_alerts, memory): (StorageAlerts, Arc<MemoryScopes>),
    ) -> Self {
        Self {
            handlers,
            agents,
            holds,
            tree,
            events,
            storage_alerts,
            schedules: Arc::default(),
            archive_effects: None,
            pending_changes: None,
            memory,
        }
    }

    /// Lets an archive hold the status order across its stops, so no start
    /// comes between a stop and the archive mark, and remove the Needs you
    /// items and the waiting directives of the agents it archived (0044 D5,
    /// D7).
    #[must_use]
    pub fn with_archive_effects(
        mut self,
        status_order: StatusOrder,
        needs_you: NeedsYouBridge,
        directives: Arc<SendDirectiveHandler>,
    ) -> Self {
        self.archive_effects = Some(ArchiveEffects {
            status_order,
            needs_you,
            directives,
        });
        self
    }

    /// Lets an archive drop the own change that waits for the agents it
    /// archived.
    #[must_use]
    pub fn with_pending_changes(mut self, agents: AgentGateway) -> Self {
        self.pending_changes = Some(Arc::new(agents));
        self
    }

    /// Connects the schedule bridge, which switches off the agent-made
    /// schedules whose maker a delete of a team unplaced (0035 D10). Every
    /// clone of the gateway shares the connection.
    pub fn connect_schedules(&self, schedules: ScheduleBridge) {
        // The server connects once; a second call has nothing to change.
        let _ = self.schedules.set(schedules);
    }

    /// True for the requests that this gateway answers: the whole of
    /// `team.` and `hierarchy.`, and `agent.move`.
    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        AGENT_REQUESTS.contains(&kind)
            || REQUEST_PREFIXES
                .iter()
                .any(|prefix| kind.starts_with(prefix))
    }

    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        // Only the window reaches this entrance: a lead that `team.create`
        // makes here starts with the person's approved values (0074 D10).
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

    /// Runs a request for `actor` on a blocking thread, through the same
    /// `run` as the person's, outside the approval of the window, so the
    /// record entries name `actor` and every window hears the change. The
    /// agent structure route calls it after its own checks (0074 D5).
    pub(crate) async fn handle_as(&self, request: Request, actor: Actor) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || {
            let _scope = ActorScope::enter(actor);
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

    /// The scan runs on failure too, because it is idempotent.
    fn forget_unplaced_makers(&self) {
        if let Some(schedules) = self.schedules.get() {
            schedules.forget_removed_targets();
        }
    }

    /// Publishes the new lead first, so a client knows the agent before the
    /// tree names it, and the action records last, after the change itself.
    fn run(&self, request: &Request) -> Response {
        // Drop what an earlier request on this thread left behind.
        drop(take_recorded_events());
        // Held to the end of the request, as the stop of a subtree holds it.
        let _turn = self.archive_turn(request);
        let memory = match self.memory.begin_delete(request) {
            Ok(memory) => memory,
            Err(refusal) => return refusal,
        };
        let handled = self.handlers.handle(request);
        drop(memory);
        self.forget_archived_agents(request, &handled.response);
        self.stale_team_items(request, &handled.response);
        if request.kind == TEAM_DELETE_REQUEST || !handled.events.is_empty() {
            self.forget_unplaced_makers();
        }
        let new_lead = self.new_lead_event(request, &handled.response);
        let kept_holds = self.kept_holds_event(request, &handled.response);
        let moved = self.moved_agents_event(request, &handled.response);
        for event in moved
            .iter()
            .chain(&new_lead)
            .chain(&handled.events)
            .chain(&kept_holds)
            .chain(&take_recorded_events())
        {
            self.events.publish(event);
        }
        handled.response
    }

    /// The status order for an archive or a restore, which takes its turn as
    /// the stop of a subtree does: a start that waits behind an archive finds
    /// the agent archived, and a delete that waits behind a restore finds it
    /// active.
    fn archive_turn(&self, request: &Request) -> Option<std::sync::MutexGuard<'_, ()>> {
        let effects = self
            .archive_effects
            .as_ref()
            .filter(|_| [ARCHIVE_REQUEST, RESTORE_REQUEST].contains(&request.kind.as_str()))?;
        Some(
            effects
                .status_order
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        )
    }

    /// After a team delete that worked: the open items that asked to delete
    /// that team become stale (0074 D14).
    fn stale_team_items(&self, request: &Request, response: &Response) {
        let (Some(effects), Response::Success { .. }) = (&self.archive_effects, response) else {
            return;
        };
        if request.kind != TEAM_DELETE_REQUEST {
            return;
        }
        if let Some(team_id) = request.fields.get("team_id").and_then(Value::as_str) {
            effects
                .needs_you
                .stale_confirmations_of_target(team_id, TEAM_DELETED_REASON);
        }
    }

    /// After an archive that worked: the Needs you items of the set go, and
    /// the directives and reports that wait for it or that it sent are
    /// withdrawn and recorded (0044 D7). The schedules follow in the scan
    /// that every change of the tree runs.
    fn forget_archived_agents(&self, request: &Request, response: &Response) {
        let (Some(effects), Response::Success { result, .. }) = (&self.archive_effects, response)
        else {
            return;
        };
        if request.kind != ARCHIVE_REQUEST {
            return;
        }
        self.memory.forget_archived();
        let mut agent_ids = agent_ids_at(result, "/archived", None);
        agent_ids.extend(agent_ids_at(result, "/ended_temps", None));
        effects.needs_you.forget_archived_agents(&agent_ids);
        if let Some(agents) = &self.pending_changes {
            agents.forget_pending_of(&agent_ids);
        }
        effects
            .needs_you
            .stale_confirmations_for(&agent_ids, ARCHIVED_REASON);
        effects.directives.withdraw_for(&agent_ids);
    }

    /// `hold.changed` after a change of place that gave agents holds of their
    /// own (0040 contract), so every client shows them, and after a restore,
    /// which shows the holds that the archive kept. The holds of archived
    /// agents stay out of it (0044/FR-002).
    fn kept_holds_event(&self, request: &Request, response: &Response) -> Option<Event> {
        let Response::Success { result, .. } = response else {
            return None;
        };
        let kept_any = result
            .get("kept_holds")
            .and_then(Value::as_array)
            .is_some_and(|kept| !kept.is_empty());
        (kept_any || request.kind == RESTORE_REQUEST).then(|| {
            let agents = self.agents.handle().unwrap_or_default();
            hold_changed_event(&without_archived(self.holds.list(), &agents))
        })
    }

    /// `agent.archived` or `agent.restored` for a successful archive or
    /// restore, which moves agents between the active and the archived list
    /// in every window (0044 contract). A failed read raises the storage
    /// alert: the change is stored, and the windows load the lists again.
    fn moved_agents_event(&self, request: &Request, response: &Response) -> Option<Event> {
        let Response::Success { result, .. } = response else {
            return None;
        };
        let built = match request.kind.as_str() {
            ARCHIVE_REQUEST => archived_event(
                &self.agents,
                &self.tree,
                &agent_ids_at(result, "/archived", None),
            ),
            RESTORE_REQUEST => restored_event(
                &self.agents,
                &self.tree,
                &agent_ids_at(result, "/restored", Some("agent_id")),
            ),
            _ => return None,
        };
        built
            .map_err(|error| self.storage_alerts.report_disk_failure(&error))
            .ok()
    }

    /// `agent.changed` for the lead that a successful `team.create` with a
    /// `lead` object made: a client adds agents to its list only on that
    /// event. A failed request made no agent, so it has none.
    fn new_lead_event(&self, request: &Request, response: &Response) -> Option<Event> {
        if request.kind != TEAM_CREATE_REQUEST || !request.fields.contains_key("lead") {
            return None;
        }
        let Response::Success { result, .. } = response else {
            return None;
        };
        let lead_agent_id = result
            .get("lead_agent_id")
            .and_then(Value::as_str)
            .and_then(AgentId::from_uuid_text)?;
        match self.agents.handle_one(lead_agent_id) {
            Ok(lead) => Some(agent_changed_event(&lead)),
            Err(error) => {
                // The team and its lead are saved; the read back failed, so
                // the clients learn of the disk fault instead of the agent.
                self.storage_alerts.report_disk_failure(&error.to_string());
                None
            }
        }
    }
}

/// The agent ids that an answer lists at `pointer`: the entries themselves,
/// or the `field` of each entry.
fn agent_ids_at(result: &Value, pointer: &str, field: Option<&str>) -> Vec<AgentId> {
    result
        .pointer(pointer)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| match field {
            Some(field) => entry.get(field),
            None => Some(entry),
        })
        .filter_map(Value::as_str)
        .filter_map(AgentId::from_uuid_text)
        .collect()
}
