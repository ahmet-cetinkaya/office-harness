// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use hierarchy_domain::EntryId;

use super::session_name_giver::NameInCli;

/// How long the answer to a rename waits for the typing of the name command to
/// begin. An agent that is not free by then has the state `waiting`.
const BEGIN_LIMIT: Duration = Duration::from_secs(1);

/// The longest wait of the answer to a rename (0102/FR-004).
const END_LIMIT: Duration = Duration::from_secs(10);

/// How many name commands the steps remember. Only the request that queued a
/// command asks for it, right after that.
const REMEMBERED: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    Typing,
    Ended(NameInCli),
}

/// How far each name command is, for the answer to its rename (0102 D7).
/// Clones share one record.
#[derive(Clone, Default)]
pub struct NameCommandSteps {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    steps: Mutex<VecDeque<(EntryId, Step)>>,
    changed: Condvar,
}

impl NameCommandSteps {
    pub fn typing_began(&self, entry_id: EntryId) {
        self.set(entry_id, Step::Typing);
    }

    pub fn ended(&self, entry_id: EntryId, state: NameInCli) {
        self.set(entry_id, Step::Ended(state));
    }

    fn set(&self, entry_id: EntryId, step: Step) {
        let mut steps = self
            .shared
            .steps
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        steps.retain(|(known, _)| *known != entry_id);
        if steps.len() == REMEMBERED {
            steps.pop_front();
        }
        steps.push_back((entry_id, step));
        self.shared.changed.notify_all();
    }

    /// Waits for the end of the command, as long as it is on its way.
    #[must_use]
    pub fn wait_for_end(&self, entry_id: EntryId) -> NameInCli {
        self.wait_within(entry_id, BEGIN_LIMIT, END_LIMIT)
    }

    fn wait_within(&self, entry_id: EntryId, begin: Duration, end: Duration) -> NameInCli {
        let asked_at = Instant::now();
        let mut steps = self
            .shared
            .steps
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            let step = steps.iter().find(|(known, _)| *known == entry_id);
            let limit = match step {
                Some((_, Step::Ended(state))) => return state.clone(),
                Some((_, Step::Typing)) => end,
                None => begin,
            };
            let left = limit.saturating_sub(asked_at.elapsed());
            if left.is_zero() {
                return NameInCli::Waiting;
            }
            (steps, _) = self
                .shared
                .changed
                .wait_timeout(steps, left)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
#[path = "name_command_steps.tests.rs"]
mod tests;
