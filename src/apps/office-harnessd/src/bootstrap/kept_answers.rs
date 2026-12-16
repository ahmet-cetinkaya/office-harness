// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the start step of the kept entries does for answers from Needs you
//! (0055/D8). The item of the agent is the witness of what became of an
//! answer before the stop, and `AnswerOutcomes` is the one writer of its
//! records, so the answer rows never reach the directive records.

use std::collections::HashSet;

use agent_application::common::interfaces::AgentStore;
use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::send_directive::WaitingDirective;
use hierarchy_application::common::ports::KeptRow;
use kernel::AgentId;
use notification_application::commands::needs_you::NeedsYouService;
use notification_domain::{AnswerState, NeedsYouItem};

use super::{Services, StorageAlerts};
use crate::bridges::AnswerOutcomesBridge;

/// Why a kept answer of an asleep agent is withdrawn at the start: no wake
/// of its own survives a stop, and 0059 does not exist yet to give one.
pub const ASLEEP_AT_START_REASON: &str = "the background server ended before the wake";

/// The answers that an earlier step of the start settled, by entry id, so
/// the reconcile does not call them lost.
#[derive(Default)]
pub struct SettledAnswers(HashSet<String>);

impl SettledAnswers {
    /// Notes `entry` when it is an answer; any other entry is no business of
    /// the reconcile.
    pub fn note(&mut self, entry: &WaitingDirective) {
        if entry.origin.answer().is_some() {
            self.0.insert(entry.entry_id.as_uuid_text());
        }
    }
}

/// What step 6a made of the rows.
pub struct Sweep {
    pub kept: Vec<KeptRow>,
    /// Answers whose item shows them not delivered already: their rows go
    /// with no record.
    pub stale: Vec<WaitingDirective>,
    /// Answers of an asleep agent: withdrawn with `ASLEEP_AT_START_REASON`.
    pub asleep: Vec<WaitingDirective>,
}

/// Reads the items and the agents for the answer steps of the start.
pub struct KeptAnswers<'a> {
    needs_you: &'a NeedsYouService,
    agents: &'a dyn AgentStore,
    outcomes: &'a AnswerOutcomesBridge,
    alerts: &'a StorageAlerts,
}

impl<'a> KeptAnswers<'a> {
    #[must_use]
    pub fn new(services: &'a Services) -> Self {
        Self {
            needs_you: &services.notification.needs_you,
            agents: &*services.agent_bridge_store,
            outcomes: &services.hierarchy.answer_outcomes,
            alerts: &services.storage_alerts,
        }
    }

    /// Step 5: whether an item that names this answer shows an outcome
    /// already, so the row is removed with no second record. An answer whose
    /// item is gone or still waits was not settled, and is cut off.
    #[must_use]
    pub fn outcome_recorded(&self, entry: &WaitingDirective) -> bool {
        entry.origin.answer().is_some()
            && self
                .shown_state(entry)
                .is_some_and(|state| state != AnswerState::Waits)
    }

    /// Whether the item of the entry's target waits for exactly this entry.
    #[must_use]
    pub fn is_awaited(&self, entry: &WaitingDirective) -> bool {
        self.shown_state(entry) == Some(AnswerState::Waits)
    }

    /// Step 6a: sorts the answer rows that the queue must not get. A row of
    /// another kind stays.
    #[must_use]
    pub fn sweep(&self, rows: Vec<KeptRow>) -> Sweep {
        let mut sweep = Sweep {
            kept: Vec::new(),
            stale: Vec::new(),
            asleep: Vec::new(),
        };
        for row in rows {
            let entry = &row.entry;
            if entry.origin.answer().is_none() {
                sweep.kept.push(row);
            } else if self.shown_state(entry) == Some(AnswerState::NotDelivered) {
                sweep.stale.push(row.entry);
            } else if self.is_asleep(entry.target) {
                sweep.asleep.push(row.entry);
            } else {
                sweep.kept.push(row);
            }
        }
        sweep
    }

    /// Step 7a: an item that waits for an answer that has no row to come
    /// back and was settled by no step lost it with a stop, and shows that.
    pub fn reconcile(&self, kept: &[KeptRow], settled: &SettledAnswers) {
        let items = match self.needs_you.list() {
            Ok(items) => items,
            Err(error) => {
                self.alerts.report_disk_failure(&format!(
                    "the items of the answers were not read: {error}"
                ));
                return;
            }
        };
        let present: HashSet<String> = kept
            .iter()
            .map(|row| row.entry.entry_id.as_uuid_text())
            .chain(settled.0.iter().cloned())
            .collect();
        for (agent, entry) in unmatched_waiting(&items, &present) {
            self.outcomes.lost(agent, entry);
        }
    }

    /// The state that the item of the entry's target shows for this entry,
    /// when it names it.
    fn shown_state(&self, entry: &WaitingDirective) -> Option<AnswerState> {
        let item = match self.needs_you.item_of(entry.target) {
            Ok(item) => item?,
            Err(error) => {
                self.alerts
                    .report_disk_failure(&format!("the item of an answer was not read: {error}"));
                return None;
            }
        };
        item.answer
            .filter(|answer| answer.entry == entry.entry_id.as_uuid_text())
            .map(|answer| answer.state)
    }

    fn is_asleep(&self, agent: AgentId) -> bool {
        match self.agents.find(agent) {
            Ok(found) => found.is_some_and(|agent| agent.status == AgentStatus::Asleep),
            Err(error) => {
                self.alerts.report_disk_failure(&format!(
                    "the status of an answered agent was not read: {error}"
                ));
                false
            }
        }
    }
}

/// The agent and answer entry of each item that waits for an answer whose
/// entry is not in `present`.
fn unmatched_waiting<'a>(
    items: &'a [NeedsYouItem],
    present: &'a HashSet<String>,
) -> impl Iterator<Item = (AgentId, &'a str)> {
    items.iter().filter_map(|item| {
        let answer = item.answer.as_ref()?;
        let is_lost = answer.state == AnswerState::Waits && !present.contains(&answer.entry);
        is_lost.then_some((item.agent_id, answer.entry.as_str()))
    })
}

#[cfg(test)]
#[path = "kept_answers.tests.rs"]
mod tests;
