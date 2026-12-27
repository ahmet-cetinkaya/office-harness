// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;
use schedule_domain::ReviewedScope;

/// The memories that a weekly review looks through (0101/FR-010). They are
/// another module's, so the host answers.
pub trait ReviewedMemories: Send + Sync {
    /// The name of the project or the team; `None` when it is not there.
    fn name(&self, scope: &ReviewedScope) -> Option<String>;

    /// Whether the agent is no temp and can read the memory.
    fn is_read_by(&self, scope: &ReviewedScope, agent: AgentId) -> bool;

    /// The fixed text that asks an agent for the review.
    fn request_text(&self, scope: &ReviewedScope) -> String;
}
