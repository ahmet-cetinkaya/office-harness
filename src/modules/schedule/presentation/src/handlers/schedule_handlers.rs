// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::ScheduleId;
use schedule_application::common::errors::ScheduleApplicationError;
use schedule_application::common::interfaces::RunNow;
use schedule_application::common::models::Requester;
use schedule_application::services::{SaveInput, ScheduleService};
use schedule_domain::{
    DEFAULT_OWN_WORKTREE, FieldError, OffReason, PARENT_FIELD, Repeat, Rule, Schedule,
    TARGET_FIELD, Target, TempTemplate, normalize_name, validate_name_and_text,
};
use serde_json::{Value, json};
use wire::{Event, Request, Response};

use super::handler_error::HandlerError;
use crate::contracts::{
    AGENT_ID, DELETE, DeleteFields, HISTORY, LIST, RUN_NOW, ReadError, SAVE, SWITCH, SaveFields,
    ScheduleIdFields, SwitchFields, WeeklyReviewFields, read_repeat,
};
use crate::mappings::{
    TARGET_KIND_AGENT, TARGET_KIND_NEW_TEMP, change_json, run_json, schedule_changed_event,
    schedule_json, schedule_removed_event,
};

/// The request types of this module all start with this prefix.
pub const REQUEST_PREFIX: &str = "schedule.";

/// The answer to one request, the events that every client gets because of
/// it, the `fields` array of an `invalid` answer (also inside `response`), and
/// the disk failure text when the disk is at fault. `kept` is true when the
/// request kept a change, which the agent path needs to count its rate slot.
#[derive(Debug)]
pub struct Handled {
    pub response: Response,
    pub events: Vec<Event>,
    pub error_fields: Option<Value>,
    pub disk_failure: Option<String>,
    pub kept: bool,
}

struct Success {
    result: Value,
    events: Vec<Event>,
    kept: bool,
}

impl Success {
    fn read(result: Value) -> Self {
        Self {
            result,
            events: Vec::new(),
            kept: false,
        }
    }

    fn with_event(result: Value, event: Event) -> Self {
        Self {
            result,
            events: vec![event],
            kept: true,
        }
    }
}

/// The handlers of the `schedule.*` requests. They block, so the host runs
/// them on a blocking thread.
pub struct ScheduleHandlers {
    service: ScheduleService,
    run_now: Arc<dyn RunNow>,
}

impl ScheduleHandlers {
    #[must_use]
    pub fn new(service: ScheduleService, run_now: Arc<dyn RunNow>) -> Self {
        Self { service, run_now }
    }

    /// Answers a request of the person.
    #[must_use]
    pub fn handle(&self, request: &Request) -> Handled {
        self.handle_as(request, &Requester::Person)
    }

    /// Answers a request for `requester`. An agent sees only the schedules in
    /// its reach and names the version it read for each change of a schedule
    /// that exists; the person may leave the version out.
    #[must_use]
    pub fn handle_as(&self, request: &Request, requester: &Requester) -> Handled {
        handled(request.id, self.route(request, requester))
    }

    /// Answers `memory.weekly_review.set` of the person.
    #[must_use]
    pub fn handle_review(&self, request: &Request) -> Handled {
        handled(request.id, self.set_review(request))
    }

    fn route(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        match request.kind.as_str() {
            LIST => self.list(requester),
            SAVE => self.save(request, requester),
            SWITCH => self.switch(request, requester),
            RUN_NOW => self.run_now(request),
            DELETE => self.delete(request, requester),
            HISTORY => self.history(request),
            other => Err(HandlerError::not_found(format!(
                "no request of the type {other}"
            ))),
        }
    }

    fn json_of(&self, schedule: &Schedule) -> Value {
        schedule_json(schedule, self.service.reviewed_name(schedule).as_deref())
    }

    fn changed_event(&self, schedule: &Schedule) -> Event {
        schedule_changed_event(schedule, self.service.reviewed_name(schedule).as_deref())
    }

    /// Sets the weekly review of a memory for the person (0101/FR-010): an
    /// agent with a time makes or changes its schedule, and off deletes it.
    /// The caller holds the lock of the schedules and knows the scope.
    fn set_review(&self, request: &Request) -> Result<Success, HandlerError> {
        let fields = WeeklyReviewFields::read(&request.fields)?;
        let Some(setting) = fields.setting else {
            return match self.service.review_of(&fields.scope)? {
                Some(schedule) => {
                    self.service.delete(&Requester::Person, None, schedule.id)?;
                    Ok(Success::with_event(
                        json!({}),
                        schedule_removed_event(schedule.id),
                    ))
                }
                None => Ok(Success::read(json!({}))),
            };
        };
        let schedule = self
            .service
            .save_review(&fields.scope, setting.agent, setting.repeat)
            .map_err(review_failure)?;
        let event = self.changed_event(&schedule);
        Ok(Success::with_event(json!({}), event))
    }

