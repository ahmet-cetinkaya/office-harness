// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_presentation::{BoardHandlers, REQUEST_PREFIX, refuse_unknown_fields};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::event_hub::EventHub;
use crate::bootstrap::StorageAlerts;

/// Runs the user's `board.*` requests. The use cases block, so each call runs
/// on a blocking thread. Each kept change goes to every client as one
/// `board.card_changed` event, and a disk failure goes to `storage.error`. The
/// agent connection never routes here: the agent-call gateway refuses the
/// whole prefix and records the refusal.
#[derive(Clone)]
pub struct BoardGateway {
    handlers: Arc<BoardHandlers>,
    events: EventHub,
    alerts: StorageAlerts,
}

impl BoardGateway {
    #[must_use]
    pub fn new(handlers: Arc<BoardHandlers>, events: EventHub, alerts: StorageAlerts) -> Self {
        Self {
            handlers,
            events,
            alerts,
        }
    }

    /// True for the requests that this gateway answers: the whole of
    /// `board.`.
    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind.starts_with(REQUEST_PREFIX)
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

    fn run(&self, request: &Request) -> Response {
        if let Err(message) = refuse_unknown_fields(request) {
            return Response::failure(request.id, ErrorCode::Invalid, message);
        }
        let handled = self.handlers.handle(request);
        if let Some(message) = &handled.disk_failure {
            self.alerts.report_disk_failure(message);
        }
        for event in &handled.events {
            self.events.publish(event);
        }
        handled.response
    }
}
