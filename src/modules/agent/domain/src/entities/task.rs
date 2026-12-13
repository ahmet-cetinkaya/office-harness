// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;

/// The work that task directives name (0052): one task id, unique in the
/// office ignoring case, and one task name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// The id as first sent; a later send in another case names this task.
    pub task_id: String,
    pub name: String,
    pub first_sent_at: Timestamp,
}