    fn list(&self, requester: &Requester) -> Result<Success, HandlerError> {
        let schedules = self.service.list_for(requester)?;
        Ok(Success::read(json!({
            "schedules": schedules.iter().map(|schedule| self.json_of(schedule)).collect::<Vec<_>>(),
            "zone": self.service.zone_name(),
        })))
    }

    fn save(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = SaveFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let id = fields
            .schedule_id
            .as_deref()
            .map(parse_schedule_id)
            .transpose()?;
        require_version(requester, id.is_some(), fields.expected_version)?;
        let (target, repeat) = read_target_and_repeat(&fields)?;
        let schedule = self.service.save(
            requester,
            fields.expected_version,
            SaveInput {
                id,
                name: fields.name,
                text: fields.text,
                target,
                repeat,
                switched_on: fields.on,
            },
        )?;
        // A kept change raises the version; an edit that changed nothing
        // answers with the version the requester read.
        let kept = fields.expected_version != Some(schedule.version);
        Ok(Success {
            result: json!({"schedule": self.json_of(&schedule)}),
            events: if kept {
                vec![self.changed_event(&schedule)]
            } else {
                Vec::new()
            },
            kept,
        })
    }

    fn switch(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = SwitchFields::read(&request.fields).map_err(HandlerError::invalid)?;
        require_version(requester, true, fields.expected_version)?;
        let switched = self.service.switch(
            requester,
            fields.expected_version,
            parse_schedule_id(&fields.schedule_id)?,
            fields.on,
        )?;
        Ok(Success {
            result: json!({"schedule": self.json_of(&switched.schedule)}),
            events: vec![self.changed_event(&switched.schedule)],
            kept: switched.kept,
        })
    }

    /// Checks the schedule and hands the run to the host. A schedule whose
    /// target is gone makes no run.
    fn run_now(&self, request: &Request) -> Result<Success, HandlerError> {
        let fields = ScheduleIdFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let schedule = self.service.get(parse_schedule_id(&fields.schedule_id)?)?;
        match schedule.off_reason {
            Some(OffReason::TargetDeleted) => {
                return Err(HandlerError::refused(
                    "its target was deleted; edit the schedule to name another target",
                ));
            }
            Some(OffReason::ParentRemoved) => {
                return Err(HandlerError::refused(
                    "its parent was deleted; edit the schedule to name another parent",
                ));
            }
            _ => {}
        }
        self.run_now
            .run_now(&schedule)
            .map_err(HandlerError::refused)?;
        Ok(Success::read(
            json!({"schedule_id": schedule.id.to_string()}),
        ))
    }

    fn delete(&self, request: &Request, requester: &Requester) -> Result<Success, HandlerError> {
        let fields = DeleteFields::read(&request.fields).map_err(HandlerError::invalid)?;
        require_version(requester, true, fields.expected_version)?;
        let id = parse_schedule_id(&fields.schedule_id)?;
        self.service
            .delete(requester, fields.expected_version, id)?;
        Ok(Success::with_event(
            json!({"schedule_id": id.to_string()}),
            schedule_removed_event(id),
        ))
    }

    fn history(&self, request: &Request) -> Result<Success, HandlerError> {
        let fields = ScheduleIdFields::read(&request.fields).map_err(HandlerError::invalid)?;
        let id = parse_schedule_id(&fields.schedule_id)?;
        let runs = self.service.history(id)?;
        let changes = self.service.changes(id)?;
        Ok(Success::read(json!({
            "schedule_id": id.to_string(),
            "runs": runs.iter().map(run_json).collect::<Vec<_>>(),
            "changes": changes.iter().map(change_json).collect::<Vec<_>>(),
        })))
    }
}

fn handled(id: u32, answered: Result<Success, HandlerError>) -> Handled {
    match answered {
        Ok(success) => Handled {
            response: Response::success(id, success.result),
            events: success.events,
            error_fields: None,
            disk_failure: None,
            kept: success.kept,
        },
        Err(error) => Handled {
            response: Response::failure_with_fields(
                id,
                error.code,
                error.message,
                error.fields.clone(),
            ),
            events: Vec::new(),
            error_fields: error.fields,
            disk_failure: error.disk_failure,
            kept: false,
        },
    }
}

/// The names that the setting of a weekly review gives the fields.
fn review_failure(error: ScheduleApplicationError) -> HandlerError {
    let mut failure = HandlerError::from(error);
    if let Some(fields) = failure.fields.as_mut().and_then(Value::as_array_mut) {
        for field in fields {
            if field["field"] == TARGET_FIELD {
                field["field"] = json!(AGENT_ID);
            }
        }
    }
    failure
}

