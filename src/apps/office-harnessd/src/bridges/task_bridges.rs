// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tasks of 0052 between the hierarchy and the agent module: the
//! hierarchy names and accepts tasks through its ports, and the agent
//! module's store keeps them (D4, D16).

use std::sync::Arc;

use agent_application::common::interfaces::{Clock, TaskStore};
use agent_domain::entities::{DeliveryEnd, Task, TaskDelivery};
use agent_domain::value_objects::TaskDeliveryId;
use hierarchy_application::common::ports::{RegisteredTask, TaskRegistry};
use kernel::AgentId;

use crate::bootstrap::StorageAlerts;

/// The hierarchy's task registry over the agent module's task store.
pub struct TaskRegistryBridge {
    tasks: Arc<dyn TaskStore>,
    clock: Arc<dyn Clock>,
    alerts: StorageAlerts,
}

impl TaskRegistryBridge {
    #[must_use]
    pub fn new(tasks: Arc<dyn TaskStore>, clock: Arc<dyn Clock>, alerts: StorageAlerts) -> Self {
        Self {
            tasks,
            clock,
            alerts,
        }
    }

    /// Ends the delivery with `reason`. A delivery id that is not one of
    /// the store's never came from it, so there is nothing to end; a store
    /// failure is reported, as the sender's answer has already gone.
    fn end(&self, delivery_id: &str, reason: DeliveryEnd) {
        let Some(id) = TaskDeliveryId::from_uuid_text(delivery_id) else {
            return;
        };
        if let Err(error) = self.tasks.end_delivery(id, reason, self.clock.now()) {
            self.alerts
                .report_disk_failure(&format!("the end of a task delivery failed: {error}"));
        }
    }
}

fn registered(task: Task) -> RegisteredTask {
    RegisteredTask {
        task_id: task.task_id,
        name: task.name,
    }
}

impl TaskRegistry for TaskRegistryBridge {
    fn find(&self, task_id: &str) -> Result<Option<RegisteredTask>, String> {
        self.tasks
            .find_task(task_id)
            .map(|task| task.map(registered))
            .map_err(|error| error.to_string())
    }

    fn register(&self, task_id: &str, name: &str) -> Result<RegisteredTask, String> {
        self.tasks
            .insert_or_find_task(task_id, name, self.clock.now())
            .map(registered)
            .map_err(|error| error.to_string())
    }

    fn register_numbered(&self, name: &str) -> Result<RegisteredTask, String> {
        self.tasks
            .insert_numbered_task(name, self.clock.now())
            .map(registered)
            .map_err(|error| error.to_string())
    }

    fn accepted(&self, task_id: &str, sender: AgentId, target: AgentId) -> Result<String, String> {
        let delivery = TaskDelivery {
            id: TaskDeliveryId::generate(),
            task_id: task_id.to_owned(),
            sender_id: sender,
            target_id: target,
            task_session_id: None,
            accepted_at: self.clock.now(),
            ended_at: None,
            end_reason: None,
        };
        self.tasks
            .insert_delivery(&delivery)
            .map_err(|error| error.to_string())?;
        Ok(delivery.id.to_string())
    }

    fn submitted(&self, delivery_id: &str) {
        self.end(delivery_id, DeliveryEnd::Submitted);
    }

    fn withdrawn(&self, delivery_id: &str) {
        self.end(delivery_id, DeliveryEnd::Withdrawn);
    }

    fn cut_off(&self, delivery_id: &str) {
        self.end(delivery_id, DeliveryEnd::CutOff);
    }

    fn is_open(&self, delivery_id: &str) -> Result<bool, String> {
        // An id that is not one of the store's names no open delivery.
        let Some(id) = TaskDeliveryId::from_uuid_text(delivery_id) else {
            return Ok(false);
        };
        let open = self
            .tasks
            .open_deliveries()
            .map_err(|error| error.to_string())?;
        Ok(open.iter().any(|delivery| delivery.id == id))
    }
}
