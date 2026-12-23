// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::briefing_text_gate::BriefingTextGate;
use hierarchy_application::commands::hold::HoldService;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::AgentAction;
use kernel::{Actor, AgentId};
use secret_application::{SecretRedactor, SecretService};
use secret_presentation::{
    Handled, USER_REQUESTS, answer_available, answer_get, answer_get_not_granted,
    answer_user_request, secret_changed_event,
};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::event_hub::EventHub;
use crate::bootstrap::StorageAlerts;
use crate::bridges::SecretJournal;

/// The requests that change which values the office replaces.
const VALUE_CHANGES: [&str; 3] = ["secret.set", "secret.delete", "secret.reset"];
const READ_CAUSE: &str = "read";

/// Runs the secret requests: the person's `secret.*` requests on the user
/// connection, and an agent's `secret.available` and `secret.get` on the
/// agent connection (0026). Every request that changes a secret or reads one
/// goes into the action record and, on success, to the clients as
/// `secret.changed`. No record, event, or log line holds a value.
#[derive(Clone)]
pub struct SecretGateway {
    service: Arc<SecretService>,
    journal: SecretJournal,
    events: EventHub,
    holds: Arc<HoldService>,
    tree: Arc<TreeQuery>,
    redactor: Arc<SecretRedactor>,
    briefing_texts: BriefingTextGate,
    alerts: StorageAlerts,
}

impl SecretGateway {
    #[must_use]
    pub fn new(
        service: Arc<SecretService>,
        journal: SecretJournal,
        events: EventHub,
        guards: (Arc<HoldService>, Arc<TreeQuery>),
        values: (Arc<SecretRedactor>, BriefingTextGate),
        alerts: StorageAlerts,
    ) -> Self {
        let (holds, tree) = guards;
        let (redactor, briefing_texts) = values;
        let gateway = Self {
            service,
            journal,
            events,
            holds,
            tree,
            redactor,
            briefing_texts,
            alerts,
        };
        gateway.learn_values();
        gateway
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        USER_REQUESTS.contains(&kind)
    }

