// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::interfaces::AgentStore;
use agent_application::common::models::AgentAction;
use kernel::{Actor, AgentId, ScheduleId};
use schedule_application::common::interfaces::ScheduleStore;
use schedule_application::common::models::Requester;
use schedule_domain::{ReviewedScope, Schedule};
use schedule_presentation::{
    REQUEST_PREFIX, ScheduleHandlers, refuse_unknown_fields, weekly_review_json,
};
use serde_json::Value;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::event_hub::EventHub;
use crate::bootstrap::StorageAlerts;
use crate::bridges::{
    AgentChange, DELETED, ScheduleBridge, kind_words, lasting_agent, take_recorded_events,
};

const SAVE: &str = "schedule.save";
const SWITCH: &str = "schedule.switch";
const RUN_NOW: &str = "schedule.run_now";
const DELETE: &str = "schedule.delete";

/// Runs the user's `schedule.*` requests. The use cases block, so each call
/// runs on a blocking thread, under the schedule lock so no round or settled
/// run overwrites it. Each save, edit, switch, Run now, and delete of the
/// person goes into the action record of the target while it exists
/// (0025/FR-012). An agent's request reaches `handle_as` only through the
/// agent schedule path, after its role, switch, hold, and limit checks (0035).
#[derive(Clone)]
pub struct ScheduleGateway {
    handlers: Arc<ScheduleHandlers>,
    bridge: ScheduleBridge,
    store: Arc<dyn ScheduleStore>,
    agents: Arc<dyn AgentStore>,
    journal: ActionJournal,
    events: EventHub,
    alerts: StorageAlerts,
}

/// A check that runs inside the schedule lock and answers the reason to
/// refuse the request, or `None` to let it run.
pub type Admission = Box<dyn FnOnce() -> Option<String> + Send>;

/// The answer to a request and whether it kept a change.
pub struct Answered {
    pub response: Response,
    pub kept: bool,
}

/// What the person did to which schedule, for the action record.
struct PersonAction {
    schedule: Schedule,
    detail: String,
}

impl ScheduleGateway {
    #[must_use]
    pub fn new(
        handlers: Arc<ScheduleHandlers>,
        bridge: ScheduleBridge,
        store: Arc<dyn ScheduleStore>,
        agents: Arc<dyn AgentStore>,
        journal: ActionJournal,
        events: EventHub,
        alerts: StorageAlerts,
    ) -> Self {
        Self {
            handlers,
            bridge,
            store,
            agents,
            journal,
            events,
            alerts,
        }
    }

