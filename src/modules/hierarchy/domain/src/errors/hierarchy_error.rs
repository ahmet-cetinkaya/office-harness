// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

use crate::value_objects::Role;

/// A rule of the hierarchy that an input or a tree change broke. Messages
/// name the field or the agent at fault and stay free of paths.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum HierarchyError {
    #[error("{field} must not be empty")]
    Empty { field: &'static str },
    #[error("{field} must be at most {max} characters")]
    TooLong { field: &'static str, max: usize },
    #[error("{field} must not contain control characters")]
    ControlCharacter { field: &'static str },
    #[error("{field} must not contain control, format, or line break characters")]
    ForbiddenCharacter { field: &'static str },
    #[error("{field} must not start or end with a space")]
    EdgeSpace { field: &'static str },
    #[error("task id must be 1 to {max} ASCII letters, digits, '.', '_', or '-'")]
    TaskIdRule { max: usize },
    /// A task id with no task name names no stored task (0052/FR-001).
    #[error("no task has the id {task_id}: a new task needs a task name")]
    NewTaskNeedsName { task_id: String },
    /// A sender may continue a task under an id of the office's form, but
    /// never make one: the office gives those ids (0052/FR-001).
    #[error("the task id {task_id} is refused: the form T-<number> is given by the office")]
    OfficeTaskIdForm { task_id: String },
    /// The id names a task with another name; the answer never names that
    /// task (0052/FR-001).
    #[error("the task id {task_id} names another task")]
    TaskIdNamesAnotherTask { task_id: String },
    #[error("{field} is not a valid identifier: {text}")]
    InvalidId { field: &'static str, text: String },
    #[error("kind is not one of done, question, blocked, info: {text}")]
    UnknownReportKind { text: String },
    #[error("choices are at most 4 different texts of 1 to 80 characters")]
    ReportChoices,
    #[error("{field} is not a role of the company: {text}")]
    UnknownRole { field: &'static str, text: String },
    #[error("a team named {name} already exists")]
    TeamNameTaken { name: String },
    #[error("the team does not exist")]
    TeamNotFound,
    #[error("a team needs its lead")]
    LeadMissing,
    #[error("the office already has a CEO: {name}; allowed instead: lead, member")]
    SecondCeo { name: String },
    #[error("the team already has a lead: {name}")]
    SecondLead { name: String },
    #[error("the agent already leads another team")]
    LeadsAnotherTeam,
    #[error("the parent is not an agent of the office")]
    ParentNotFound,
    #[error("the agent does not exist: {name}")]
    AgentNotFound { name: String },
    #[error("the agent cannot be moved: {name} ({reason})")]
    NotMovable { name: String, reason: &'static str },
    #[error("the agent cannot be a lead: {name}")]
    NoSuchLeadCandidate { name: String },
    #[error("the agent is already at this place")]
    CurrentPlace,
    #[error("the team is already at this project")]
    SameProject,
    /// `parent` is the role the chosen parent holds now, `None` for an agent
    /// outside the hierarchy; `allowed` lists the roles that may sit under it.
    #[error("a {child} cannot sit under {}; allowed under it: {allowed}", parent_text(*.parent))]
    RoleNotAllowed {
        child: Role,
        parent: Option<Role>,
        allowed: String,
    },
    #[error("the parent chain would loop")]
    Cycle,
    #[error("the agent is not part of the hierarchy")]
    NotInHierarchy,
    #[error("the agent is not a descendant of {actor}")]
    NotADescendant { actor: String },
    #[error("the agent is not running: {name}")]
    NotRunning { name: String },
    #[error("the agent is not running, it is asleep: {name}")]
    Asleep { name: String },
    #[error("the agent is asleep and its session cannot be continued: {name} ({reason})")]
    AsleepCannotContinue { name: String, reason: String },
    #[error("the confirmation counted {confirmed} descendants, but there are {actual}")]
    DescendantCountChanged { confirmed: usize, actual: usize },
    #[error("storage failed: {0}")]
    Storage(String),
}

/// How a refusal names the chosen parent: by its role, or as an agent that
/// holds no role in the hierarchy.
fn parent_text(parent: Option<Role>) -> String {
    match parent {
        Some(role) => format!("a {role}"),
        None => "an agent without a role".to_owned(),
    }
}