    /// A user request. The use cases block, so it runs on a blocking thread.
    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || {
            let handled = gateway.answer_held(request);
            gateway.finish(handled)
        })
        .await
        .unwrap_or_else(|error| task_failed(id, &error))
    }

    /// A person's request run on an agent's word, such as the revoke of a
    /// grant (0074): the change is recorded with `caller` as actor.
    pub(crate) async fn handle_for_agent(&self, caller: AgentId, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || {
            let handled = gateway.answer_held(request);
            gateway.finish_changed_by(handled, Actor::Agent(caller))
        })
        .await
        .unwrap_or_else(|error| task_failed(id, &error))
    }

    /// `secret.available` of an agent: the names and versions it may read. A
    /// hold refuses it; it counts toward no limit and writes no entry.
    pub async fn agent_available(&self, caller: AgentId, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || gateway.available_blocking(caller, &request))
            .await
            .unwrap_or_else(|error| task_failed(id, &error))
    }

    /// `secret.get` of an agent. The hold and the reads limit come first, so
    /// a name that does not exist counts toward the limit too (contract).
    pub async fn agent_get(&self, caller: AgentId, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || gateway.get_blocking(caller, &request))
            .await
            .unwrap_or_else(|error| task_failed(id, &error))
    }

    /// `secret.get` in the name of an archived agent: it answers and records
    /// as a secret that was never granted does (0044/FR-004, 0026/FR-007),
    /// so the caller learns nothing, and no hold or limit counts.
    pub async fn agent_get_archived(&self, caller: AgentId, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || gateway.finish(answer_get_not_granted(caller, &request)))
            .await
            .unwrap_or_else(|error| task_failed(id, &error))
    }

    /// Whether `agent` holds a grant on any secret now (0037/FR-008). The
    /// agent definition route asks it once per request.
    ///
    /// # Errors
    /// The text of a failed read of the grants.
    pub fn holds_grant(&self, agent: AgentId) -> Result<bool, String> {
        self.service
            .available(&agent)
            .map(|secrets| !secrets.is_empty())
            .map_err(|error| error.to_string())
    }

    /// Drops the grants of agents that were deleted (FR-009). The user's
    /// `agent.delete` calls this after it ran, and the start calls it once.
    pub fn forget_deleted_agents(&self) {
        match self.service.forget_deleted_agents() {
            Ok(true) => self.publish_store_change("revoked"),
            Ok(false) => {}
            Err(error) => self.alerts.report_disk_failure(&error.to_string()),
        }
    }

    fn available_blocking(&self, caller: AgentId, request: &Request) -> Response {
        let rows = match self.tree.store_snapshot() {
            Ok(rows) => rows,
            Err(error) => {
                return Response::failure(request.id, ErrorCode::Internal, error.to_string());
            }
        };
        if let Some(reason) = self.holds.refusal(caller, caller, &rows) {
            // Every hold refusal goes in the action record (0007/FR-010).
            self.journal
                .read_refused(caller, &format!("the list of secrets refused, {reason}"));
            return Response::failure(request.id, ErrorCode::Refused, reason);
        }
        answer_available(&self.service, caller, request)
    }

    fn get_blocking(&self, caller: AgentId, request: &Request) -> Response {
        let rows = match self.tree.store_snapshot() {
            Ok(rows) => rows,
            Err(error) => {
                let reason = error.to_string();
                self.journal.read_refused(caller, &reason);
                return Response::failure(request.id, ErrorCode::Internal, reason);
            }
        };
        if let Err(refusal) = self
            .holds
            .guard(caller, AgentAction::SecretRead, None, &rows)
        {
            self.journal
                .read_refused(caller, &format!("refused, {}", refusal.reason));
            return Response::failure(request.id, ErrorCode::Refused, refusal.reason);
        }
        self.finish(answer_get(&self.service, caller, request))
    }

    /// Answers a user request. One that changes the values holds the gate of
    /// the briefing texts until the office replaces the new values, so no text
    /// is stored or recorded between the two steps (0096/FR-002).
    fn answer_held(&self, request: Request) -> Handled {
        let _held = VALUE_CHANGES
            .contains(&request.kind.as_str())
            .then(|| self.briefing_texts.hold_for_values());
        answer_user_request(&self.service, request)
    }

    /// Records what the request said to record, tells the clients, and
    /// returns the answer.
    fn finish(&self, handled: Handled) -> Response {
        self.finish_changed_by(handled, Actor::User)
    }

    fn finish_changed_by(&self, handled: Handled, changer: Actor) -> Response {
        if let Some(change) = &handled.event
            && change.cause == READ_CAUSE
            && self.redactor.knows_no_value()
        {
            // The store was locked at the start and opened since.
            self.learn_values();
        }
        if let Some(entry) = &handled.entry {
            self.journal.write_changed_by(entry, changer);
        }
        if let Some(change) = &handled.event {
            self.events.publish(&secret_changed_event(change));
        }
        handled.response
    }

    /// Gives the redactor the values that open now (FR-012), under the gate,
    /// so an older set never replaces a newer one (0096 D8).
    fn learn_values(&self) {
        let _held = self.briefing_texts.hold_for_values();
        if let Err(error) = self.service.learn_values() {
            self.alerts.report_disk_failure(&error.to_string());
        }
    }

    fn publish_store_change(&self, cause: &'static str) {
        let change = secret_presentation::ChangeEvent {
            cause,
            name: None,
            agent_id: None,
        };
        self.events.publish(&secret_changed_event(&change));
    }
}

fn task_failed(id: u32, error: &tokio::task::JoinError) -> Response {
    Response::failure(
        id,
        ErrorCode::Internal,
        format!("the request task failed: {error}"),
    )
}
