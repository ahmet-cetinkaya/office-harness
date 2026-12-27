// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

use kernel::{AgentId, Timestamp};

use super::rate_limits::{LimitKind, LimitRefusal, RATE_WINDOW_SECONDS, RateLimits};

const MILLIS_PER_SECOND: i64 = 1000;
pub(crate) const RATE_WINDOW_MILLIS: i64 = RATE_WINDOW_SECONDS as i64 * MILLIS_PER_SECOND;

/// An agent-made action the rate limits count (A3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentAction {
    Directive {
        target: AgentId,
    },
    Create,
    Lifecycle,
    Report,
    /// One read of a secret by an agent (0026).
    SecretRead,
    /// One kept change of a board card by an agent (0030). A read of the
    /// board counts nothing.
    BoardChange,
    /// One kept change of a schedule by an agent (0035). A read of the
    /// schedules counts nothing.
    ScheduleChange,
    /// One kept change of the office structure by an agent (0074 D3): a
    /// project, a team, a lead, a place, or a confirmed-action request. A
    /// read of the structure counts nothing.
    StructureChange,
    /// One kept write of an agent into the memory of a project or a team
    /// (0100). A read of the memory counts nothing.
    MemoryWrite,
}

/// Timestamps of passed actions inside a rolling window, per key. Only
/// passed actions are kept: a refused action takes no slot.
#[derive(Debug)]
struct SlidingWindows<Key: Eq + Hash + Copy> {
    entries: HashMap<Key, VecDeque<i64>>,
}

// Written by hand: a derive would demand `Key: Default`, which ids lack.
impl<Key: Eq + Hash + Copy> Default for SlidingWindows<Key> {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
}

impl<Key: Eq + Hash + Copy> SlidingWindows<Key> {
    fn is_full(&mut self, key: Key, allowed: u32, now_millis: i64) -> bool {
        // A limit of 0 allows nothing, even for a key with no history. The
        // settings refuse 0, so this only guards a caller that skips them.
        if allowed == 0 {
            return true;
        }
        let Some(times) = self.entries.get_mut(&key) else {
            return false;
        };
        while times
            .front()
            .is_some_and(|&taken| now_millis - taken >= RATE_WINDOW_MILLIS)
        {
            times.pop_front();
        }
        if times.is_empty() {
            // Prune the key so memory follows the live agents only.
            self.entries.remove(&key);
            return false;
        }
        times.len() >= allowed as usize
    }

    fn record(&mut self, key: Key, now_millis: i64) {
        self.entries.entry(key).or_default().push_back(now_millis);
    }

    /// Takes back the entry that `record` made at `taken_millis`. Two entries
    /// of the same millisecond are the same to the window, so either goes.
    fn release(&mut self, key: Key, taken_millis: i64) {
        let Some(times) = self.entries.get_mut(&key) else {
            return;
        };
        if let Some(position) = times.iter().position(|&taken| taken == taken_millis) {
            times.remove(position);
        }
        if times.is_empty() {
            self.entries.remove(&key);
        }
    }
}

/// The rolling 60-second windows of every rate limit (A3).
#[derive(Debug, Default)]
pub struct RateWindows {
    directives: SlidingWindows<AgentId>,
    directives_to_target: SlidingWindows<(AgentId, AgentId)>,
    creates: SlidingWindows<AgentId>,
    lifecycles: SlidingWindows<AgentId>,
    reports: SlidingWindows<AgentId>,
    /// The scheduled directives that went to one target (0025/FR-007). Only
    /// `try_take_scheduled` writes or reads it, so a schedule never uses up
    /// a slot of an agent's window (0025/PB-4).
    scheduled_directives: SlidingWindows<AgentId>,
    secret_reads: SlidingWindows<AgentId>,
    board_changes: SlidingWindows<AgentId>,
    schedule_changes: SlidingWindows<AgentId>,
    structure_changes: SlidingWindows<AgentId>,
    memory_writes: SlidingWindows<AgentId>,
}

