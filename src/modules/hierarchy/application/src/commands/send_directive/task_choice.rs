// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::{HierarchyError, TaskId, TaskName};

use crate::common::errors::HierarchyApplicationError;
use crate::common::ports::{RegisteredTask, TaskRegistry};

/// The task fields of a task directive, as the sender wrote them
/// (0052/FR-001). At least one is set; a directive with neither is a plain
/// directive and never gets here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskRequest {
    pub name: Option<String>,
    pub task_id: Option<String>,
}

/// The task a valid task directive names, before anything is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TaskChoice {
    /// A stored task: the sender gave its id, and its name or none.
    Stored(RegisteredTask),
    /// A new task under the sender's own id.
    NewWithId { task_id: TaskId, name: TaskName },
    /// A new task under the next id the office gives.
    Numbered(TaskName),
}

/// Checks the task fields and chooses the task (0052/FR-001): an id with no
/// name must name a stored task, an id with a name must not name a task
/// with another name, and a new task never gets an id of the office's form
/// `T-<number>`. Reads only, so a refused directive stores nothing.
///
/// # Errors
/// `Invalid` naming the broken rule; `Storage` when the task cannot be read.
pub(crate) fn choose_task(
    request: &TaskRequest,
    registry: &dyn TaskRegistry,
) -> Result<TaskChoice, HierarchyApplicationError> {
    let name = request.name.as_deref().map(TaskName::parse).transpose()?;
    let task_id = request.task_id.as_deref().map(TaskId::parse).transpose()?;
    let Some(task_id) = task_id else {
        let name = name.ok_or(HierarchyError::Empty { field: "task name" })?;
        return Ok(TaskChoice::Numbered(name));
    };
    let stored = registry
        .find(task_id.as_str())
        .map_err(HierarchyApplicationError::Storage)?;
    match (stored, name) {
        (Some(task), None) => Ok(TaskChoice::Stored(task)),
        (Some(task), Some(name)) if task.name == name.as_str() => Ok(TaskChoice::Stored(task)),
        (Some(_), Some(_)) => Err(names_another_task(&task_id)),
        (None, Some(_)) if task_id.has_office_form() => Err(HierarchyError::OfficeTaskIdForm {
            task_id: task_id.as_str().to_owned(),
        }
        .into()),
        (None, Some(name)) => Ok(TaskChoice::NewWithId { task_id, name }),
        (None, None) => Err(HierarchyError::NewTaskNeedsName {
            task_id: task_id.as_str().to_owned(),
        }
        .into()),
    }
}

/// Stores a chosen new task and answers the task as stored. A second sender
/// may have stored the same id with another name since the choice; that is
/// refused as at the choice.
///
/// # Errors
/// `Invalid` when the id now names another task; `Storage` when the task
/// cannot be stored.
pub(crate) fn register(
    choice: TaskChoice,
    registry: &dyn TaskRegistry,
) -> Result<RegisteredTask, HierarchyApplicationError> {
    match choice {
        TaskChoice::Stored(task) => Ok(task),
        TaskChoice::NewWithId { task_id, name } => {
            let task = registry
                .register(task_id.as_str(), name.as_str())
                .map_err(HierarchyApplicationError::Storage)?;
            if task.name == name.as_str() {
                Ok(task)
            } else {
                Err(names_another_task(&task_id))
            }
        }
        TaskChoice::Numbered(name) => registry
            .register_numbered(name.as_str())
            .map_err(HierarchyApplicationError::Storage),
    }
}

fn names_another_task(task_id: &TaskId) -> HierarchyApplicationError {
    HierarchyError::TaskIdNamesAnotherTask {
        task_id: task_id.as_str().to_owned(),
    }
    .into()
}

#[cfg(test)]
#[path = "task_choice.tests.rs"]
mod tests;
