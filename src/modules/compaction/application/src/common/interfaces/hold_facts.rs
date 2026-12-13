// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// Whether a hold or a pause covers an agent.
pub trait HoldFacts: Send + Sync {
    /// The text that says why a rule run must not go to the agent now, or
    /// `None` when nothing covers it.
    fn rule_run_delay(&self, agent: &AgentId) -> Option<String>;
}
