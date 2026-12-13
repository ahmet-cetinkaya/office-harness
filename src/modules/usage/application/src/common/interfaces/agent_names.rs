// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

use crate::common::errors::UsageApplicationError;

/// The current names of the agents that exist, given by the host so that the
/// module reads no other module's store.
pub trait AgentNames: Send + Sync {
    /// `None` for an agent that does not exist.
    ///
    /// # Errors
    /// `Storage` when the agents cannot be read, so a live agent never shows
    /// as deleted.
    fn name_of(&self, agent_id: AgentId) -> Result<Option<String>, UsageApplicationError>;
}
