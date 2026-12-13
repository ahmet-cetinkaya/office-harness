// SPDX-License-Identifier: AGPL-3.0-or-later

use compaction_domain::RunActor;
use kernel::AgentId;

use crate::common::models::PushAnswer;

/// The directive queue, where the office is a sender of one text.
pub trait CompactionQueue: Send + Sync {
    fn push(&self, agent: &AgentId, run_id: i64, by: RunActor) -> PushAnswer;

    /// The 1-based place of the entry of the run, when it waits.
    fn place(&self, agent: &AgentId, run_id: i64) -> Option<usize>;

    /// Takes the waiting compaction entries of the agent out of the queue.
    fn withdraw(&self, agent: &AgentId, reason: &str);
}
