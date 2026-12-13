// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the Details tab of one agent shows (0054 FR-004): its running
//! session and its last 30 local days.

use std::sync::Arc;

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};

use crate::common::errors::UsageApplicationError;
use crate::common::interfaces::{ReadingState, SessionUsage, UsageReadings, UsageStore};
use crate::common::models::{DayUsage, ReasonRecord};

/// The running session of an agent with the reason that its numbers lack, if
/// any.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentSession {
    pub usage: SessionUsage,
    /// Set while the session is not `Counting`.
    pub reason: Option<ReasonRecord>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AgentUsage {
    /// `None` when the agent has no running session.
    pub session: Option<AgentSession>,
    /// Newest first, only days with use.
    pub days: Vec<DayUsage>,
}

#[derive(Clone)]
pub struct AgentUsageHandler {
    store: Arc<dyn UsageStore>,
    readings: Arc<dyn UsageReadings>,
}

impl AgentUsageHandler {
    #[must_use]
    pub fn new(store: Arc<dyn UsageStore>, readings: Arc<dyn UsageReadings>) -> Self {
        Self { store, readings }
    }

    /// # Errors
    /// `Storage` when the store cannot be read.
    pub fn handle(
        &self,
        agent_id: AgentId,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Result<AgentUsage, UsageApplicationError> {
        let session = self
            .readings
            .session_usage(agent_id)
            .map(|usage| self.session_of(usage))
            .transpose()?;
        let days = self.store.days_of_agent(agent_id, now, zone)?;
        Ok(AgentUsage { session, days })
    }

    fn session_of(&self, usage: SessionUsage) -> Result<AgentSession, UsageApplicationError> {
        let code = match usage.state {
            ReadingState::Counting => {
                return Ok(AgentSession {
                    usage,
                    reason: None,
                });
            }
            ReadingState::Stale { reason } | ReadingState::NoSource { reason } => reason,
        };
        // Only a session that started without a source stored a fixed text
        // for its reason, such as the note of a settings file that is missing.
        let detail = self
            .store
            .session_reason(&usage.session_id)?
            .filter(|stored| stored.code == code)
            .and_then(|stored| stored.detail);
        Ok(AgentSession {
            usage,
            reason: Some(ReasonRecord { code, detail }),
        })
    }
}

#[cfg(test)]
#[path = "agent_usage.tests.rs"]
mod tests;
