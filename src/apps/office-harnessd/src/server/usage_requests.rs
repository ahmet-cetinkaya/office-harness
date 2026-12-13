// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::actor_scope::ActorScope;
use agent_application::common::interfaces::Clock;
use jiff::tz::TimeZone;
use kernel::Actor;
use tokio::task::spawn_blocking;
use usage_application::common::interfaces::{AgentNames, UsageReadings, UsageStore};
use usage_application::queries::agent_usage::AgentUsageHandler;
use usage_application::queries::list_usage::ListUsageHandler;
use usage_presentation::UsageHandlers;
use wire::{ErrorCode, Request, Response};

/// Runs `usage.list` and `usage.agent` for the user's connections only: the
/// agent connection does not route them, and the agent-call gateway refuses
/// and records them, because they are not in its allowed requests (0054 D13).
/// Both only read, so they write no action record entry, no notification,
/// and no Needs you item. The use cases block, so each call runs on a
/// blocking thread.
#[derive(Clone)]
pub struct UsageGateway {
    // One pointer, so the state that every connection clones stays small.
    parts: Arc<GatewayParts>,
}

struct GatewayParts {
    handlers: UsageHandlers,
    clock: Arc<dyn Clock>,
}

impl UsageGateway {
    #[must_use]
    pub fn new(
        store: Arc<dyn UsageStore>,
        names: Arc<dyn AgentNames>,
        readings: Arc<dyn UsageReadings>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        let list = ListUsageHandler::new(Arc::clone(&store), names, Arc::clone(&readings));
        let agent = AgentUsageHandler::new(store, readings);
        Self {
            parts: Arc::new(GatewayParts {
                handlers: UsageHandlers::new(list, agent),
                clock,
            }),
        }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        UsageHandlers::accepts(kind)
    }

    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || {
            let _scope = ActorScope::enter(Actor::User);
            // The system zone as it is now, because a clock hour and a day
            // are the person's local ones (0054 D9).
            gateway
                .parts
                .handlers
                .handle(&request, gateway.parts.clock.now(), &TimeZone::system())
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
