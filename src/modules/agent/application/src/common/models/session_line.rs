// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::TaskSession;

use super::{SessionView, StoredSessionName};

/// The task session that a line of `session.list` stands for, with the name
/// of its task (0052 D14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSessionLine {
    pub task_session: TaskSession,
    pub task_name: String,
}

/// One line of `session.list`: the run to show, and the task session it
/// holds. A task session is one line, built from its latest run, however
/// many runs reopened it; a run that holds none is its own line (0052 D14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLine {
    pub view: SessionView,
    pub task: Option<TaskSessionLine>,
    /// The name of the session that the run holds (0102/FR-004).
    pub name: StoredSessionName,
}