/// An agent changes a schedule that exists only against the version it read,
/// so a change from an old view never overwrites a newer one.
fn require_version(
    requester: &Requester,
    names_existing_schedule: bool,
    expected_version: Option<u32>,
) -> Result<(), HandlerError> {
    let missing =
        requester.agent_id().is_some() && names_existing_schedule && expected_version.is_none();
    if missing {
        return Err(ScheduleApplicationError::VersionRequired.into());
    }
    Ok(())
}

fn parse_schedule_id(text: &str) -> Result<ScheduleId, HandlerError> {
    text.parse().map_err(|_| {
        HandlerError::invalid(format!("schedule_id is not a valid identifier: {text}"))
    })
}

/// Why a target could not be read: the request is malformed, or one field
/// fails a rule and is reported with the repeat's failures.
enum TargetError {
    Request(HandlerError),
    Field(FieldError),
}

/// Reads the target and the repeat of a save together, so that one answer
/// names every field that is wrong: a failing target or repeat also names
/// the failures of the name and the text, which the service would check
/// only later (0025/FR-001).
fn read_target_and_repeat(fields: &SaveFields) -> Result<(Target, Repeat), HandlerError> {
    let target = read_target(fields);
    let repeat = read_repeat(&fields.repeat);
    match (target, repeat) {
        (Err(TargetError::Request(error)), _) => Err(error),
        (_, Err(ReadError::Request(message))) => Err(HandlerError::invalid(message)),
        (Ok(target), Ok(repeat)) => Ok((target, repeat)),
        (target, repeat) => {
            let mut errors = validate_name_and_text(&normalize_name(&fields.name), &fields.text);
            if let Err(TargetError::Field(error)) = target {
                errors.push(error);
            }
            if let Err(ReadError::Rule(error)) = repeat {
                errors.push(error);
            }
            Err(HandlerError::invalid_fields(&errors))
        }
    }
}

fn read_target(fields: &SaveFields) -> Result<Target, TargetError> {
    match fields.target_kind.as_deref().unwrap_or(TARGET_KIND_AGENT) {
        TARGET_KIND_AGENT => read_agent_target(fields),
        TARGET_KIND_NEW_TEMP => read_new_temp_target(fields),
        _ => Err(TargetError::Request(HandlerError::invalid_field(
            "target_kind",
            "unknown_kind",
            format!("must be {TARGET_KIND_AGENT} or {TARGET_KIND_NEW_TEMP}"),
        ))),
    }
}

fn read_agent_target(fields: &SaveFields) -> Result<Target, TargetError> {
    let template_fields = [
        ("parent_agent_id", fields.parent_agent_id.is_some()),
        ("cli_command", fields.cli_command.is_some()),
        ("working_folder", fields.working_folder.is_some()),
        ("own_worktree", fields.own_worktree.is_some()),
    ];
    if let Some((name, _)) = template_fields.iter().find(|(_, given)| *given) {
        return Err(not_for_kind(name, TARGET_KIND_AGENT));
    }
    let text = fields.target_agent_id.as_deref().ok_or_else(|| {
        TargetError::Request(HandlerError::invalid("target_agent_id is required"))
    })?;
    text.parse().map(Target::Agent).map_err(|_| {
        TargetError::Field(FieldError {
            field: TARGET_FIELD,
            rule: Rule::TargetMissing,
        })
    })
}

fn read_new_temp_target(fields: &SaveFields) -> Result<Target, TargetError> {
    if fields.target_agent_id.is_some() {
        return Err(not_for_kind("target_agent_id", TARGET_KIND_NEW_TEMP));
    }
    let parent_text = required(fields.parent_agent_id.as_deref(), "parent_agent_id")?;
    let cli_command = required(fields.cli_command.as_deref(), "cli_command")?;
    let working_folder = required(fields.working_folder.as_deref(), "working_folder")?;
    let parent = parent_text.parse().map_err(|_| {
        TargetError::Field(FieldError {
            field: PARENT_FIELD,
            rule: Rule::ParentMissing,
        })
    })?;
    Ok(Target::NewTemp(TempTemplate {
        parent,
        cli_command: cli_command.to_owned(),
        working_folder: working_folder.to_owned(),
        own_worktree: fields.own_worktree.unwrap_or(DEFAULT_OWN_WORKTREE),
    }))
}

fn required<'a>(value: Option<&'a str>, field: &str) -> Result<&'a str, TargetError> {
    value.ok_or_else(|| TargetError::Request(HandlerError::invalid(format!("{field} is required"))))
}

fn not_for_kind(field: &str, kind: &str) -> TargetError {
    TargetError::Request(HandlerError::invalid_field(
        field,
        "not_for_kind",
        format!("is not a field of a {kind} target"),
    ))
}

#[cfg(test)]
#[path = "schedule_handlers.tests.rs"]
mod tests;
