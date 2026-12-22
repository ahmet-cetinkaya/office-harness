// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one start without the option that `codex` ended a run for, the status
//! options (0057 D11) or the briefing (0068, Deviation 6): the office's own `agent.retry_start`,
//! the owners of a pending retry in the agent gateway, and the task that
//! runs each retry after the sweep of 0017.

use std::str::FromStr;
use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};

use agent_application::commands::change_agent_status::ChangeAgentStatusHandler;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::briefing_option::BriefingOption;
use agent_application::common::hook_options_gate::{HookOptionsGate, HookOptionsSkip};
use agent_application::common::interfaces::{AgentStore, SessionStore};
use agent_domain::enums::{AgentStatus, StatusEvent};
use agent_presentation::Handled;
use kernel::{Actor, AgentId};
use serde_json::{Map, Value, json};
use terminal_application::common::interfaces::TerminalRuntime;
use tokio::sync::mpsc;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_requests::AgentGateway;
use crate::bridges::{
    PendingRetries, PendingRetry, RETRY_START_REQUEST, RETRY_WINDOW, RefusedOption,
    take_recorded_events,
};

/// Requests the server sends itself never reach a client.
const OWN_REQUEST_ID: u32 = 0;
const START_REQUEST: &str = "agent.start";
const CONTINUE_REQUEST: &str = "session.continue";
const AGENT_FIELD: &str = "agent_id";
const SESSION_FIELD: &str = "session_id";
/// Set in the answer of a retry that took its entry and started.
const RETRIED_FIELD: &str = "retried";

/// What the agent gateway needs to own a pending retry.
#[derive(Clone)]
pub struct GatewayRetries {
    pub pending: PendingRetries,
    pub change_status: ChangeAgentStatusHandler,
    pub gate: HookOptionsGate,
    pub briefing_option: BriefingOption,
    pub agents: Arc<dyn AgentStore>,
    pub sessions: Arc<dyn SessionStore>,
}

impl GatewayRetries {
    /// Drops what the deleted agents left: their entries, marks, the
    /// one-time skip of the options, and the records of the briefing option.
    pub(super) fn forget_deleted_agents(&self, exists: impl Fn(AgentId) -> bool) {
        self.briefing_option.forget_deleted_agents(&exists);
        for agent_id in self.pending.forget_deleted_agents(exists) {
            self.gate.clear_skip(agent_id);
        }
    }
}

impl GatewayRetries {
    /// True when the agent's pending retry belongs to its latest run, which
    /// still runs by its stored status. Any other entry is dropped. A store
    /// that cannot be read counts as a run that is not current.
    fn owns_current_run(&self, agent_id: AgentId) -> bool {
        let latest_run = self
            .sessions
            .latest_for_agent(agent_id)
            .ok()
            .flatten()
            .map(|session| session.id);
        let is_running = self
            .agents
            .find(agent_id)
            .ok()
            .flatten()
            .is_some_and(|agent| agent.status.is_running());
        self.pending
            .keep_if_current(agent_id, latest_run, is_running)
    }
}

impl AgentGateway {
    /// The answer of the office's `agent.retry_start`, or `None` for any
    /// other request; the caller holds the status order.
    pub(super) fn run_office_retry(&self, request: &Request) -> Option<Response> {
        if request.kind != RETRY_START_REQUEST {
            return None;
        }
        Some(match self.retries() {
            Some(retries) => self.retry_start(request, retries),
            None => Response::success(request.id, json!({})),
        })
    }

    pub(super) fn retries_without_status_options(&self, agent_id: AgentId) -> bool {
        self.retries()
            .is_some_and(|retries| retries.pending.check_key_of(agent_id).is_some())
    }

    /// Drops the pending retries and marks of the agents a delete removed.
    /// An agent list that cannot be read prunes nothing.
    pub(super) fn forget_deleted_retries(&self) {
        let Some(retries) = self.retries() else {
            return;
        };
        if let Some(agent_ids) = self.agent_ids() {
            retries.forget_deleted_agents(|agent_id| agent_ids.contains(&agent_id));
        }
    }

    /// Takes the agent's pending retry and ends its first run, with no frame:
    /// the status machine starts an agent only after an end. A failed write
    /// leaves the agent running, so the start refuses it.
    fn take_retry_and_end(
        &self,
        retries: &GatewayRetries,
        agent_id: AgentId,
    ) -> Option<PendingRetry> {
        let pending = retries.pending.take(agent_id)?;
        if let Err(error) = retries
            .change_status
            .handle(agent_id, StatusEvent::ExitedWithFailure)
        {
            self.raise_disk_failure(Some(&error.to_string()));
        }
        Some(pending)
    }