impl RateWindows {
    /// Takes one slot in every window the action counts in.
    ///
    /// # Errors
    /// The first full window, in the order of the limit table, as a
    /// `LimitRefusal`; nothing is recorded then.
    pub fn try_take(
        &mut self,
        caller: AgentId,
        action: AgentAction,
        limits: &RateLimits,
        now: Timestamp,
    ) -> Result<(), LimitRefusal> {
        let now_millis = now.as_unix_millis();
        match action {
            AgentAction::Directive { target } => {
                let pair = (caller, target);
                if self
                    .directives
                    .is_full(caller, limits.directive, now_millis)
                {
                    return Err(refusal(LimitKind::Directive, limits));
                }
                if self
                    .directives_to_target
                    .is_full(pair, limits.directive_target, now_millis)
                {
                    return Err(refusal(LimitKind::DirectiveTarget, limits));
                }
                self.directives.record(caller, now_millis);
                self.directives_to_target.record(pair, now_millis);
            }
            AgentAction::Create => {
                if self.creates.is_full(caller, limits.create, now_millis) {
                    return Err(refusal(LimitKind::Create, limits));
                }
                self.creates.record(caller, now_millis);
            }
            AgentAction::Lifecycle => {
                if self
                    .lifecycles
                    .is_full(caller, limits.lifecycle, now_millis)
                {
                    return Err(refusal(LimitKind::Lifecycle, limits));
                }
                self.lifecycles.record(caller, now_millis);
            }
            AgentAction::Report => {
                if self.reports.is_full(caller, limits.report, now_millis) {
                    return Err(refusal(LimitKind::Report, limits));
                }
                self.reports.record(caller, now_millis);
            }
            AgentAction::SecretRead => {
                if self
                    .secret_reads
                    .is_full(caller, limits.secret_read, now_millis)
                {
                    return Err(refusal(LimitKind::SecretRead, limits));
                }
                self.secret_reads.record(caller, now_millis);
            }
            AgentAction::BoardChange => {
                if self
                    .board_changes
                    .is_full(caller, limits.board_change, now_millis)
                {
                    return Err(refusal(LimitKind::BoardChange, limits));
                }
                self.board_changes.record(caller, now_millis);
            }
            AgentAction::ScheduleChange => {
                if self
                    .schedule_changes
                    .is_full(caller, limits.schedule_change, now_millis)
                {
                    return Err(refusal(LimitKind::ScheduleChange, limits));
                }
                self.schedule_changes.record(caller, now_millis);
            }
            AgentAction::StructureChange => {
                if self
                    .structure_changes
                    .is_full(caller, limits.structure_change, now_millis)
                {
                    return Err(refusal(LimitKind::StructureChange, limits));
                }
                self.structure_changes.record(caller, now_millis);
            }
            AgentAction::MemoryWrite => {
                if self
                    .memory_writes
                    .is_full(caller, limits.memory_write, now_millis)
                {
                    return Err(refusal(LimitKind::MemoryWrite, limits));
                }
                self.memory_writes.record(caller, now_millis);
            }
        }
        Ok(())
    }

    /// Gives back the two directive slots that `try_take` took at `taken_at`
    /// for a directive to `target` that the queue then refused as full. It
    /// frees that directive's own entries and no other.
    pub fn release_directive(&mut self, caller: AgentId, target: AgentId, taken_at: Timestamp) {
        let taken_millis = taken_at.as_unix_millis();
        self.directives.release(caller, taken_millis);
        self.directives_to_target
            .release((caller, target), taken_millis);
    }

    /// Gives back the board-change slot that `try_take` took at `taken_at`, for
    /// a request that kept nothing, so the window counts kept changes only.
    /// It frees that request's own entry and no other.
    pub fn release_board_change(&mut self, caller: AgentId, taken_at: Timestamp) {
        self.board_changes
            .release(caller, taken_at.as_unix_millis());
    }

    /// Gives back the create slot that `try_take` took at `taken_at`, for a
    /// definition change that kept nothing (0037 D9): an agent's change counts
    /// in the window of creates, and the window counts kept changes only.
    pub fn release_create(&mut self, caller: AgentId, taken_at: Timestamp) {
        self.creates.release(caller, taken_at.as_unix_millis());
    }

    /// Gives back the schedule-change slot that `try_take` took at
    /// `taken_at`, for a request that kept nothing, as `release_board_change`
    /// does for the board.
    pub fn release_schedule_change(&mut self, caller: AgentId, taken_at: Timestamp) {
        self.schedule_changes
            .release(caller, taken_at.as_unix_millis());
    }

    /// Gives back the structure-change slot that `try_take` took at
    /// `taken_at`, for a request that kept nothing, as `release_board_change`
    /// does for the board.
    pub fn release_structure_change(&mut self, caller: AgentId, taken_at: Timestamp) {
        self.structure_changes
            .release(caller, taken_at.as_unix_millis());
    }

    /// Gives back the memory-write slot that `try_take` took at `taken_at`,
    /// for a request that kept nothing, as `release_board_change` does for
    /// the board.
    pub fn release_memory_write(&mut self, caller: AgentId, taken_at: Timestamp) {
        self.memory_writes
            .release(caller, taken_at.as_unix_millis());
    }

    /// Gives back the report slot that `try_take` took at `taken_at`, for a
    /// report that was not kept.
    pub fn release_report(&mut self, caller: AgentId, taken_at: Timestamp) {
        self.reports.release(caller, taken_at.as_unix_millis());
    }

    /// Gives back the scheduled directive slot that `try_take_scheduled` took at
    /// `taken_at`, for a scheduled directive that was not kept.
    pub fn release_scheduled(&mut self, target: AgentId, taken_at: Timestamp) {
        self.scheduled_directives
            .release(target, taken_at.as_unix_millis());
    }

    /// Takes one slot in the schedule window of `target`, which holds the
    /// same limit as the agents' per-target window but counts apart from it.
    ///
    /// # Errors
    /// The per-target `LimitRefusal` when the window is full; nothing is
    /// recorded then.
    pub fn try_take_scheduled(
        &mut self,
        target: AgentId,
        limits: &RateLimits,
        now: Timestamp,
    ) -> Result<(), LimitRefusal> {
        let now_millis = now.as_unix_millis();
        if self
            .scheduled_directives
            .is_full(target, limits.directive_target, now_millis)
        {
            return Err(refusal(LimitKind::DirectiveTarget, limits));
        }
        self.scheduled_directives.record(target, now_millis);
        Ok(())
    }
}

fn refusal(kind: LimitKind, limits: &RateLimits) -> LimitRefusal {
    LimitRefusal {
        kind,
        allowed: limits.allowed(kind),
    }
}

#[cfg(test)]
#[path = "rate_windows.tests.rs"]
mod tests;
