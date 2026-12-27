// SPDX-License-Identifier: AGPL-3.0-or-later

//! The entries that a wake of a receiver serves (0059/D7, D8): read, and
//! removed after a decision, in one step under the queue lock. The wake
//! book's lock is innermost, so the decision may call it.

use hierarchy_domain::EntryId;
use kernel::{Actor, AgentId};

use super::{DirectiveQueue, Origin, Queues, TargetQueue, WaitingDirective};

/// What `DirectiveQueue::settle_wake_entries` did.
#[derive(Debug, Default)]
pub struct SettledEntries {
    /// Whether the decision asked to remove the entries of the wake.
    pub took: bool,
    /// The entries that left the queue, with their rows. An entry whose row
    /// the store could not remove stays queued and is not listed.
    pub removed: Vec<WaitingDirective>,
}

impl WaitingDirective {
    /// Whether a wake serves this entry: untyped, and a directive, a task
    /// directive, a report, a scheduled directive, or a person entry. An end
    /// notice never wakes a parent (0059/PB-5), and a briefing update and a
    /// name command wake no agent (0068/PB-2, 0102/FR-005).
    pub(in crate::commands::send_directive) fn wants_wake(&self) -> bool {
        if self.typing_begun {
            return false;
        }
        match &self.origin {
            Origin::Directive
            | Origin::TaskDirective(_)
            | Origin::Report { .. }
            | Origin::Scheduled { .. }
            | Origin::Answer(_)
            | Origin::References
            | Origin::MemoryReview => true,
            Origin::Objective { by } => *by == Actor::User,
            Origin::EndNotice { .. }
            | Origin::OfficeNotice { .. }
            | Origin::StartupReport { .. }
            | Origin::BriefingUpdate
            | Origin::SessionRename(_) => false,
        }
    }

    /// An entry of the person, which no hold stops and which a wake on
    /// directive turns into the person's wake (0059/OD-13).
    pub(in crate::commands::send_directive) fn is_person_entry(&self) -> bool {
        matches!(
            self.origin,
            Origin::Answer(_)
                | Origin::References
                | Origin::MemoryReview
                | Origin::Objective { by: Actor::User }
        )
    }
}

/// The entries of the wake in queue order, without those in `skip`.
fn wake_entries(queue: Option<&TargetQueue>, skip: &[EntryId]) -> Vec<WaitingDirective> {
    queue.map_or_else(Vec::new, |queue| {
        queue
            .waiting
            .iter()
            .filter(|entry| entry.wants_wake() && !skip.contains(&entry.entry_id))
            .cloned()
            .collect()
    })
}

impl DirectiveQueue {
    /// Runs `inspect` under the queue lock with the entries of the wake of
    /// `target`, so an entry pushed before the call is seen and one pushed
    /// after it meets what `inspect` decided.
    pub fn with_wake_entries<T>(
        &self,
        target: AgentId,
        skip: &[EntryId],
        inspect: impl FnOnce(&[WaitingDirective]) -> T,
    ) -> T {
        let queues = self.locked();
        inspect(&wake_entries(queues.by_target.get(&target), skip))
    }

    /// Runs `decide` under the queue lock with the entries of the wake of
    /// `target`; when it says yes, removes exactly those entries in the same
    /// step, store first, one by one. An entry whose row the store cannot
    /// remove stays queued with one alert, and the step does not retry.
    pub fn settle_wake_entries(
        &self,
        target: AgentId,
        skip: &[EntryId],
        decide: impl FnOnce(&[WaitingDirective]) -> bool,
    ) -> SettledEntries {
        self.locked_reporting(|queues, messages| {
            let Queues {
                by_target, alerted, ..
            } = queues;
            let entries = wake_entries(by_target.get(&target), skip);
            if !decide(&entries) {
                return SettledEntries::default();
            }
            let Some(queue) = by_target.get_mut(&target) else {
                return SettledEntries {
                    took: true,
                    removed: Vec::new(),
                };
            };
            let mut removed = Vec::new();
            for entry in entries {
                if let Err(message) = self.remove_row(entry.entry_id) {
                    alerted.note(&[entry.entry_id], &message, messages);
                    continue;
                }
                alerted.forgive(&[entry.entry_id]);
                queue
                    .waiting
                    .retain(|waiting| waiting.entry_id != entry.entry_id);
                removed.push(entry);
            }
            SettledEntries {
                took: true,
                removed,
            }
        })
    }
}
