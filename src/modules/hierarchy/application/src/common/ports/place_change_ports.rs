// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use kernel::AgentId;

/// The temporary agents of the office (0020). A temp keeps its parent on a
/// change of place, so the place rules must know which rows are temps.
pub trait TempAgents: Send + Sync {
    /// # Errors
    /// The store's own failure when the agents cannot be read.
    fn temp_ids(&self) -> Result<HashSet<AgentId>, String>;
}
