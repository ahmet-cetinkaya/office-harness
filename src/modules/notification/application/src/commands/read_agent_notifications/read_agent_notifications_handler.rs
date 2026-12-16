// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::{AgentId, Timestamp};

use crate::common::errors::NotificationApplicationError;
use crate::common::interfaces::{NotificationClock, NotificationStore};

/// Marks the unread notifications of one agent read: only those created
/// before the cut when one is given (FR-009, contract
/// `notification.read_agent`). An unknown agent id is not an error: the rows
/// are the target, not the agent.
#[derive(Clone)]
pub struct ReadAgentNotificationsHandler {
    store: Arc<dyn NotificationStore>,
    clock: Arc<dyn NotificationClock>,
}

impl ReadAgentNotificationsHandler {
    #[must_use]
    pub fn new(store: Arc<dyn NotificationStore>, clock: Arc<dyn NotificationClock>) -> Self {
        Self { store, clock }
    }

    /// How many rows the read marked. With `before`, only the rows created
    /// before that time: an answer marks what the agent said before it was
    /// accepted, not what came after (0055 D9).
    ///
    /// # Errors
    /// `Storage`.
    pub fn handle(
        &self,
        agent_id: AgentId,
        before: Option<Timestamp>,
    ) -> Result<usize, NotificationApplicationError> {
        let at: Timestamp = self.clock.now();
        let mut marked = 0;
        let unread = self.store.list_unread_for_agent(agent_id)?;
        for mut notification in unread
            .into_iter()
            .filter(|notification| before.is_none_or(|cut| notification.created_at < cut))
        {
            notification.mark_read(at);
            self.store.update(&notification)?;
            marked += 1;
        }
        Ok(marked)
    }
}
