// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock};

use agent_application::queries::list_agents::ListAgentsHandler;
use agent_presentation::mappings::agent_changed_event;
use hierarchy_application::HoldService;
use hierarchy_presentation::{AGENT_REQUESTS, HierarchyHandlers, REQUEST_PREFIXES};
use kernel::AgentId;
use serde_json::Value;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Event, Request, Response};

use super::event_hub::EventHub;
use super::hold_requests::hold_changed_event;
use crate::bootstrap::StorageAlerts;
use crate::bridges::{ScheduleBridge, take_recorded_events};

/// The request whose `lead` object creates an agent (0002 contract).
const TEAM_CREATE_REQUEST: &str = "team.create";
/// The request that unplaces a team's agents, so they lose their role and
/// leave the subtrees above them. A request that changes the tree in any
/// other way, a new lead of a placed member included, shows in its events.
const TEAM_DELETE_REQUEST: &str = "team.delete";

/// Runs the `team.*` and `hierarchy.*` requests, and the `agent.*` requests
/// that change the tree. The use cases block, so each call runs on a
/// blocking thread. The events that a request causes go to every client.
#[derive(Clone)]
pub struct HierarchyGateway {
    handlers: Arc<HierarchyHandlers>,
    agents: ListAgentsHandler,
    holds: Arc<HoldService>,
    events: EventHub,
    storage_alerts: StorageAlerts,
    schedules: Arc<OnceLock<ScheduleBridge>>,
}

impl HierarchyGateway {
    #[must_use]
    pub fn new(
        handlers: Arc<HierarchyHandlers>,
        agents: ListAgentsHandler,
        holds: Arc<HoldService>,
        events: EventHub,
        storage_alerts: StorageAlerts,
    ) -> Self {
        Self {
            handlers,
            agents,
            holds,
            events,
            storage_alerts,
            schedules: Arc::default(),
        }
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
        spawn_blocking(move || gateway.run(&request))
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
        let handled = self.handlers.handle(request);
        if request.kind == TEAM_DELETE_REQUEST || !handled.events.is_empty() {
            self.forget_unplaced_makers();
        }
        let new_lead = self.new_lead_event(request, &handled.response);
        let kept_holds = kept_holds_event(&self.holds, &handled.response);
        for event in new_lead
            .iter()
            .chain(&handled.events)
            .chain(&kept_holds)
            .chain(&take_recorded_events())
        {
            self.events.publish(event);
        }
        handled.response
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

/// `hold.changed` after a change of place that gave agents holds of their
/// own (0040 contract), so every client shows them.
fn kept_holds_event(holds: &HoldService, response: &Response) -> Option<Event> {
    let Response::Success { result, .. } = response else {
        return None;
    };
    let kept_any = result
        .get("kept_holds")
        .and_then(Value::as_array)
        .is_some_and(|kept| !kept.is_empty());
    kept_any.then(|| hold_changed_event(&holds.list()))
}
