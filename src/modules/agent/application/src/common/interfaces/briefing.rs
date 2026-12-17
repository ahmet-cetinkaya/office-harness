// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::services::BriefingFacts;
use kernel::AgentId;

use crate::common::errors::PortError;
use crate::common::models::GivenBriefing;

/// The office facts that a briefing says, read in one go (0068 D10).
pub trait BriefingFactsSource: Send + Sync {
    /// `None` for an agent that does not exist.
    ///
    /// # Errors
    /// `Storage`.
    fn facts(&self, agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError>;
}

/// The last briefing that reached each agent (0068 D7).
pub trait GivenBriefingStore: Send + Sync {
    /// # Errors
    /// `Storage`, also for a stored row that this build cannot read.
    fn find(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, PortError>;

    /// Replaces the given briefing of the agent.
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist, else `Storage`.
    fn record(&self, given: &GivenBriefing) -> Result<(), PortError>;
}
