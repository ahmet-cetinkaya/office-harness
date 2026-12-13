// SPDX-License-Identifier: AGPL-3.0-or-later

/// The status of an agent as far as the compaction rule cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentStatus {
    Working,
    WaitingForInput,
    Other,
}
