// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock};

use agent_domain::services::BriefingFacts;
use kernel::AgentId;

use crate::common::errors::{ApplicationError, PortError};
use crate::common::models::{BriefingView, GivenBriefing};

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

/// The Briefing section of an agent, as `agent.briefing.get` shows it
/// (0068 D14).
pub trait BriefingViews: Send + Sync {
    /// `is_running` says whether a changed briefing comes as an update now
    /// or at the next start.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when a store cannot be
    /// read.
    fn view(&self, agent_id: AgentId, is_running: bool) -> Result<BriefingView, ApplicationError>;
}

/// The briefing views that the host connects after the hierarchy is built,
/// because the briefing facts read the hierarchy and the hierarchy is built
/// after the agent module. A request before the connection is an internal
/// error: the host serves none before it has wired everything.
#[derive(Default)]
pub struct LateBriefingViews {
    inner: OnceLock<Arc<dyn BriefingViews>>,
}

impl LateBriefingViews {
    /// The host connects once; a second call has nothing to change.
    pub fn connect(&self, views: Arc<dyn BriefingViews>) {
        let _ = self.inner.set(views);
    }
}

impl BriefingViews for LateBriefingViews {
    fn view(&self, agent_id: AgentId, is_running: bool) -> Result<BriefingView, ApplicationError> {
        let views = self.inner.get().ok_or_else(|| {
            ApplicationError::Internal("the briefing is not ready yet".to_owned())
        })?;
        views.view(agent_id, is_running)
    }
}
