// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the queue does around the wake of a receiver (0059/D7, D8): the sweep
//! before the start, the settle step when the wake does not continue the
//! session, and the checks that a wake without entries ends. Each decision and
//! its removals run in one step under the queue lock, so an entry pushed
//! before the step is seen and one pushed after it meets the decision taken.

use hierarchy_domain::EntryId;
use kernel::AgentId;

use super::{
    Origin, Recheck, ScheduledOutcome, SendDirectiveHandler, Sender, TakeBackMiss, WaitingDirective,
};
use crate::commands::send_directive::directive_queue::SettledEntries;
use crate::common::ports::{SettleScope, SweepEnd, WakeActor, WakeMarks};

/// The reason of a wake that finds no entry left to serve (0059/D7 step 4).
const NO_ENTRY_WAITS: &str = "no entry waits for the wake";

/// What the decision step of the sweep saw, kept outside the queue lock.
#[derive(Default)]
struct SweepView {
    person_waits: bool,
    settle_denied: bool,
    actor: Option<WakeActor>,
}

impl SendDirectiveHandler {
    /// Under the queue lock, says whether an entry of the wake of `receiver`
    /// still waits. When none does, it calls `marks.finish()` in the same step
    /// and answers false, so an entry pushed after the check finds no wake in
    /// the book and starts a new one (0059/D7 step 1).
    pub fn finish_if_no_entries(&self, receiver: AgentId, marks: &mut dyn WakeMarks) -> bool {
        self.queue.with_wake_entries(receiver, &[], |entries| {
            let waits = !entries.is_empty();
            if !waits {
                marks.finish();
            }
            waits
        })
    }

    /// The actor of a wake whose sweep was skipped: the sender of the
    /// earliest directive or report, else the earliest schedule, else the
    /// person (0059/OD-15).
    #[must_use]
    pub fn wake_actor(&self, receiver: AgentId) -> WakeActor {
        self.queue
            .with_wake_entries(receiver, &[], wake_actor_of)
            .unwrap_or(WakeActor::Person)
    }

    /// The check before the start of a wake (0059/D7 step 4). The entries that
    /// the tree or a hold no longer allows leave first, each once. One step
    /// under the queue lock then decides: a person entry makes the wake the
    /// person's; no entry left, or `hold` on the receiver, settles the wake and
    /// removes its entries; otherwise the wake goes on. `hold` is the
    /// receiver's hold reason, read by the caller before this step.
    pub fn sweep_before_wake(
        &self,
        receiver: AgentId,
        hold: Option<String>,
        marks: &mut dyn WakeMarks,
    ) -> SweepEnd {
        let unremoved = self.withdraw_refused_before_wake(receiver);
        let mut view = SweepView::default();
        let settled = self
            .queue
            .settle_wake_entries(receiver, &unremoved, |entries| {
                view.actor = wake_actor_of(entries);
                view.person_waits = entries.iter().any(WaitingDirective::is_person_entry);
                if view.person_waits {
                    marks.person_entry();
                    return false;
                }
                let asks_to_settle = entries.is_empty() || hold.is_some();
                let is_settled = asks_to_settle && marks.settle();
                view.settle_denied = asks_to_settle && !is_settled;
                is_settled
            });
        if settled.took {
            return self.sweep_settled(&settled, hold, view);
        }
        SweepEnd::GoOn {
            actor: view.actor.unwrap_or(WakeActor::Person),
            person_joined: view.person_waits || view.settle_denied,
        }
    }

    /// Records the entries that the settling sweep removed and says why the
    /// wake ends.
    fn sweep_settled(
        &self,
        settled: &SettledEntries,
        hold: Option<String>,
        view: SweepView,
    ) -> SweepEnd {
        let reason = hold.unwrap_or_else(|| NO_ENTRY_WAITS.to_owned());
        for entry in &settled.removed {
            self.withdrawn_with(entry, &reason, ScheduledOutcome::WakeFailed(reason.clone()));
        }
        SweepEnd::Settled {
            reason,
            row_two_actor: view.actor.unwrap_or(WakeActor::Office),
        }
    }

    /// Removes and records the entries of the wake that the tree, a hold of
    /// the sender, or the schedule no longer allows. Answers the entries whose
    /// row the store could not remove: they stay queued, unrecorded, and the
    /// delivery round after the wake removes them (0059/D7 step 4).
    fn withdraw_refused_before_wake(&self, receiver: AgentId) -> Vec<EntryId> {
        let Ok(snapshot) = self.store.snapshot() else {
            return Vec::new();
        };
        let entries = self
            .queue
            .with_wake_entries(receiver, &[], <[WaitingDirective]>::to_vec);
        let mut unremoved = Vec::new();
        for entry in entries {
            let Recheck::Refused(reason) = self.recheck_against(&entry, &snapshot.rows) else {
                continue;
            };
            match self.queue.remove_waiting(receiver, entry.entry_id) {
                Ok(removed) => self.withdrawn(&removed, &reason),
                Err(TakeBackMiss::RowKept) => unremoved.push(entry.entry_id),
                Err(TakeBackMiss::NotWaiting) => {}
            }
        }
        unremoved
    }

    /// The settle step of a wake that did not continue the session
    /// (0059/D8). Under the queue lock the mark decides, and the entries of
    /// the wake that `scope` names are removed in the same step; outside it
    /// each is recorded once with `reason`. A scheduled entry settles its run
    /// as failed. False when nothing was removed: the mark answered false, or
    /// a person entry made a wake on directive the person's.
    pub fn settle_wake(
        &self,
        receiver: AgentId,
        reason: &str,
        scope: SettleScope,
        marks: &mut dyn WakeMarks,
    ) -> bool {
        let settled = self.queue.settle_wake_entries(receiver, &[], |entries| {
            let person_waits = entries.iter().any(WaitingDirective::is_person_entry);
            if scope == SettleScope::DirectiveWake && person_waits {
                marks.person_entry();
                return false;
            }
            marks.settle()
        });
        for entry in &settled.removed {
            self.withdrawn_with(
                entry,
                reason,
                ScheduledOutcome::WakeFailed(reason.to_owned()),
            );
        }
        settled.took
    }
}

/// The actor of the earliest entry that names one: a directive or a report
/// sender, else a schedule, else the person; `None` for no entry.
fn wake_actor_of(entries: &[WaitingDirective]) -> Option<WakeActor> {
    entries
        .iter()
        .find_map(sender_actor)
        .or_else(|| entries.iter().find_map(schedule_actor))
        .or_else(|| {
            entries
                .iter()
                .any(WaitingDirective::is_person_entry)
                .then_some(WakeActor::Person)
        })
}

fn sender_actor(entry: &WaitingDirective) -> Option<WakeActor> {
    let Sender::Agent(id) = entry.sender else {
        return None;
    };
    let is_report = match entry.origin {
        Origin::Directive | Origin::TaskDirective(_) => false,
        Origin::Report { .. } => true,
        _ => return None,
    };
    Some(WakeActor::Sender {
        id,
        name: entry.sender_name.clone(),
        is_report,
    })
}

fn schedule_actor(entry: &WaitingDirective) -> Option<WakeActor> {
    match entry.sender {
        Sender::Schedule(schedule) => Some(WakeActor::Schedule(schedule)),
        Sender::Agent(_) | Sender::Person | Sender::Office => None,
    }
}
