// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// Told by the delete use case, once per agent, after the agent's row is
/// gone. It lets the host keep what must outlive the agent (its last name),
/// without this module knowing who keeps it.
pub trait AgentDeleteObserver: Send + Sync {
    fn agent_deleted(&self, agent_id: AgentId, name: &str);
}