    /// True for the requests that this gateway answers: the whole of
    /// `schedule.`.
    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind.starts_with(REQUEST_PREFIX)
    }

    pub async fn handle(&self, request: Request) -> Response {
        self.handle_as(request, Requester::Person, None)
            .await
            .response
    }

    /// Runs the request for `requester` under the same lock and the same
    /// event path, whoever asks, and says whether it kept a change. The
    /// action record of a change by an agent is written elsewhere; this
    /// gateway records only the person's. `admit` is the check that an agent
    /// request passes inside the lock, so a sweep that takes the same lock
    /// cannot run between the check and the change; a refusal answers the
    /// request and runs nothing.
    pub async fn handle_as(
        &self,
        request: Request,
        requester: Requester,
        admit: Option<Admission>,
    ) -> Answered {
        let id = request.id;
        let gateway = self.clone();
        spawn_blocking(move || gateway.run(&request, &requester, admit))
            .await
            .unwrap_or_else(|error| Answered {
                response: Response::failure(
                    id,
                    ErrorCode::Internal,
                    format!("the request task failed: {error}"),
                ),
                kept: false,
            })
    }

    /// Sets the weekly review of a memory for the person (0101/FR-010), under
    /// the same lock and with the same record as the requests of the schedules.
    #[must_use]
    pub fn set_weekly_review(&self, request: &Request, scope: &ReviewedScope) -> Response {
        let _locked = self.bridge.lock_schedules();
        let before = self.weekly_review(scope);
        let handled = self.handlers.handle_review(request);
        if let Some(message) = &handled.disk_failure {
            self.alerts.report_disk_failure(message);
        }
        let after = self.weekly_review(scope);
        if before != after
            && let Some(schedule) = after.as_ref().or(before.as_ref())
        {
            drop(take_recorded_events());
            let verb = match (&before, &after) {
                (None, _) => "created",
                (_, None) => "deleted",
                _ => "edited",
            };
            self.record_by_person(&person_action_on(schedule, verb));
            for event in handled.events.iter().chain(&take_recorded_events()) {
                self.events.publish(event);
            }
            self.bridge.tell_reviewed_memory(schedule);
        }
        handled.response
    }

    /// The schedule of the weekly review of the scope.
    #[must_use]
    pub fn weekly_review(&self, scope: &ReviewedScope) -> Option<Schedule> {
        let schedules = self.store.list().unwrap_or_else(|error| {
            self.bridge.report_storage(&error);
            Vec::new()
        });
        schedules
            .into_iter()
            .find(|schedule| schedule.reviewed_scope.as_ref() == Some(scope))
    }

    /// The setting of the weekly review as the Memory tab shows it, or null.
    #[must_use]
    pub fn weekly_review_json(&self, scope: &ReviewedScope) -> Value {
        let Some(schedule) = self.weekly_review(scope) else {
            return Value::Null;
        };
        let agent = self.agents.find(lasting_agent(&schedule)).ok().flatten();
        let name = agent.map_or_default(|agent| agent.name.to_string());
        weekly_review_json(&schedule, &name)
    }

    fn run(&self, request: &Request, requester: &Requester, admit: Option<Admission>) -> Answered {
        if let Err(message) = refuse_unknown_fields(request) {
            return Answered {
                response: Response::failure(request.id, ErrorCode::Invalid, message),
                kept: false,
            };
        }
        let _locked = self.bridge.lock_schedules();
        if let Some(reason) = admit.and_then(|admit| admit()) {
            return Answered {
                response: Response::failure(request.id, ErrorCode::Refused, reason),
                kept: false,
            };
        }
        // Drop what an earlier request on this thread left behind.
        drop(take_recorded_events());
        let before = self.read_before(request);
        let handled = self.handlers.handle_as(request, requester);
        if let Some(message) = &handled.disk_failure {
            self.alerts.report_disk_failure(message);
        }
        let is_unchanged = is_unchanged_save(request, &handled.response, before.as_ref());
        let deleted_review = before
            .clone()
            .filter(|_| handled.kept && request.kind == DELETE);
        if let Response::Success { result, .. } = &handled.response {
            match requester {
                Requester::Person if is_unchanged => {}
                Requester::Person => self.record_person_action(request, result, before),
                Requester::Agent { id, name } if handled.kept => {
                    self.record_agent_change(*id, name, request, result, before);
                }
                Requester::Agent { .. } => {}
            }
        }
        // A save that changed nothing makes no record and no notice.
        let notices = if is_unchanged {
            &[][..]
        } else {
            &handled.events[..]
        };
        for event in notices.iter().chain(&take_recorded_events()) {
            self.events.publish(event);
        }
        if let Some(schedule) = deleted_review.or_else(|| self.saved_in(&handled.response)) {
            self.bridge.tell_reviewed_memory(&schedule);
        }
        Answered {
            response: handled.response,
            kept: handled.kept,
        }
    }

    /// Records a change of an agent that the office kept and tells the
    /// person, once for this change (0035 D7). The kind and the fields of a
    /// save or a switch are the newest entry of the schedule's list of
    /// changes, which the same lock wrote.
    fn record_agent_change(
        &self,
        agent: AgentId,
        agent_name: &str,
        request: &Request,
        result: &Value,
        before: Option<Schedule>,
    ) {
        let Some((schedule, kind, fields)) = self.change_of(request, result, before) else {
            return;
        };
        self.bridge.record_agent_change(&AgentChange {
            agent,
            agent_name,
            schedule_id: schedule.id,
            schedule_name: &schedule.name,
            kind: &kind,
            fields: &fields,
        });
    }

    /// The changed schedule, the kind of the change in words, and the names
    /// of the fields it changed.
    fn change_of(
        &self,
        request: &Request,
        result: &Value,
        before: Option<Schedule>,
    ) -> Option<(Schedule, String, Vec<String>)> {
        if request.kind == DELETE {
            return Some((before?, DELETED.to_owned(), Vec::new()));
        }
        let schedule = self.schedule_of(result.get("schedule")?)?;
        let changes = match self.store.changes(schedule.id) {
            Ok(changes) => changes,
            Err(error) => {
                // The change is kept: the record and the notice still go out,
                // with the request's own kind and no field list.
                self.bridge.report_storage(&error);
                return Some((schedule, request.kind.clone(), Vec::new()));
            }
        };
        let latest = changes.into_iter().next()?;
        Some((schedule, kind_words(latest.kind), latest.fields))
    }

    /// The schedule that a delete or a Run now names, read before the use
    /// case runs, because a delete takes it away.
    fn read_before(&self, request: &Request) -> Option<Schedule> {
        let is_edit = request.kind == SAVE && request.fields.contains_key("schedule_id");
        if request.kind != DELETE && request.kind != RUN_NOW && !is_edit {
            return None;
        }
        let id = schedule_id_of(request.fields.get("schedule_id")?)?;
        self.stored(id)
    }

    /// The schedule that a save or a switch answered with.
    fn saved_in(&self, response: &Response) -> Option<Schedule> {
        match response {
            Response::Success { result, .. } => self.schedule_of(result.get("schedule")?),
            Response::Failure { .. } => None,
        }
    }

    fn record_person_action(&self, request: &Request, result: &Value, before: Option<Schedule>) {
        if let Some(action) = self.person_action(request, result, before) {
            self.record_by_person(&action);
        }
    }

    fn record_by_person(&self, action: &PersonAction) {
        // Only while the target, or the parent of a new-temp schedule, exists
        // (FR-012).
        let agent = lasting_agent(&action.schedule);
        if !matches!(self.agents.find(agent), Ok(Some(_))) {
            return;
        }
        let _actor = ActorScope::enter(Actor::User);
        let recorded =
            self.journal
                .record_detailed(agent, AgentAction::Directive, None, Some(&action.detail));
        if let Err(error) = recorded {
            self.alerts
                .report_disk_failure(&format!("the action record failed: {error}"));
        }
    }

    fn person_action(
        &self,
        request: &Request,
        result: &Value,
        before: Option<Schedule>,
    ) -> Option<PersonAction> {
        let (schedule, verb) = match request.kind.as_str() {
            SAVE => {
                let schedule = self.schedule_of(result.get("schedule")?)?;
                let verb = if request.fields.contains_key("schedule_id") {
                    "edited"
                } else {
                    "created"
                };
                (schedule, verb.to_owned())
            }
            SWITCH => {
                let schedule = self.schedule_of(result.get("schedule")?)?;
                let verb = if schedule.switched_on {
                    "switched on"
                } else {
                    "switched off"
                };
                (schedule, verb.to_owned())
            }
            RUN_NOW => (before?, "run now".to_owned()),
            DELETE => (before?, "deleted".to_owned()),
            _ => return None,
        };
        Some(person_action_on(&schedule, &verb))
    }

    fn schedule_of(&self, json: &Value) -> Option<Schedule> {
        let id = schedule_id_of(json.get("id")?)?;
        self.stored(id)
    }

    /// The stored schedule; a failed read is reported, not taken for a
    /// missing schedule.
    fn stored(&self, id: ScheduleId) -> Option<Schedule> {
        match self.store.get(id) {
            Ok(schedule) => schedule,
            Err(error) => {
                self.bridge.report_storage(&error);
                None
            }
        }
    }
}

fn person_action_on(schedule: &Schedule, verb: &str) -> PersonAction {
    PersonAction {
        schedule: schedule.clone(),
        detail: format!(
            "schedule {:?} ({}) {verb} by the person",
            schedule.name, schedule.id
        ),
    }
}

/// True for an edit that kept the version it found: nothing changed, so the
/// person's record and the notice are left out.
/// `before` and the answer are read under one `lock_schedules` guard in `run`,
/// which every schedule writer takes, so no other edit can move the version
/// between the two reads.
fn is_unchanged_save(request: &Request, response: &Response, before: Option<&Schedule>) -> bool {
    let (Response::Success { result, .. }, Some(before)) = (response, before) else {
        return false;
    };
    request.kind == SAVE
        && result["schedule"]["version"].as_u64() == Some(u64::from(before.version))
}

fn schedule_id_of(value: &Value) -> Option<ScheduleId> {
    value.as_str()?.parse().ok()
}