    /// With no pending retry it does nothing and publishes nothing, so a
    /// stale request has no effect.
    fn retry_start(&self, request: &Request, retries: &GatewayRetries) -> Response {
        let done = Response::success(request.id, json!({}));
        let Some(agent_id) = agent_id_of(request) else {
            return Response::failure(request.id, ErrorCode::Invalid, "agent_id is required");
        };
        if !retries.owns_current_run(agent_id) {
            return done;
        }
        let Some(pending) = self.take_retry_and_end(retries, agent_id) else {
            return done;
        };
        if let RefusedOption::Status(check_key) = &pending.refused {
            // The start, and a second prepare of its claim, run without the
            // options and with no check; the claim spends the mark.
            retries.gate.mark_skip(
                agent_id,
                HookOptionsSkip {
                    check_key: check_key.clone(),
                    run: pending.expected_run,
                },
            );
        }
        let start = start_request_of(agent_id, &pending);
        drop(take_recorded_events());
        let Handled {
            response,
            events,
            disk_failure,
            ..
        } = self.agents_handle(&start);
        self.raise_disk_failure(disk_failure.as_deref());
        if let Response::Failure { message, .. } = &response {
            let detail = format!(
                "{}; the start without the {} failed: {message}",
                pending.exit_detail, pending.refused
            );
            retries.gate.clear_skip(agent_id);
            self.publish_status(agent_id, AgentStatus::Failed, Some(&detail));
            return response;
        }
        for event in events.iter().chain(&take_recorded_events()) {
            self.publish_event(event);
        }
        Response::success(request.id, json!({ RETRIED_FIELD: true }))
    }

    /// A person's start of an agent whose run waits for its retry takes
    /// the retry over; the caller holds the status order.
    pub(super) fn take_retry_for_start(&self, request: &Request) -> Option<PendingRetry> {
        if request.kind != START_REQUEST {
            return None;
        }
        self.take_retry_and_end(self.retries()?, agent_id_of(request)?)
    }

    /// The first run's end, when a start that took its retry failed: the
    /// detail of its exit, once.
    pub(super) fn publish_taken_retry_failure(
        &self,
        request: &Request,
        pending: Option<&PendingRetry>,
    ) {
        if let (Some(agent_id), Some(pending)) = (agent_id_of(request), pending) {
            self.publish_status(agent_id, AgentStatus::Failed, Some(&pending.exit_detail));
        }
    }

    /// Ends a retry whose task stopped without running it, as the exit
    /// would have ended it, unless the server stops: it owns the entry then.
    fn drop_retry(&self, agent_id: AgentId, retries: &GatewayRetries) {
        let _turn = self
            .status_order()
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.stopping_flag().load(Ordering::SeqCst) {
            return;
        }
        if let Some(pending) = self.take_retry_and_end(retries, agent_id) {
            self.publish_status(agent_id, AgentStatus::Failed, Some(&pending.exit_detail));
        }
    }
}

/// Connects the retry task: each early exit that the status bridge holds is
/// started once more without the refused option.
pub fn spawn_options_retries(
    gateway: AgentGateway,
    retries: GatewayRetries,
    runtime: Arc<dyn TerminalRuntime>,
) {
    let (sender, mut receiver) = mpsc::unbounded_channel();
    retries.pending.connect(sender);
    tokio::spawn(async move {
        while let Some(agent_id) = receiver.recv().await {
            tokio::spawn(retry_one(
                gateway.clone(),
                retries.clone(),
                Arc::clone(&runtime),
                agent_id,
            ));
        }
    });
}

async fn retry_one(
    gateway: AgentGateway,
    retries: GatewayRetries,
    runtime: Arc<dyn TerminalRuntime>,
    agent_id: AgentId,
) {
    // The server stop owns the entry when it comes first.
    if gateway.wait_for_sweep().await.is_err() {
        return;
    }
    let check_key = retries.pending.check_key_of(agent_id);
    let request = retry_request(agent_id);
    let runner = gateway.clone();
    let ran = spawn_blocking(move || {
        let _office = ActorScope::enter(Actor::Office);
        runner.run(&request)
    })
    .await;
    let Ok(response) = ran else {
        let dropper = gateway.clone();
        let _ = spawn_blocking(move || dropper.drop_retry(agent_id, &retries)).await;
        return;
    };
    let took_entry =
        matches!(&response, Response::Success { result, .. } if result[RETRIED_FIELD] == true);
    let (true, Some(check_key)) = (took_entry, check_key) else {
        return;
    };
    // The verdict is kept only for a run without the options that lives on,
    // so a run that fails for another reason teaches the office nothing.
    let Some(run) = runtime.current_run(agent_id) else {
        return;
    };
    tokio::time::sleep(RETRY_WINDOW).await;
    if runtime.current_run(agent_id) == Some(run) && runtime.is_running(agent_id) {
        retries.gate.keep_rejection(&check_key);
    }
}

fn retry_request(agent_id: AgentId) -> Request {
    let mut fields = Map::new();
    fields.insert(AGENT_FIELD.to_owned(), json!(agent_id.to_string()));
    Request {
        id: OWN_REQUEST_ID,
        kind: RETRY_START_REQUEST.to_owned(),
        fields,
    }
}

/// The start that the retry runs: the same kind as the run that ended, a
/// new task or a continue of the same session.
fn start_request_of(agent_id: AgentId, pending: &PendingRetry) -> Request {
    let mut fields = Map::new();
    let kind = if let Some(session_id) = pending.continued_from {
        fields.insert(SESSION_FIELD.to_owned(), json!(session_id.to_string()));
        CONTINUE_REQUEST
    } else {
        fields.insert(AGENT_FIELD.to_owned(), json!(agent_id.to_string()));
        START_REQUEST
    };
    Request {
        id: OWN_REQUEST_ID,
        kind: kind.to_owned(),
        fields,
    }
}

fn agent_id_of(request: &Request) -> Option<AgentId> {
    request
        .fields
        .get(AGENT_FIELD)
        .and_then(Value::as_str)
        .and_then(|text| AgentId::from_str(text).ok())
}
