// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// Whether the context share of an agent can be read.
pub trait ShareSource: Send + Sync {
    /// # Errors
    /// The reason that the agent has no source of the context share.
    fn share_offer(&self, agent: &AgentId) -> Result<(), String>;
}
