// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use hierarchy_application::common::ports::{ScheduledOutcome, ScheduledOutcomes};
use kernel::{AgentId, ScheduleId};
use schedule_domain::{Schedule, Target};

/// The agent that stays with a schedule: the target of an agent schedule, the
/// parent of a new-temp schedule. Its record holds the entries of the person's
/// actions on the schedule and of the runs that created no temp (0034 A10).
#[must_use]
pub fn lasting_agent(schedule: &Schedule) -> AgentId {
    match &schedule.target {
        Target::Agent(agent) => *agent,
        Target::NewTemp(template) => template.parent,
    }
}

/// The name that each schedule had at its last run. The action record names a
/// schedule by this label also after a rename or a delete (0025 D7), and the
/// queue, which knows only the schedule id, reads it for its own entries.
#[derive(Clone, Default)]
pub struct ScheduleLabels {
    names: Arc<Mutex<HashMap<ScheduleId, Arc<str>>>>,
}

impl ScheduleLabels {
    pub fn remember(&self, schedule: ScheduleId, name: &str) {
        self.names
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(schedule, Arc::from(name));
    }

    #[must_use]
    pub fn get(&self, schedule: ScheduleId) -> Option<Arc<str>> {
        self.names
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&schedule)
            .cloned()
    }
}

/// The queue's `ScheduledOutcomes` port, connected after the services that
/// build the queue: the schedule bridge needs the queue, and the queue needs
/// the bridge, so the bridge joins last.
#[derive(Clone, Default)]
pub struct ScheduledOutcomeRelay {
    target: Arc<OnceLock<Arc<dyn ScheduledOutcomes>>>,
}

impl ScheduledOutcomeRelay {
    pub fn connect(&self, outcomes: Arc<dyn ScheduledOutcomes>) {
        // The server connects once; a second call has nothing to change.
        let _ = self.target.set(outcomes);
    }
}

impl ScheduledOutcomes for ScheduledOutcomeRelay {
    fn settled(&self, run_id: i64, outcome: ScheduledOutcome) -> bool {
        self.target
            .get()
            .is_some_and(|target| target.settled(run_id, outcome))
    }

    fn refusal(&self, run_id: i64) -> Option<String> {
        self.target.get()?.refusal(run_id)
    }

    fn has_fixed_text(&self, run_id: i64) -> bool {
        self.target
            .get()
            .is_some_and(|target| target.has_fixed_text(run_id))
    }
}

#[cfg(test)]
#[path = "schedule_links.tests.rs"]
mod tests;
