// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::TaskSessionId;

use crate::common::errors::ApplicationError;
use crate::common::interfaces::TaskStore;
use crate::common::models::TaskSessionLine;

/// The task session and its task's name, as a run points to them. A run that
/// points to a task session the store lacks is a broken link, so it is an
/// error and not a plain line (0052 D14).
///
/// # Errors
/// `NotFound` for a missing task session or task, or `Storage`.
pub(crate) fn task_session_line(
    tasks: &dyn TaskStore,
    task_session_id: TaskSessionId,
) -> Result<TaskSessionLine, ApplicationError> {
    let task_session = tasks.find_task_session(task_session_id)?.ok_or_else(|| {
        ApplicationError::NotFound(format!("task session {task_session_id} was not found"))
    })?;
    let task = tasks.find_task(&task_session.task_id)?.ok_or_else(|| {
        ApplicationError::NotFound(format!("task {} was not found", task_session.task_id))
    })?;
    Ok(TaskSessionLine {
        task_session,
        task_name: task.name,
    })
}
