// SPDX-License-Identifier: AGPL-3.0-or-later

//! Task and task session rules: the id shape, the name, an id that no other
//! task has ignoring case, and a session whose task the file holds.

use std::collections::HashSet;

use agent_domain::value_objects::SESSION_NAME_MAX_CHARS;
use backup_domain::{OfficeDocument, Refusal};
use hierarchy_domain::{TASK_ID_MAX_CHARS, TASK_NAME_MAX_CHARS, TaskId, TaskName};
use kernel::is_forbidden_in_one_line_name;

use super::names::record_of;

/// # Errors
/// The `Refusal` of the first task or session that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut task_keys: HashSet<String> = HashSet::new();
    for (index, task) in document.tasks.iter().enumerate() {
        let place = record_of("tasks", index);
        TaskId::parse(&task.task_id).map_err(|_| {
            Refusal::new(
                &place,
                "task_id",
                format!(
                    "must have 1 to {TASK_ID_MAX_CHARS} letters, digits, dots, underscores, or hyphens"
                ),
            )
        })?;
        TaskName::parse(&task.name).map_err(|_| {
            Refusal::new(
                &place,
                "name",
                format!("must be 1 to {TASK_NAME_MAX_CHARS} printable characters on one line"),
            )
        })?;
        if !task_keys.insert(task.task_id.to_lowercase()) {
            return Err(Refusal::new(
                place,
                "task_id",
                "same task id as an earlier task when case is ignored",
            ));
        }
    }
    check_sessions(document, &task_keys)
}

fn check_sessions(document: &OfficeDocument, task_keys: &HashSet<String>) -> Result<(), Refusal> {
    for (index, session) in document.task_sessions.iter().enumerate() {
        let place = record_of("task_sessions", index);
        if !task_keys.contains(&session.task_id.to_lowercase()) {
            return Err(Refusal::new(
                place,
                "task_id",
                "the file holds no task with this id",
            ));
        }
        let name = &session.session_name;
        if name.is_empty()
            || name.chars().count() > SESSION_NAME_MAX_CHARS
            || name.chars().any(is_forbidden_in_one_line_name)
        {
            return Err(Refusal::new(
                place,
                "session_name",
                format!("must be 1 to {SESSION_NAME_MAX_CHARS} printable characters on one line"),
            ));
        }
    }
    Ok(())
}
