// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Map, Value};
use wire::Request;

use super::Fields;

pub const LIST: &str = "schedule.list";
pub const SAVE: &str = "schedule.save";
pub const SWITCH: &str = "schedule.switch";
pub const RUN_NOW: &str = "schedule.run_now";
pub const DELETE: &str = "schedule.delete";
pub const HISTORY: &str = "schedule.history";

/// The version of a schedule that the requester read. The person's window
/// may leave it out; an agent must name it to change a schedule that exists.
pub const EXPECTED_VERSION: &str = "expected_version";

/// The fields each request takes, and no others. A schedule is named by
/// `schedule_id`, because `id` is the request's own.
fn known_fields(kind: &str) -> &'static [&'static str] {
    match kind {
        SAVE => &[
            "schedule_id",
            "name",
            "text",
            "target_kind",
            "target_agent_id",
            "parent_agent_id",
            "cli_command",
            "working_folder",
            "own_worktree",
            "repeat",
            "on",
            EXPECTED_VERSION,
        ],
        SWITCH => &["schedule_id", "on", EXPECTED_VERSION],
        DELETE => &["schedule_id", EXPECTED_VERSION],
        RUN_NOW | HISTORY => &["schedule_id"],
        _ => &[],
    }
}

/// Refuses a field that the request does not take, so a misspelt
/// `schedule_id` never acts on the office.
///
/// # Errors
/// `<field> is not a field of <request>`.
pub fn refuse_unknown_fields(request: &Request) -> Result<(), String> {
    let known = known_fields(&request.kind);
    match request
        .fields
        .keys()
        .find(|field| !known.contains(&field.as_str()))
    {
        Some(field) => Err(format!("{field} is not a field of {}", request.kind)),
        None => Ok(()),
    }
}

/// `schedule.run_now` and `schedule.history`.
#[derive(Debug)]
pub struct ScheduleIdFields {
    pub schedule_id: String,
}

impl ScheduleIdFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        Ok(Self {
            schedule_id: Fields(body).required_text("schedule_id")?,
        })
    }
}

/// `schedule.delete`.
#[derive(Debug)]
pub struct DeleteFields {
    pub schedule_id: String,
    pub expected_version: Option<u32>,
}

impl DeleteFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            schedule_id: fields.required_text("schedule_id")?,
            expected_version: fields.optional_u32(EXPECTED_VERSION)?,
        })
    }
}

/// `schedule.switch`.
#[derive(Debug)]
pub struct SwitchFields {
    pub schedule_id: String,
    pub on: bool,
    pub expected_version: Option<u32>,
}

impl SwitchFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            schedule_id: fields.required_text("schedule_id")?,
            on: fields.required_bool("on")?,
            expected_version: fields.optional_u32(EXPECTED_VERSION)?,
        })
    }
}

/// `schedule.save`: a new schedule without `schedule_id`, an edit with one.
/// Which target fields are required depends on `target_kind`, so the handler
/// checks them; here each one is only read.
#[derive(Debug)]
pub struct SaveFields {
    pub schedule_id: Option<String>,
    pub name: String,
    pub text: String,
    pub target_kind: Option<String>,
    pub target_agent_id: Option<String>,
    pub parent_agent_id: Option<String>,
    pub cli_command: Option<String>,
    pub working_folder: Option<String>,
    pub own_worktree: Option<bool>,
    pub repeat: Map<String, Value>,
    pub on: bool,
    pub expected_version: Option<u32>,
}

impl SaveFields {
    /// # Errors
    /// The text names the field at fault.
    pub fn read(body: &Map<String, Value>) -> Result<Self, String> {
        let fields = Fields(body);
        Ok(Self {
            schedule_id: fields.optional_text("schedule_id")?,
            name: fields.required_text("name")?,
            text: fields.required_text("text")?,
            target_kind: fields.optional_text("target_kind")?,
            target_agent_id: fields.optional_text("target_agent_id")?,
            parent_agent_id: fields.optional_text("parent_agent_id")?,
            cli_command: fields.optional_text("cli_command")?,
            working_folder: fields.optional_text("working_folder")?,
            own_worktree: fields.optional_bool("own_worktree")?,
            repeat: fields.required_object("repeat")?.clone(),
            on: fields.required_bool("on")?,
            expected_version: fields.optional_u32(EXPECTED_VERSION)?,
        })
    }
}
