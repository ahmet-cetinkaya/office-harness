// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock};

use audit_presentation::action_recorded_event;
use backup_presentation::{OfficeBackupHandlers, handles};
use hierarchy_application::HoldService;
use hierarchy_presentation::tree_event;
use serde_json::Map;
use template_application::common::interfaces::TemplateStore;
use template_presentation::template_changed_event;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Event, Request, Response};

use super::event_hub::EventHub;
use super::hold_requests::hold_changed_event;
use super::idle_sleep_run::IdleSetting;
use crate::bootstrap::StorageAlerts;
use crate::bridges::{IdleTimeSink, OfficeChange, OfficeChangePublisher};

const OFFICE_REPLACED_EVENT: &str = "office.replaced";
const CAUSE_OFFICE_IMPORTED: &str = "office.imported";

/// Runs the `office.export.*` and `office.import.*` requests, for the user's
/// connections only: the agent connection answers none of them. It accepts
/// those two prefixes and no other `office.` type, so `office.actions` keeps
/// its route to the hold gateway. The use cases block, so each call runs on
/// a blocking thread.
#[derive(Clone)]
pub struct OfficeBackupGateway {
    handlers: Arc<OfficeBackupHandlers>,
    alerts: StorageAlerts,
}

impl OfficeBackupGateway {
    #[must_use]
    pub fn new(handlers: Arc<OfficeBackupHandlers>, alerts: StorageAlerts) -> Self {
        Self { handlers, alerts }
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        handles(kind)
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
        let handled = self.handlers.handle(request);
        if let Some(message) = &handled.disk_failure {
            self.alerts.report_disk_failure(message);
        }
        handled.response
    }
}

/// Tells every client what an import changed, once it is committed. Each
/// client reloads its views on `office.replaced`; the schedule and board
/// events carry one record each, so an import that makes many of them sends
/// that one instead.
pub struct OfficeEventPublisher {
    events: EventHub,
    holds: Arc<HoldService>,
    templates: Arc<dyn TemplateStore>,
    alerts: StorageAlerts,
}

impl OfficeEventPublisher {
    #[must_use]
    pub fn new(
        events: EventHub,
        holds: Arc<HoldService>,
        templates: Arc<dyn TemplateStore>,
        alerts: StorageAlerts,
    ) -> Self {
        Self {
            events,
            holds,
            templates,
            alerts,
        }
    }

    fn template_event(&self) -> Option<Event> {
        match self.templates.list() {
            Ok(templates) => Some(template_changed_event(&templates)),
            Err(error) => {
                self.alerts.report_disk_failure(&error.to_string());
                None
            }
        }
    }
}

impl OfficeChangePublisher for OfficeEventPublisher {
    fn publish(&self, change: &OfficeChange) {
        let event = match change {
            OfficeChange::Hierarchy => Some(tree_event(CAUSE_OFFICE_IMPORTED)),
            OfficeChange::Holds => Some(hold_changed_event(&self.holds.list())),
            OfficeChange::Templates => self.template_event(),
            OfficeChange::ActionRecorded(entry) => Some(action_recorded_event(entry)),
            OfficeChange::OfficeReplaced => Some(Event::new(OFFICE_REPLACED_EVENT, Map::new())),
            OfficeChange::Schedules | OfficeChange::Cards => None,
        };
        if let Some(event) = event {
            self.events.publish(&event);
        }
    }
}

/// The idle setting joins after the bridge is built, because the idle sleep
/// task that owns it starts with the server. Clones share one link.
#[derive(Clone, Default)]
pub struct IdleTimeLink(Arc<OnceLock<IdleSetting>>);

impl IdleTimeLink {
    pub fn connect(&self, setting: IdleSetting) {
        // The server connects once; a second call has nothing to change.
        let _ = self.0.set(setting);
    }
}

impl IdleTimeSink for IdleTimeLink {
    fn apply(&self, minutes: u32) {
        if let Some(setting) = self.0.get() {
            setting.apply(minutes);
        }
    }
}
