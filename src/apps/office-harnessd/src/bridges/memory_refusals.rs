// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use kernel::AgentId;

const RECORD_CAP: usize = 20;
const PERIOD: Duration = Duration::from_secs(60);

/// How a refused memory request goes into the action record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalRecord {
    Whole,
    /// The last one of the period: it says that more follow.
    Last,
    Left,
}

/// Counts the recorded refusals of memory requests, at most 20 of one agent in
/// 60 seconds (0100/FR-002), so that a loop cannot fill the action record.
#[derive(Default)]
pub struct MemoryRefusals(Mutex<HashMap<AgentId, VecDeque<Instant>>>);

impl MemoryRefusals {
    /// Counts one refusal at `now`.
    pub fn count(&self, agent: AgentId, now: Instant) -> RefusalRecord {
        let mut agents = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let recorded = agents.entry(agent).or_default();
        while recorded
            .front()
            .is_some_and(|&oldest| now.saturating_duration_since(oldest) >= PERIOD)
        {
            recorded.pop_front();
        }
        if recorded.len() >= RECORD_CAP {
            return RefusalRecord::Left;
        }
        recorded.push_back(now);
        if recorded.len() == RECORD_CAP {
            RefusalRecord::Last
        } else {
            RefusalRecord::Whole
        }
    }
}

#[cfg(test)]
#[path = "memory_refusals.tests.rs"]
mod tests;
