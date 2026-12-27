// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::ScheduleId;
use schedule_application::common::models::ScheduleRun;
use schedule_domain::{
    Actor, Changer, FieldError, LastTemp, PARENT_FIELD, Rule, Schedule, ScheduleChange,
    TEMP_COMMAND_FIELD, TEMP_FOLDER_FIELD, Target,
};
use serde_json::{Map, Value, json};
use wire::Event;

use crate::contracts::repeat_json;

pub const TARGET_KIND_AGENT: &str = "agent";
pub const TARGET_KIND_NEW_TEMP: &str = "new_temp";

const SCHEDULE_CHANGED_EVENT: &str = "schedule.changed";
const SCHEDULE_REMOVED_EVENT: &str = "schedule.removed";

/// The wire form of one schedule. Times are unix milliseconds; the view
/// formats them in the zone that the list answer names. `reviewed_name` is the
/// name of the memory that a weekly review looks through.
#[must_use]
pub fn schedule_json(schedule: &Schedule, reviewed_name: Option<&str>) -> Value {
    let millis = |value: Option<kernel::Timestamp>| value.map(kernel::Timestamp::as_unix_millis);
    let (target_kind, target_agent_id, template) = match &schedule.target {
        Target::Agent(agent_id) => (TARGET_KIND_AGENT, Some(agent_id.to_string()), None),
        Target::NewTemp(template) => (TARGET_KIND_NEW_TEMP, None, Some(template)),
    };
    json!({
        "id": schedule.id.to_string(),
        "name": schedule.name,
        "text": schedule.text,
        "target_kind": target_kind,
        "target_agent_id": target_agent_id,
        "parent_agent_id": template.map(|template| template.parent.to_string()),
        "cli_command": template.map(|template| template.cli_command.as_str()),
        "working_folder": template.map(|template| template.working_folder.as_str()),
        "own_worktree": template.map(|template| template.own_worktree),
        "last_temp": schedule.last_temp.as_ref().map(temp_json),
        "repeat": repeat_json(&schedule.repeat),
        "on": schedule.switched_on,
        "next_due": millis(schedule.next_due),
        "last_handled_due": millis(schedule.last_handled_due),
        "last_missed": millis(schedule.last_missed),
        "off_reason": schedule.off_reason.map(schedule_domain::OffReason::as_str),
        "maker": maker_json(&schedule.maker),
        "last_changer": changer_json(&schedule.last_changer),
        "version": schedule.version,
        "memory_scope": schedule.reviewed_scope.as_ref().map(|scope| json!({
            "kind": scope.kind.as_str(),
            "id": scope.id,
            "name": reviewed_name.unwrap_or_default(),
        })),
    })
}

/// The weekly review as the Memory tab shows it (0101 contract).
#[must_use]
pub fn weekly_review_json(schedule: &Schedule, agent_name: &str) -> Value {
    let agent_id = match &schedule.target {
        Target::Agent(agent_id) => Some(agent_id.to_string()),
        Target::NewTemp(_) => None,
    };
    json!({
        "schedule_id": schedule.id.to_string(),
        "agent_id": agent_id,
        "agent_name": agent_name,
        "repeat": repeat_json(&schedule.repeat),
        "is_on": schedule.switched_on,
        "off_reason": schedule.off_reason.map(schedule_domain::OffReason::as_str),
    })
}

fn maker_json(maker: &Actor) -> Value {
    match maker {
        Actor::Person => json!({"kind": "person"}),
        Actor::Agent { id, name } => {
            json!({"kind": "agent", "agent_id": id.to_string(), "name": name})
        }
    }
}

fn changer_json(changer: &Changer) -> Value {
    match changer {
        Changer::Person => json!({"kind": "person"}),
        Changer::Office => json!({"kind": "office"}),
        Changer::Agent { id, name } => {
            json!({"kind": "agent", "agent_id": id.to_string(), "name": name})
        }
    }
}

/// The wire form of one kept change in the schedule's list of changes.
#[must_use]
pub fn change_json(change: &ScheduleChange) -> Value {
    json!({
        "at": change.at.as_unix_millis(),
        "changer": changer_json(&change.changer),
        "kind": change.kind.as_str(),
        "fields": change.fields,
    })
}

/// The wire form of one history row.
#[must_use]
pub fn run_json(run: &ScheduleRun) -> Value {
    let outcome = run.outcome.as_ref();
    json!({
        "id": run.id.0,
        "schedule_id": run.schedule_id.to_string(),
        "due": run.due.as_unix_millis(),
        "started": run.started.as_unix_millis(),
        "via": run.via.as_str(),
        "result": outcome.map(|outcome| outcome.result.as_str()),
        "reason": outcome.and_then(|outcome| outcome.reason.as_deref()),
        "temp": run.temp.as_ref().map(temp_json),
    })
}

fn temp_json(temp: &LastTemp) -> Value {
    json!({"id": temp.id.to_string(), "name": temp.name})
}

fn rule_code(rule: Rule) -> &'static str {
    match rule {
        Rule::Blank => "blank",
        Rule::TooLong { .. } => "too_long",
        Rule::ControlCharacter => "control_character",
        Rule::FormatCharacter => "format_character",
        Rule::NoDay => "no_day",
        Rule::HoursOutOfRange => "hours_out_of_range",
        Rule::NotInFuture => "not_in_future",
        Rule::BadTime => "bad_time",
        Rule::BadDate => "bad_date",
        Rule::NameTaken => "name_taken",
        Rule::TargetMissing => "target_missing",
        Rule::ParentMissing => "parent_missing",
        Rule::TargetArchived => "target_archived",
        Rule::ParentArchived => "parent_archived",
        Rule::ParentNotTeamLead => "parent_not_team_lead",
        Rule::CommandRefused { .. } => "command_refused",
        Rule::FolderMissing => "folder_missing",
        Rule::FixedText => "fixed_text",
        Rule::ReviewNeedsAgent => "review_needs_agent",
        Rule::ReviewIsWeekly => "review_is_weekly",
        Rule::CannotReview => "cannot_review",
    }
}

/// The wire name of a failing field: the template fields are named as the
/// request names them.
fn wire_field(field: &'static str) -> &'static str {
    match field {
        PARENT_FIELD => "parent_agent_id",
        TEMP_COMMAND_FIELD => "cli_command",
        TEMP_FOLDER_FIELD => "working_folder",
        other => other,
    }
}

/// The `fields` array of an `invalid` answer: each failing field with its
/// rule as a code and as a sentence.
#[must_use]
pub fn field_errors_json(errors: &[FieldError]) -> Value {
    Value::Array(
        errors
            .iter()
            .map(|error| {
                json!({
                    "field": wire_field(error.field),
                    "rule": rule_code(error.rule),
                    "message": error.rule.to_string(),
                })
            })
            .collect(),
    )
}

/// `schedule.changed`: the whole row after a save, a switch, or a round that
/// changed it.
#[must_use]
pub fn schedule_changed_event(schedule: &Schedule, reviewed_name: Option<&str>) -> Event {
    let mut fields = Map::new();
    fields.insert(
        "schedule".to_owned(),
        schedule_json(schedule, reviewed_name),
    );
    Event::new(SCHEDULE_CHANGED_EVENT, fields)
}

/// `schedule.removed`: the id of a deleted schedule.
#[must_use]
pub fn schedule_removed_event(id: ScheduleId) -> Event {
    let mut fields = Map::new();
    fields.insert("id".to_owned(), Value::String(id.to_string()));
    Event::new(SCHEDULE_REMOVED_EVENT, fields)
}
