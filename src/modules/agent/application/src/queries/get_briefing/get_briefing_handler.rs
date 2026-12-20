// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::AgentId;

use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, Briefings};
use crate::common::lookup::require_agent;
use crate::common::models::BriefingView;

/// The Briefing section of an agent (`agent.briefing.get`, 0068 D14). A
/// changed briefing reaches a running agent as an update and a stopped or
/// asleep one at its next start.
#[derive(Clone)]
pub struct GetBriefingHandler {
    agents: Arc<dyn AgentStore>,
    views: Arc<dyn Briefings>,
}

impl GetBriefingHandler {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>, views: Arc<dyn Briefings>) -> Self {
        Self { agents, views }
    }

    /// # Errors
    /// `NotFound` for an unknown agent, or `Storage`.
    pub fn handle(&self, agent_id: AgentId) -> Result<BriefingView, ApplicationError> {
        let agent = require_agent(&*self.agents, agent_id)?;
        self.views
            .view(agent_id, agent.status.is_running(), &agent.command)
    }
}

#[cfg(test)]
#[path = "get_briefing_handler.tests.rs"]
mod tests;
