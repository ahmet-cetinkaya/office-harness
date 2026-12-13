// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// Tells the windows that the rule or the runs of an agent changed.
pub trait CompactionEvents: Send + Sync {
    fn changed(&self, agent: &AgentId);
}
