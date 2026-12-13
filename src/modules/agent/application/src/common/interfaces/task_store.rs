// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::{DeliveryEnd, Task, TaskDelivery, TaskSession};
use agent_domain::value_objects::{TaskDeliveryId, TaskSessionId};
use kernel::{AgentId, Timestamp};

use crate::common::errors::PortError;

/// The stored tasks, task sessions, and task deliveries (0052/FR-004). Task
/// ids compare ignoring case, and every row keeps the id as the task first
/// stored it, whatever spelling a caller passes. Deleting an agent deletes its
/// task sessions and its deliveries as sender or target; tasks stay.
pub trait TaskStore: Send + Sync {
    /// The task with the id, compared ignoring case.
    ///
    /// # Errors
    /// `Storage`.
    fn find_task(&self, task_id: &str) -> Result<Option<Task>, PortError>;

    /// Stores a new task with the id the sender gave, or returns the task
    /// that already has the id, so the caller can compare names.
    ///
    /// # Errors
    /// `Storage`.
    fn insert_or_find_task(
        &self,
        task_id: &str,
        name: &str,
        at: Timestamp,
    ) -> Result<Task, PortError>;

    /// Stores a new task with the next free id `T-<number>`: one more than
    /// the largest number of a stored id of that form, given in the same
    /// transaction as the insert.
    ///
    /// # Errors
    /// `Storage`.
    fn insert_numbered_task(&self, name: &str, at: Timestamp) -> Result<Task, PortError>;

    /// # Errors
    /// `Duplicate` when the agent already has a task session for the task
    /// that can be reopened; `Storage`, which includes an unknown task or
    /// agent.
    fn insert_task_session(&self, session: &TaskSession) -> Result<(), PortError>;

    /// # Errors
    /// `Storage`.
    fn find_task_session(&self, id: TaskSessionId) -> Result<Option<TaskSession>, PortError>;

    /// The agent's task session for the task that can be reopened.
    ///
    /// # Errors
    /// `Storage`.
    fn reopenable_task_session(
        &self,
        agent_id: AgentId,
        task_id: &str,
    ) -> Result<Option<TaskSession>, PortError>;

    /// The agent's task sessions, newest first.
    ///
    /// # Errors
    /// `Storage`.
    fn task_sessions_of_agent(&self, agent_id: AgentId) -> Result<Vec<TaskSession>, PortError>;

    /// Writes the fields that change after the open: the name state, the CLI
    /// session id, whether it can be reopened, the last use, the last text,
    /// and the first submit.
    ///
    /// # Errors
    /// `NotFound` when no task session has the id; `Storage`.
    fn update_task_session(&self, session: &TaskSession) -> Result<(), PortError>;

    /// Reads the task session, applies `change`, and writes it back as one
    /// step: writers that change different fields never undo each other's
    /// change. Answers the changed task session.
    ///
    /// # Errors
    /// `NotFound` for an unknown id; as `update_task_session`.
    fn change_task_session(
        &self,
        id: TaskSessionId,
        change: &mut dyn FnMut(&mut TaskSession),
    ) -> Result<TaskSession, PortError>;

    /// # Errors
    /// `Storage`, which includes an unknown task, sender, or target.
    fn insert_delivery(&self, delivery: &TaskDelivery) -> Result<(), PortError>;

    /// # Errors
    /// `NotFound` when no delivery has the id; `Storage`.
    fn set_delivery_session(
        &self,
        id: TaskDeliveryId,
        task_session_id: TaskSessionId,
    ) -> Result<(), PortError>;

    /// Ends the delivery when it is still open. Returns false when it had
    /// already ended, so the first end reason stays.
    ///
    /// # Errors
    /// `Storage`.
    fn end_delivery(
        &self,
        id: TaskDeliveryId,
        reason: DeliveryEnd,
        at: Timestamp,
    ) -> Result<bool, PortError>;

    /// The deliveries that have not ended, oldest first.
    ///
    /// # Errors
    /// `Storage`.
    fn open_deliveries(&self) -> Result<Vec<TaskDelivery>, PortError>;
}
