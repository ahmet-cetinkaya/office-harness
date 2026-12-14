// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// Learns which conversation each agent is in (0055 D2). The key is the id of
/// the first session of the agent's chain of continues, as text, so other
/// modules compare keys without the types of this one.
pub trait SessionKeys: Send + Sync {
    /// The agent's `starting` status is stored. A start that does not
    /// continue a session ends the agent's conversation at once, so the agent
    /// has no key until the row of its new session is stored.
    fn starting(&self, agent_id: AgentId, continues: bool);

    /// The row of the agent's new session is stored, in the conversation
    /// `key`.
    fn stored(&self, agent_id: AgentId, key: String);
}
