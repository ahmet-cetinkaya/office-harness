// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// A task as the office keeps it (0052): the id as first stored, whatever
/// case a later sender writes it in, and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredTask {
    pub task_id: String,
    pub name: String,
}

/// The tasks of the office and the task directives on their way, kept by the
/// agent module (0052 D4). The host bridge owns the store and its failures:
/// a lookup or a write that fails answers its message, and an end that fails
/// is reported by the bridge, never to the sender.
pub trait TaskRegistry: Send + Sync {
    /// The task with the id, compared ignoring case.
    ///
    /// # Errors
    /// The store's message.
    fn find(&self, task_id: &str) -> Result<Option<RegisteredTask>, String>;

    /// Stores a task with the sender's id and name, or answers the task that
    /// already has the id, so the caller can compare the names.
    ///
    /// # Errors
    /// The store's message.
    fn register(&self, task_id: &str, name: &str) -> Result<RegisteredTask, String>;

    /// Stores a task under the next free id `T-<number>`.
    ///
    /// # Errors
    /// The store's message.
    fn register_numbered(&self, name: &str) -> Result<RegisteredTask, String>;

    /// Keeps an accepted task directive until it ends, and answers the id of
    /// its delivery (0052 D13).
    ///
    /// # Errors
    /// The store's message.
    fn accepted(&self, task_id: &str, sender: AgentId, target: AgentId) -> Result<String, String>;

    /// The task of the delivery was submitted.
    fn submitted(&self, delivery_id: &str);

    /// The task directive of the delivery left the queue untyped.
    fn withdrawn(&self, delivery_id: &str);
}
