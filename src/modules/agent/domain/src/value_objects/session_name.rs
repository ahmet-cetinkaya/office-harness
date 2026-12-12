// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::is_forbidden_in_one_line_name;

/// The longest session name the office forms, whatever the CLI allows
/// (0052/FR-003).
pub const SESSION_NAME_MAX_CHARS: usize = 100;

/// The name `<project> <task name> <task id>` of a task session
/// (0052/FR-003).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionName(String);

impl SessionName {
    /// Forms the session name. A project character that a task name may not
    /// hold becomes a space, the project's end spaces go, and an agent with no
    /// project, or a project that is then empty, leaves the project out. Only
    /// the task name is shortened, so the whole name fits the CLI's limit or
    /// 100 characters, whichever is shorter; the project and the id stay
    /// whole. `cli_limit` is `None` for a CLI that keeps no name.
    #[must_use]
    pub fn form(
        project: Option<&str>,
        task_name: &str,
        task_id: &str,
        cli_limit: Option<usize>,
    ) -> Self {
        let limit = cli_limit.map_or(SESSION_NAME_MAX_CHARS, |cli| {
            cli.min(SESSION_NAME_MAX_CHARS)
        });
        let project = project.map(clean_project).filter(|text| !text.is_empty());
        let project_room = project.as_ref().map_or(0, |text| text.chars().count() + 1);
        let fixed = project_room + 1 + task_id.chars().count();
        let task_room = limit.saturating_sub(fixed).max(1);
        let short_task = shortened(task_name, task_room);
        let parts = [project.as_deref(), Some(short_task), Some(task_id)];
        Self(parts.into_iter().flatten().collect::<Vec<_>>().join(" "))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn clean_project(project: &str) -> String {
    let spaced: String = project
        .chars()
        .map(|character| {
            if is_forbidden_in_one_line_name(character) {
                ' '
            } else {
                character
            }
        })
        .collect();
    spaced.trim().to_owned()
}

/// The first `room` characters of the task name, with no space left at its
/// end, so the parts stay one space apart.
fn shortened(task_name: &str, room: usize) -> &str {
    let end = task_name
        .char_indices()
        .nth(room)
        .map_or(task_name.len(), |(index, _)| index);
    task_name[..end].trim_end()
}

#[cfg(test)]
#[path = "session_name.tests.rs"]
mod tests;
